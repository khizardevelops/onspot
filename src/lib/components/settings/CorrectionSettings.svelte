<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts" module>
	/**
	 * The models a key could use when last asked, per provider and key. Opening
	 * the LLM row used to ask again every time (a network call on each expand);
	 * an answer younger than this is shown instead. Refresh always asks.
	 */
	const MODEL_LIST_FRESH_MS = 10 * 60 * 1000;
	const fetchedModels = new Map<string, { at: number; models: string[] }>();
</script>

<script lang="ts">
	import { onMount } from 'svelte';
	import { appSettings, setSetting } from '#lib/stores/settings.js';
	import {
		customApiKey,
		deepseekApiKey,
		groqApiKey,
		localLlmApiKey
	} from '#lib/stores/secrets.js';
	import { currentLlmEndpoint, llmKeySlot, resolveLlmEndpoint } from '#lib/stores/llm.js';
	import { getLanguage } from '#lib/languages/index.js';
	import { listModelsCore, testConnectionCore } from '#lib/core-client/llm.js';
	import {
		AUTOMATIC_MODEL,
		LLM_PROVIDERS,
		getModelOptions,
		modelLabel,
		getProvider,
		type LlmProviderId
	} from '#lib/adapters/llm/index.js';
	import { countLabel } from '#lib/utils/plural.js';
	import SettingRow from '#lib/components/settings/SettingRow.svelte';
	import SettingSelect from '#lib/components/settings/SettingSelect.svelte';
	import SettingTextField from '#lib/components/settings/SettingTextField.svelte';
	import SecretInput from '#lib/components/settings/SecretInput.svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import { ToggleGroup } from '@ark-ui/svelte/toggle-group';
	import { AlertTriangle, Check, ExternalLink, RefreshCw } from '@lucide/svelte';

	/** "GPT-OSS 120B, Qwen 3.8 27B or GPT-OSS 20B": the app's British English, no serial comma. */
	const ALTERNATIVES_FORMAT = new Intl.ListFormat('en-GB', { style: 'long', type: 'disjunction' });

	const LOCAL_PRESETS = [
		{ value: 'lmstudio', label: 'LM Studio', url: 'http://localhost:1234/v1' },
		{ value: 'llamacpp', label: 'llama.cpp', url: 'http://localhost:8080/v1' },
		{ value: 'ollama', label: 'Ollama', url: 'http://localhost:11434/v1' },
		{ value: 'custom', label: 'Custom', url: '' }
	];

	let localModels = $state<string[]>([]);
	let remoteModels = $state<string[]>([]);
	let refreshing = $state(false);
	let localRefreshMessage = $state('');
	let cloudRefreshMessage = $state('');
	let refreshToken = 0;
	let testing = $state(false);
	let testOk = $state<boolean | null>(null);
	let testMessage = $state('');
	let testedSignature = '';

	const language = $derived(getLanguage($appSettings.targetLanguage));
	const local = $derived(
		$appSettings.correctionMode === 'local' && language?.local.correction !== false
	);
	const providerConfig = $derived(getProvider($appSettings.llmProvider));

	const localPreset = $derived.by(() => {
		const url = $appSettings.localLlmUrl.trim().replace(/\/+$/, '');
		return (
			LOCAL_PRESETS.find((preset) => preset.url && preset.url.replace(/\/+$/, '') === url)
				?.value ?? 'custom'
		);
	});

	/** The models Automatic would use for the current languages, preferred first, e.g. "GPT-OSS 120B or Qwen 3.8 27B". */
	const automaticModelNames = $derived.by(() => {
		const automatic = resolveLlmEndpoint({ ...$appSettings, llmModel: AUTOMATIC_MODEL });
		return ALTERNATIVES_FORMAT.format([automatic.model, ...(automatic.fallbackModels ?? [])].map(modelLabel));
	});

	const modelOptions = $derived.by(() => {
		const automatic = {
			id: AUTOMATIC_MODEL,
			label: 'Automatic',
			note: `Picks ${automaticModelNames} for each request`
		};
		const base = getModelOptions($appSettings.llmProvider);
		const known = new Set([AUTOMATIC_MODEL, ...base.map((option) => option.id)]);
		const options = [automatic, ...base];

		const current = $appSettings.llmModel;
		if (current && !known.has(current)) {
			options.push({ id: current, label: `${current} (saved)` });
			known.add(current);
		}
		for (const id of remoteModels) {
			if (known.has(id)) continue;
			options.push({ id, label: id, note: 'From your account' });
			known.add(id);
		}
		return options;
	});

	function keyFor(provider: LlmProviderId): string {
		if (provider === 'groq') return $groqApiKey;
		if (provider === 'deepseek') return $deepseekApiKey;
		return $customApiKey;
	}

	function onProviderChange(value: string): void {
		const provider = value as LlmProviderId;
		setSetting('llmProvider', provider);
		remoteModels = [];
		refreshToken++;
		refreshing = false;
		cloudRefreshMessage = '';
		testOk = null;
		testMessage = '';
		if (provider !== 'custom') {
			setSetting('llmModel', AUTOMATIC_MODEL);
		}
	}

	function chooseLocalPreset(value: string): void {
		const preset = LOCAL_PRESETS.find((entry) => entry.value === value);
		if (preset?.url) setSetting('localLlmUrl', preset.url);
		localRefreshMessage = '';
	}

	/**
	 * Puts the model whose key was pressed in the Model field.
	 * @param models The pressed key's model (the group lets one be on at a time).
	 */
	function chooseLocalModel(models: string[]): void {
		const [model] = models;
		if (model) setSetting('localLlmModel', model);
	}

	/** Which answer in `fetchedModels` belongs to this provider and key (the key's end tells keys apart). */
	function modelListKey(provider: string, apiKey: string): string {
		return `${provider}:${apiKey.slice(-6)}`;
	}

	onMount(() => {
		// Keep the model list current without requiring the user to press
		// Refresh: a key is all the /models call needs.
		const provider = $appSettings.llmProvider;
		const apiKey = keyFor(provider);
		if (local || provider === 'custom' || !apiKey) return;

		const cached = fetchedModels.get(modelListKey(provider, apiKey));
		if (cached && Date.now() - cached.at < MODEL_LIST_FRESH_MS) {
			remoteModels = cached.models;
			cloudRefreshMessage = usableModelsMessage(cached.models.length);
			return;
		}
		void refreshModels();
	});

	function usableModelsMessage(count: number): string {
		return `Your key can use ${countLabel(count, 'chat model')}`;
	}

	async function refreshModels(): Promise<void> {
		const token = ++refreshToken;
		refreshing = true;
		if (local) localRefreshMessage = '';
		else cloudRefreshMessage = '';

		try {
			if (local) {
				const baseUrl = $appSettings.localLlmUrl.trim();
				if (!baseUrl) {
					localRefreshMessage = 'Add the server URL first';
					return;
				}
				const models = await listModelsCore({ baseUrl, apiKey: $localLlmApiKey, model: '' }, 'local');
				if (token !== refreshToken) return;
				localModels = models;
				localRefreshMessage = `Found ${countLabel(models.length, 'model')}`;
				return;
			}

			const provider = $appSettings.llmProvider;
			const apiKey = keyFor(provider);
			if (!apiKey) {
				cloudRefreshMessage = `Add your ${providerConfig.name} API key first`;
				return;
			}
			const baseUrl = provider === 'custom' ? $appSettings.customBaseUrl : providerConfig.baseUrl;
			const models = await listModelsCore({ baseUrl, apiKey, model: '' }, provider);
			if (token !== refreshToken) return;
			remoteModels = models;
			fetchedModels.set(modelListKey(provider, apiKey), { at: Date.now(), models });
			cloudRefreshMessage = usableModelsMessage(models.length);
		} catch (error) {
			if (token !== refreshToken) return;
			const message = error instanceof Error ? error.message : String(error);
			if (local) localRefreshMessage = message;
			else cloudRefreshMessage = message;
		} finally {
			if (token === refreshToken) refreshing = false;
		}
	}

	// A connection result describes the endpoint it tested; editing the key,
	// model or URL makes it stale. Built in a function because a store's first
	// read inside a derived subscribes to it.
	function endpointSignature(): string {
		return [
			$appSettings.correctionMode,
			$appSettings.llmProvider,
			keyFor($appSettings.llmProvider),
			$appSettings.llmModel,
			$appSettings.customBaseUrl,
			$appSettings.customModel,
			$appSettings.localLlmUrl,
			$appSettings.localLlmModel,
			$localLlmApiKey
		].join('\u0000');
	}

	$effect(() => {
		if (endpointSignature() !== testedSignature && !testing) {
			testOk = null;
			testMessage = '';
		}
	});

	async function runConnectionTest(): Promise<void> {
		testing = true;
		testOk = null;
		testMessage = '';
		testedSignature = endpointSignature();

		try {
			const endpoint = currentLlmEndpoint();
			if (!endpoint.baseUrl) throw new Error('Add a base URL first');
			if (!endpoint.model) throw new Error('Choose a model first');

			const needsKey =
				!local && ($appSettings.llmProvider === 'groq' || $appSettings.llmProvider === 'deepseek');
			if (needsKey && !endpoint.apiKey) throw new Error('Add an API key first');

			const reply = await testConnectionCore(endpoint, llmKeySlot($appSettings));
			testOk = true;
			testMessage = reply
				? `Connected: the model replied “${reply}”`
				: 'Connected, but the model returned an empty reply';
		} catch (error) {
			testOk = false;
			testMessage = error instanceof Error ? error.message : String(error);
		} finally {
			testing = false;
		}
	}
</script>

{#snippet refreshList(message: string)}
	<div class="flex flex-wrap items-center gap-x-3 gap-y-1 @md/field-group:justify-end">
		{#if message}
			<span class="min-w-0 text-xs break-words text-muted-foreground">{message}</span>
		{/if}
		<Button class="small-button" onclick={refreshModels} disabled={refreshing}>
			{#snippet icon()}<RefreshCw class="size-3.5 {refreshing ? 'animate-spin' : ''}" />{/snippet}
			{refreshing ? 'Refreshing…' : 'Refresh list'}
		</Button>
	</div>
{/snippet}

<!-- The provider's advice is about its model list (what is offered, why one is missing), so it sits under Model. -->
{#snippet providerNote()}
	{#if providerConfig.note}
		<p class="mt-2 text-xs leading-4 text-muted-foreground">{providerConfig.note}</p>
	{/if}
{/snippet}

{#snippet providerLinks()}
	{#if providerConfig.keyUrl || providerConfig.modelsUrl}
		<p class="ink-link settings-links mt-2 @md/field-group:justify-end">
			{#if providerConfig.keyUrl}
				<a href={providerConfig.keyUrl} target="_blank" rel="noreferrer" class="ink-link settings-link">
					{providerConfig.name} API keys <ExternalLink class="size-3" aria-hidden="true" />
				</a>
			{/if}
			{#if providerConfig.modelsUrl}
				<a href={providerConfig.modelsUrl} target="_blank" rel="noreferrer" class="ink-link settings-link">
					Models and permissions <ExternalLink class="size-3" aria-hidden="true" />
				</a>
			{/if}
		</p>
	{/if}
{/snippet}

{#if local}
	<SettingRow label="Server" for="localPreset" hint="Start LM Studio, llama.cpp or Ollama and load a model">
		<SettingSelect
			id="localPreset"
			label="Local server type"
			options={LOCAL_PRESETS.map((preset) => ({ value: preset.value, label: preset.label }))}
			value={localPreset}
			onchange={chooseLocalPreset}
		/>
	</SettingRow>
	<SettingRow label="Server URL" for="localLlmUrl" hint="Its OpenAI-compatible /v1 endpoint">
		<SettingTextField
			id="localLlmUrl"
			value={$appSettings.localLlmUrl}
			placeholder="http://localhost:1234/v1"
			oninput={(next) => setSetting('localLlmUrl', next)}
		/>
	</SettingRow>
	<SettingRow label="Model" for="localLlmModel">
		<SettingTextField
			id="localLlmModel"
			value={$appSettings.localLlmModel}
			placeholder="e.g. qwen2.5-7b-instruct"
			oninput={(next) => setSetting('localLlmModel', next)}
		/>
		{#snippet below()}
			<div class="mt-2 flex flex-col gap-2 @md/field-group:items-end">
				{#if localModels.length > 0}
					<!-- The server's models: one key each, the one in the field is on. -->
					<ToggleGroup.Root
						class="flex flex-wrap gap-1.5 @md/field-group:justify-end"
						aria-label="Models on the server"
						deselectable={false}
						bind:value={() => [$appSettings.localLlmModel], chooseLocalModel}
					>
						{#each localModels as model (model)}
							<ToggleGroup.Item value={model}>
								{#snippet asChild(itemProps)}
									<Button {...itemProps({ class: 'small-button' })}>{model}</Button>
								{/snippet}
							</ToggleGroup.Item>
						{/each}
					</ToggleGroup.Root>
				{/if}
				{@render refreshList(localRefreshMessage)}
			</div>
		{/snippet}
	</SettingRow>
	<SettingRow label="API key" for="localKey" hint="Optional: only if your server asks for one">
		<SecretInput id="localKey" label="Local server API key" bind:value={$localLlmApiKey} />
	</SettingRow>
{:else}
	<SettingRow label="Provider" for="provider">
		<SettingSelect
			id="provider"
			label="Provider"
			options={Object.values(LLM_PROVIDERS).map((provider) => ({
				value: provider.id,
				label: provider.name
			}))}
			value={$appSettings.llmProvider}
			onchange={onProviderChange}
		/>
	</SettingRow>

	{#if $appSettings.llmProvider === 'groq'}
		<SettingRow label="Groq API key" for="groqKey">
			<SecretInput id="groqKey" label="Groq API key" bind:value={$groqApiKey} />
			{#snippet below()}{@render providerLinks()}{/snippet}
		</SettingRow>
	{:else if $appSettings.llmProvider === 'deepseek'}
		<SettingRow label="DeepSeek API key" for="dsKey">
			<SecretInput id="dsKey" label="DeepSeek API key" bind:value={$deepseekApiKey} />
			{#snippet below()}{@render providerLinks()}{/snippet}
		</SettingRow>
	{:else}
		<SettingRow label="Base URL" for="baseUrl">
			<SettingTextField
				id="baseUrl"
				value={$appSettings.customBaseUrl}
				placeholder="https://…/v1"
				oninput={(next) => setSetting('customBaseUrl', next)}
			/>
		</SettingRow>
		<SettingRow label="API key" for="customKey">
			<SecretInput id="customKey" label="API key" bind:value={$customApiKey} />
		</SettingRow>
	{/if}

	{#if $appSettings.llmProvider === 'custom'}
		<SettingRow label="Model name" for="customModel">
			<SettingTextField
				id="customModel"
				value={$appSettings.customModel}
				placeholder="e.g. my-model"
				oninput={(next) => setSetting('customModel', next)}
			/>
			{#snippet below()}{@render providerNote()}{/snippet}
		</SettingRow>
	{:else}
		<SettingRow label="Model" for="model">
			<SettingSelect
				id="model"
				label="Model"
				options={modelOptions.map((option) => ({
					value: option.id,
					label: option.label,
					description: option.note
				}))}
				value={$appSettings.llmModel}
				onchange={(value) => setSetting('llmModel', value)}
			/>
			{#snippet below()}
				<div class="mt-2">{@render refreshList(cloudRefreshMessage)}</div>
				{@render providerNote()}
			{/snippet}
		</SettingRow>
	{/if}
{/if}

<!-- The check sends exactly what a take's correction sends, so a pass here means practice will work. -->
<SettingRow
	label="Connection"
	hint={local
		? 'Browsers need the server to allow this site (CORS); the desktop and mobile apps do not'
		: 'Sends one tiny request with your key and model'}
>
	<Button onclick={runConnectionTest} loading={testing}>
		{testing ? 'Testing…' : 'Test connection'}
	</Button>
	{#snippet below()}
		{#if testOk !== null}
			<p
				class="mt-2 flex min-w-0 items-start gap-1.5 text-xs @md/field-group:justify-end {testOk
					? 'text-[var(--good)]'
					: 'text-[var(--error)]'}"
				role="status"
			>
				{#if testOk}<Check class="mt-0.5 size-3.5 shrink-0" />{:else}<AlertTriangle class="mt-0.5 size-3.5 shrink-0" />{/if}
				<span class="max-h-32 overflow-y-auto break-words whitespace-pre-wrap">{testMessage}</span>
			</p>
		{/if}
	{/snippet}
</SettingRow>

