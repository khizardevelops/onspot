<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * First-run setup guide. It explains the two choices that decide whether
	 * onspot can work: the LLM that corrects a take, and the voice that reads it
	 * back. Keys stay on this device; nothing here writes to the synced
	 * database. Settings can reopen this page at any time.
	 */
	import { get } from 'svelte/store';
	import { fade } from 'svelte/transition';
	import { goto } from '$app/navigation';
	import { pageHref } from '#lib/pages.js';
	import { appSettings, setSetting, settingsReady } from '#lib/stores/settings.js';
	import {
		customApiKey,
		deepseekApiKey,
		elevenLabsApiKey,
		groqApiKey
	} from '#lib/stores/secrets.js';
	import { refreshLanguageData } from '#lib/stores/languageData.js';
	import { AUTOMATIC_MODEL, getProvider, type LlmEndpoint } from '#lib/adapters/llm/index.js';
	import { testUnsavedKey } from '#lib/core-client/llm.js';
	import { markOnboardingDone, markOnboardingSkipped, onboardingStatus, onboardingStatusCore } from '#lib/onboarding.js';
	import { defaultVoiceOf, getLanguage } from '#lib/languages/index.js';
	import { localSttModel } from '#lib/speech/stt/service.js';
	import { formatBytes } from '#lib/utils/bytes.js';
	import AppLogo from '#lib/components/AppLogo.svelte';
	import SecretInput from '#lib/components/settings/SecretInput.svelte';
	import Switch from '#lib/components/ui/Switch.svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import RadioGroup from '#lib/components/ui/RadioGroup.svelte';
	import type { PropsFn } from '@ark-ui/svelte';
	import TextField from '#lib/components/ui/TextField.svelte';
	import { ArrowUpRight, Check, Info } from '@lucide/svelte';

	type ProviderChoice = 'groq' | 'deepseek' | 'openai' | 'custom';
	type VoiceChoice = 'local' | 'cloud';
	type Step = 0 | 1 | 2;

	/** One row of a choice list: its name, a short fact beside it, and a sentence shown once it is chosen. */
	interface ChoiceOption<Id extends string> {
		id: Id;
		name: string;
		meta: string;
		detail: string;
	}

	/** A field the coach step can flag, so its message shows under that field. */
	type CoachField = 'key' | 'url' | 'model';

	interface FieldProblem {
		field: CoachField;
		message: string;
	}

	const PROVIDERS: ChoiceOption<ProviderChoice>[] = [
		{
			id: 'groq',
			name: 'Groq',
			meta: 'free · recommended',
			detail: 'A free key for the coach. The same key can transcribe your speech, so there is no big download.'
		},
		{
			id: 'deepseek',
			name: 'DeepSeek',
			meta: 'paid per token',
			detail: 'Low-cost tokens. Speech-to-text stays on this device; install its data in Settings.'
		},
		{
			id: 'openai',
			name: 'OpenAI',
			meta: 'API key · paid per token',
			detail: 'An OpenAI API key, billed per token, with a model such as gpt-4o-mini. A ChatGPT subscription does not include API access.'
		},
		{
			id: 'custom',
			name: 'Custom endpoint',
			meta: 'OpenAI-compatible',
			detail: 'Any OpenAI-compatible server, such as OpenRouter for Claude models. Paste its URL, model and key.'
		}
	];

	const STEPS = ['Coach key', 'Voice', 'Ready'] as const;
	const LAST_STEP: Step = 2;

	/** Steps cross-fade; opacity only, as every transition in the app. */
	const STEP_FADE = { duration: 160 };

	/** Where each named provider hands out keys; a custom endpoint has no single page. */
	const KEY_PAGES: Record<Exclude<ProviderChoice, 'custom'>, string> = {
		groq: 'https://console.groq.com/keys',
		deepseek: 'https://platform.deepseek.com/api_keys',
		openai: 'https://platform.openai.com/api-keys'
	};

	let returning = $state(onboardingStatus() !== null);
	void onboardingStatusCore().then((status) => (returning = status !== null));

	let step = $state<Step>(0);
	let provider = $state<ProviderChoice>('groq');
	let useGroqForStt = $state(true);
	let voice = $state<VoiceChoice>('local');
	const providerName = $derived(PROVIDERS.find((option) => option.id === provider)?.name ?? 'your provider');

	let groqKey = $state(get(groqApiKey));
	let deepseekKey = $state(get(deepseekApiKey));
	let customKey = $state(get(customApiKey));
	let elevenKey = $state(get(elevenLabsApiKey));
	let customUrl = $state('');
	let customModel = $state('');

	let testing = $state(false);
	let coachProblemShown = $state<FieldProblem | null>(null);
	let coachNotice = $state('');
	let coachNoticeTone = $state<'good' | 'error'>('good');
	let voiceError = $state('');

	let seeded = false;
	$effect(() => {
		// Settings hydrate after a direct load; seed the editable fields once.
		if (seeded || !$settingsReady) return;
		seeded = true;
		if ($appSettings.llmProvider === 'custom') {
			provider = $appSettings.customBaseUrl.includes('api.openai.com') ? 'openai' : 'custom';
		} else {
			provider = $appSettings.llmProvider;
		}
		customUrl = $appSettings.customBaseUrl;
		customModel = $appSettings.customModel;
		useGroqForStt = $appSettings.sttMode === 'cloud' || provider === 'groq';
		voice = $appSettings.ttsMode;
	});

	const usesCustomEndpoint = $derived(provider === 'openai' || provider === 'custom');
	const keyLabel = $derived(provider === 'custom' ? 'API key' : `${providerName} API key`);
	/** The key field's error message, when one is shown, so the field is marked invalid and read with it. */
	const keyErrorId = $derived(coachProblemShown?.field === 'key' ? 'onboarding-key-error' : undefined);
	const keyPlaceholder = $derived(
		provider === 'groq' ? 'gsk_…' : provider === 'deepseek' ? 'sk-…' : 'Paste your key'
	);
	const keyPage = $derived(provider === 'custom' ? undefined : KEY_PAGES[provider]);

	function chooseProvider(next: ProviderChoice): void {
		provider = next;
		coachProblemShown = null;
		coachNotice = '';
		if (next === 'openai') {
			customUrl = 'https://api.openai.com/v1';
			customModel = 'gpt-4o-mini';
		}
		if (next === 'custom' && (customUrl.includes('api.openai.com') || customModel === 'gpt-4o-mini')) {
			customUrl = '';
			customModel = '';
		}
		if (next === 'groq') useGroqForStt = true;
	}

	function keyForProvider(): string {
		if (provider === 'groq') return groqKey.trim();
		if (provider === 'deepseek') return deepseekKey.trim();
		return customKey.trim();
	}

	function setKeyForProvider(value: string): void {
		if (provider === 'groq') groqApiKey.set(value);
		else if (provider === 'deepseek') deepseekApiKey.set(value);
		else customApiKey.set(value);
	}

	function isValidUrl(text: string): boolean {
		try {
			new URL(text);
			return true;
		} catch {
			return false;
		}
	}

	/** What is missing before the coach can be saved, and which field it belongs to, or null. */
	function coachProblem(): FieldProblem | null {
		if (provider === 'custom') {
			// A custom server may need no key (a gateway on the learner's network); it needs an address and a model.
			const url = customUrl.trim();
			if (!url) return { field: 'url', message: 'Add the endpoint URL first' };
			if (!isValidUrl(url)) return { field: 'url', message: 'That endpoint URL is not valid' };
			if (!customModel.trim()) return { field: 'model', message: 'Add the model name first' };
			return null;
		}

		if (!keyForProvider()) return { field: 'key', message: `Paste your ${providerName} key first` };
		return null;
	}

	/** The endpoint to test, before anything is written to the learner's settings. */
	function testEndpoint(): LlmEndpoint {
		if (provider === 'groq' || provider === 'deepseek') {
			const config = getProvider(provider);
			return { baseUrl: config.baseUrl, apiKey: keyForProvider(), model: config.defaultModel };
		}
		return { baseUrl: customUrl.trim(), apiKey: customKey.trim(), model: customModel.trim() };
	}

	/** Writes the coach choices. Call only after `coachProblem` returns null. */
	function applyCoach(): void {
		const key = keyForProvider();
		setKeyForProvider(key);
		setSetting('correctionMode', 'cloud');
		// OpenAI is reached through the custom endpoint, with its address filled in.
		const settingsProvider = provider === 'groq' || provider === 'deepseek' ? provider : 'custom';
		setSetting('llmProvider', settingsProvider);
		setSetting('llmModel', AUTOMATIC_MODEL);
		if (usesCustomEndpoint) {
			setSetting('customBaseUrl', customUrl.trim());
			setSetting('customModel', customModel.trim());
		}
		// Cloud-only languages have no local speech engine. Otherwise only Groq
		// offers cloud speech-to-text here; other providers keep the existing choice.
		if (targetLanguage?.local.stt === false) setSetting('sttMode', 'cloud');
		else if (provider === 'groq') setSetting('sttMode', useGroqForStt ? 'cloud' : 'local');
		else setSetting('sttMode', 'local');
	}

	async function checkCoach(): Promise<boolean> {
		coachProblemShown = null;
		coachNotice = '';
		const problem = coachProblem();
		if (problem) {
			coachProblemShown = problem;
			return false;
		}

		testing = true;
		try {
			const reply = await testUnsavedKey(testEndpoint());
			// A bad key is never saved: it only becomes the live coach after it answers.
			applyCoach();
			coachNoticeTone = 'good';
			coachNotice = `Connected. The model replied: “${reply}”`;
			return true;
		} catch (error) {
			coachNoticeTone = 'error';
			coachNotice = error instanceof Error ? error.message : 'The connection test failed.';
			return false;
		} finally {
			testing = false;
		}
	}

	/** Set when the learner moves between steps, so the new step's heading takes focus (and not on the first load). */
	let hasChangedStep = false;

	function goToStep(next: Step): void {
		hasChangedStep = true;
		step = next;
	}

	/** Moves focus to a step's heading as it appears, so the keyboard never falls back to the page body. */
	function focusOnArrival(heading: HTMLElement): void {
		if (hasChangedStep) heading.focus();
	}

	async function continueFromCoach(): Promise<void> {
		if (await checkCoach()) goToStep(1);
	}

	function continueWithoutCheck(): void {
		const problem = coachProblem();
		if (problem) {
			coachProblemShown = problem;
			return;
		}
		applyCoach();
		goToStep(1);
	}

	function applyVoice(): string | null {
		if (voice === 'local') {
			setSetting('ttsMode', 'local');
			return null;
		}

		const key = elevenKey.trim();
		if (!key) return 'Paste your ElevenLabs key, or choose the on-device voice';
		elevenLabsApiKey.set(key);
		setSetting('ttsMode', 'cloud');
		setSetting('ttsCloudProvider', 'elevenlabs');
		return null;
	}

	function continueFromVoice(): void {
		voiceError = '';
		const problem = applyVoice();
		if (problem) {
			voiceError = problem;
			return;
		}
		goToStep(2);
	}

	/** A new voice choice drops the old choice's message. */
	function clearVoiceError(): void {
		voiceError = '';
	}

	async function finish(): Promise<void> {
		markOnboardingDone();
		await refreshLanguageData();
		await goto(pageHref('/'));
	}

	function dismiss(): void {
		// Reopening the guide from Settings must not undo a previous completion.
		if (onboardingStatus() === null) markOnboardingSkipped();
		void goto(pageHref('/'));
	}

	/** On the last step both choices are already saved, so leaving there completes the guide rather than skipping it. */
	function leaveGuide(): void {
		if (step === LAST_STEP) void finish();
		else dismiss();
	}

	const leaveLabel = $derived(returning ? 'Back to app' : step === LAST_STEP ? 'Close' : 'Skip for now');

	const needsLocalData = $derived(
		$appSettings.sttMode === 'local' || $appSettings.ttsMode === 'local'
	);
	/** The first local step Settings should open for its one-time download. */
	const dataHash = $derived($appSettings.sttMode === 'local' ? '#speech-to-text' : '#text-to-speech');
	const targetLanguage = $derived(getLanguage($appSettings.targetLanguage));
	/** The on-device voice a first take would use: the language's default (Piper or Supertonic, by language). */
	const localVoice = $derived(targetLanguage ? defaultVoiceOf(targetLanguage) : undefined);
	/** Its download size alone, without the sample rate the voice library also lists ("~64 MB"). */
	const localVoiceSize = $derived(localVoice?.downloadSize.split(' · ')[0]);
	/** The on-device Whisper download this runtime would need (whisper.cpp in the apps, a larger build in a browser). */
	const localSttSize = $derived(
		targetLanguage?.local.stt ? formatBytes(localSttModel(targetLanguage.id).bytes) : undefined
	);
	const studiedLanguage = $derived(targetLanguage?.name ?? $appSettings.targetLanguage);
	const localVoiceUnavailable = $derived(targetLanguage?.local.tts === false);

	/** The coach rows: the chosen one is described by the sentence under it. */
	const providerChoices = $derived(
		PROVIDERS.map((option) => ({
			...option,
			value: option.id,
			describedBy: provider === option.id ? `provider-${option.id}-detail` : undefined
		}))
	);

	/** The read-back rows; an on-device voice the language lacks is greyed out and says why. */
	const voiceChoices = $derived([
		{
			value: 'local' as const,
			name: 'On this device',
			meta: 'private · free · offline',
			disabled: localVoiceUnavailable,
			describedBy: voice === 'local' || localVoiceUnavailable ? 'voice-local-detail' : undefined
		},
		{
			value: 'cloud' as const,
			name: 'ElevenLabs',
			meta: 'needs a key',
			describedBy: voice === 'cloud' ? 'voice-cloud-detail' : undefined
		}
	]);

	const coachSummary = $derived(
		usesCustomEndpoint ? `${providerName} · ${customModel.trim()}` : `${providerName} · Automatic model`
	);

	$effect(() => {
		// A cloud-only language has no on-device voice to choose.
		if (localVoiceUnavailable && voice === 'local') voice = 'cloud';
	});
</script>

<svelte:head><title>Set up onspot</title></svelte:head>

{#snippet fieldError(id: string, message: string)}
	<p class="field-error" {id} role="alert">{message}</p>
{/snippet}

<!-- A choice row's label: its name, and a short fact on the right. -->
{#snippet choiceLabel(name: string, meta: string)}
	<span class="choice-label">
		<span class="choice-name">{name}</span>
		<span class="meta">{meta}</span>
	</span>
{/snippet}

<!-- A text field's own error line: Ark gives its id and ties it to the field; it is still read out at once, as an alert. -->
{#snippet fieldErrorPart(props: PropsFn<'span'>, message: string | undefined)}
	<p class="field-error" {...props()} role="alert" aria-live={undefined}>{message}</p>
{/snippet}

<div class="setup-page">
	<header class="setup-bar">
		<div class="setup-brand">
			<AppLogo size={28} />
			<h1 class="setup-title">Set up onspot</h1>
		</div>
		<Button variant="text" onclick={leaveGuide}>{leaveLabel}</Button>
	</header>

	<div class="setup-scroll">
		<section class="setup-sheet sheet" aria-labelledby="setup-step-title">
			<span class="masking-tape" aria-hidden="true"></span>

			<ol class="setup-steps" aria-label="Setup steps">
				{#each STEPS as label, index (label)}
					{@const isDone = index < step || (index === LAST_STEP && step === LAST_STEP)}
					<li class:done={isDone} aria-current={step === index ? 'step' : undefined}>
						<span class="step-marker" aria-hidden="true">
							{#if isDone}<Check size={14} />{:else}{index + 1}{/if}
						</span>
						{label}
					</li>
				{/each}
			</ol>

			{#if step === 0}
				<div class="setup-step" in:fade={STEP_FADE}>
					<header class="step-head">
						<h2 id="setup-step-title" tabindex="-1" use:focusOnArrival>Connect your coach</h2>
						<p>The coach is the language model that marks your takes. Choose a provider and paste its key.</p>
					</header>

					<RadioGroup class="setup-choices" label="Coach provider" choices={providerChoices} value={provider} onValueChange={chooseProvider}>
						{#snippet choice(option)}{@render choiceLabel(option.name, option.meta)}{/snippet}
						{#snippet detail(option)}
							{#if provider === option.value}
								<p class="choice-detail" id="provider-{option.value}-detail">{option.detail}</p>
							{/if}
						{/snippet}
					</RadioGroup>

					{#if usesCustomEndpoint}
						<div class="field-pair">
							<div class="field">
								<label class="field-label" for="onboarding-base">Endpoint URL</label>
								<TextField
									id="onboarding-base"
									bind:value={customUrl}
									placeholder="https://openrouter.ai/api/v1"
									invalid={coachProblemShown?.field === 'url'}
								>
									{#snippet error(props)}{@render fieldErrorPart(props, coachProblemShown?.message)}{/snippet}
								</TextField>
							</div>
							<div class="field">
								<label class="field-label" for="onboarding-model">Model</label>
								<TextField
									id="onboarding-model"
									bind:value={customModel}
									placeholder={provider === 'openai' ? 'gpt-4o-mini' : 'The model name'}
									invalid={coachProblemShown?.field === 'model'}
								>
									{#snippet error(props)}{@render fieldErrorPart(props, coachProblemShown?.message)}{/snippet}
								</TextField>
							</div>
						</div>
					{/if}

					<div class="field">
						<label class="field-label" for="onboarding-key">{keyLabel}</label>
						<div class="key-row">
							<div class="key-input">
								{#if provider === 'groq'}
									<SecretInput id="onboarding-key" bind:value={groqKey} label={keyLabel} placeholder={keyPlaceholder} errorId={keyErrorId} />
								{:else if provider === 'deepseek'}
									<SecretInput id="onboarding-key" bind:value={deepseekKey} label={keyLabel} placeholder={keyPlaceholder} errorId={keyErrorId} />
								{:else}
									<SecretInput id="onboarding-key" bind:value={customKey} label={keyLabel} placeholder={keyPlaceholder} errorId={keyErrorId} />
								{/if}
							</div>
							<Button class="test-key" onclick={() => void checkCoach()} loading={testing}>Test key</Button>
						</div>

						{#if coachProblemShown?.field === 'key'}
							{@render fieldError('onboarding-key-error', coachProblemShown.message)}
						{/if}
						{#if coachNotice}
							<p class="field-notice" data-tone={coachNoticeTone} role="status">{coachNotice}</p>
						{/if}

						<p class="field-help">
							Kept on this device, never in the synced database.
							{#if provider === 'custom'}
								OpenRouter uses <code>https://openrouter.ai/api/v1</code> and a model name from
								its dashboard. For a server running on this computer, use Settings → Processing →
								LLM → Local instead.
							{:else if keyPage}
								{#if provider === 'groq'}The free plan is enough to start.{/if}
								<a class="setup-link" href={keyPage} target="_blank" rel="noreferrer">
									Create your {providerName} key
									<ArrowUpRight size={14} aria-hidden="true" />
								</a>
							{/if}
						</p>
					</div>

					{#if provider === 'groq'}
						<div class="toggle-row">
							<div class="toggle-text">
								<label class="field-label" for="onboarding-groq-stt">Use Groq for speech-to-text too</label>
								<p class="field-help">
									The same key transcribes your speech{#if localSttSize}, so you can start without the
										{localSttSize} Whisper download{/if}. Cloud speech uses your Groq limits.
								</p>
							</div>
							<Switch
								id="onboarding-groq-stt"
								checked={useGroqForStt}
								label="Use Groq for speech-to-text too"
								ontoggle={() => (useGroqForStt = !useGroqForStt)}
							/>
						</div>
					{:else}
						<p class="field-help">
							Speech-to-text stays on this device for now. Install its language data in Settings
							before your first take.
						</p>
					{/if}

					<div class="setup-actions">
						<Button variant="text" onclick={continueWithoutCheck} disabled={testing}>Skip the check</Button>
						<Button variant="primary" onclick={() => void continueFromCoach()} loading={testing}>
							Continue
						</Button>
					</div>
				</div>
			{:else if step === 1}
				<div class="setup-step" in:fade={STEP_FADE}>
					<header class="step-head">
						<h2 id="setup-step-title" tabindex="-1" use:focusOnArrival>Choose how corrections sound</h2>
						<p>Every take can be read back to you. You can change the voice later in Settings.</p>
					</header>

					{#if localVoiceUnavailable && targetLanguage}
						<p class="setup-note">
							<Info size={16} aria-hidden="true" />
							{targetLanguage.name} has no on-device voice yet, so read-back uses ElevenLabs for now.
						</p>
					{/if}

					<RadioGroup class="setup-choices" label="Read-back voice" choices={voiceChoices} bind:value={voice} onValueChange={clearVoiceError}>
						{#snippet choice(option)}{@render choiceLabel(option.name, option.meta)}{/snippet}
						{#snippet detail(option)}
							{#if option.value === 'local' && localVoiceUnavailable}
								<p class="choice-detail" id="voice-local-detail">Not available for {studiedLanguage} yet</p>
							{:else if option.value === 'local' && voice === 'local'}
								<p class="choice-detail" id="voice-local-detail">
									{#if localVoice}
										{localVoice.name} is clear but flatter. One-time download ({localVoiceSize}) in
										Settings.
									{:else}
										On-device voices are clear but flatter. One-time download in Settings.
									{/if}
								</p>
							{:else if option.value === 'cloud' && voice === 'cloud'}
								<p class="choice-detail" id="voice-cloud-detail">
									Sounds more natural. Uses your ElevenLabs key and monthly credits.
								</p>
							{/if}
						{/snippet}
					</RadioGroup>

					{#if voice === 'cloud'}
						<div class="field">
							<label class="field-label" for="onboarding-eleven">ElevenLabs API key</label>
							<SecretInput
								id="onboarding-eleven"
								bind:value={elevenKey}
								label="ElevenLabs API key"
								placeholder="Paste your ElevenLabs key"
								errorId={voiceError ? 'onboarding-eleven-error' : undefined}
							/>
							{#if voiceError}
								{@render fieldError('onboarding-eleven-error', voiceError)}
							{/if}
							<p class="field-help">
								Premade voices work on the free plan.
								<a class="setup-link" href="https://elevenlabs.io/app/settings/api-keys" target="_blank" rel="noreferrer">
									Create an ElevenLabs key
									<ArrowUpRight size={14} aria-hidden="true" />
								</a>
							</p>
						</div>
					{/if}

					<div class="setup-actions">
						<Button variant="text" onclick={() => goToStep(0)}>Back</Button>
						<Button variant="primary" onclick={continueFromVoice}>Continue</Button>
					</div>
				</div>
			{:else}
				<div class="setup-step" in:fade={STEP_FADE}>
					<header class="step-head">
						<h2 id="setup-step-title" tabindex="-1" use:focusOnArrival>You are ready to speak</h2>
						<p>Here is what onspot will use. Your first take will be transcribed, corrected and read back.</p>
					</header>

					<dl class="setup-summary">
						<dt>Coach</dt>
						<dd>{coachSummary}</dd>
						<dt>Speech-to-text</dt>
						<dd>{$appSettings.sttMode === 'cloud' ? 'Groq Whisper (cloud)' : 'On this device (Whisper)'}</dd>
						<dt>Voice</dt>
						<dd>{voice === 'cloud' ? 'ElevenLabs (cloud)' : `On this device · ${localVoice?.name ?? 'on-device voice'}`}</dd>
						<dt>Studying</dt>
						<dd>{studiedLanguage}</dd>
					</dl>

					{#if needsLocalData}
						<div class="data-row">
							<p>Install the language data before your first take: one download, then it works offline.</p>
							<Button href={`${pageHref('/settings')}${dataHash}`}>Open Settings</Button>
						</div>
					{/if}

					<div class="setup-actions">
						<Button variant="text" onclick={() => goToStep(1)}>Back</Button>
						<Button variant="primary" onclick={() => void finish()}>Start practising</Button>
					</div>
				</div>
			{/if}
		</section>
	</div>
</div>

<style>
	.setup-page {
		display: flex;
		height: 100%;
		flex-direction: column;
		min-height: 0;
	}

	/* ── Bar ───────────────────────────────────────────────────────── */

	.setup-bar {
		display: flex;
		flex: 0 0 auto;
		align-items: center;
		justify-content: space-between;
		gap: 16px;
		padding: 12px var(--page-gutter);
		border-bottom: 1px solid var(--sheet-line);
	}
	.setup-brand {
		display: flex;
		min-width: 0;
		align-items: center;
		gap: 12px;
	}
	.setup-title {
		font-size: 0.9375rem;
		font-weight: 500;
		line-height: 1.25rem;
	}

	/* ── The sheet: one taped page of the notebook ─────────────────── */

	.setup-scroll {
		flex: 1 1 auto;
		min-height: 0;
		overflow-y: auto;
		/* Room above the sheet for its tape. */
		padding: 32px var(--page-gutter) 48px;
	}

	.setup-sheet {
		position: relative;
		width: 100%;
		max-width: 40rem;
		margin: 0 auto;
		padding: 32px;
	}

	.setup-steps {
		display: flex;
		flex-wrap: wrap;
		gap: 8px 24px;
		margin: 0 0 24px;
		padding: 0 0 16px;
		border-bottom: 1px solid var(--sheet-line);
		list-style: none;
	}
	.setup-steps li {
		display: flex;
		align-items: center;
		gap: 6px;
		color: var(--faint);
		font-size: 0.8125rem;
		line-height: 1.25rem;
	}
	.setup-steps li.done {
		color: var(--muted-foreground);
	}
	.setup-steps li[aria-current='step'] {
		color: var(--foreground);
		font-weight: 500;
	}
	.step-marker {
		display: inline-grid;
		width: 16px;
		place-items: center;
		font-family: var(--font-mono);
		font-size: 0.75rem;
		font-weight: 400;
		font-variant-numeric: tabular-nums;
	}

	.setup-step {
		display: grid;
		gap: 24px;
	}

	.step-head h2 {
		font-family: var(--font-serif);
		font-size: 1.5rem;
		font-weight: 500;
		line-height: 2rem;
	}
	/* The heading takes focus only to keep the keyboard's place between steps; it is not a control. */
	.step-head h2:focus {
		outline: none;
	}
	.step-head p {
		max-width: 60ch;
		margin-top: 4px;
		color: var(--muted-foreground);
		font-size: 0.875rem;
		line-height: 1.375rem;
	}

	/* ── Choice lists: ruled radio rows ────────────────────────────── */

	/* A row's name and its fact share one line, the fact on the right, and wrap under it on a narrow phone. */
	.choice-label {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		justify-content: space-between;
		gap: 0 12px;
	}
	.choice-name {
		color: var(--foreground);
		font-size: 0.9375rem;
		font-weight: 500;
		line-height: 1.5rem;
	}
	.choice-detail {
		margin: 2px 0 4px;
		/* Under the name, past the radio. */
		padding-left: 28px;
		color: var(--muted-foreground);
		font-size: 0.8125rem;
		line-height: 1.25rem;
	}

	/* ── Fields ────────────────────────────────────────────────────── */

	.field {
		display: grid;
		gap: 8px;
		min-width: 0;
	}
	.field-pair {
		display: grid;
		gap: 16px;
	}
	@media (min-width: 640px) {
		.field-pair {
			grid-template-columns: minmax(0, 1.4fr) minmax(0, 1fr);
		}
	}

	.field-label {
		color: var(--foreground);
		font-size: 0.8125rem;
		font-weight: 500;
		line-height: 1.25rem;
	}
	.field-help,
	.field-error,
	.field-notice {
		font-size: 0.8125rem;
		line-height: 1.25rem;
	}
	.field-help {
		color: var(--muted-foreground);
	}
	.field-error,
	.field-notice[data-tone='error'] {
		color: var(--error);
		overflow-wrap: anywhere;
	}
	.field-notice[data-tone='good'] {
		color: var(--good);
		overflow-wrap: anywhere;
	}
	.field-help code {
		padding: 0 4px;
		border-radius: var(--radius-tag);
		background: var(--surface-2);
		color: var(--foreground);
		font-family: var(--font-mono);
		font-size: 0.75rem;
	}

	.key-row {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.key-input {
		flex: 1 1 auto;
		min-width: 0;
	}
	.key-row :global(.test-key) {
		flex: none;
		white-space: nowrap;
	}

	.setup-link {
		display: inline-flex;
		align-items: center;
		gap: 2px;
		color: var(--foreground);
		text-decoration: underline;
		text-decoration-color: var(--muted-foreground);
		text-underline-offset: 3px;
	}
	.setup-link:hover {
		text-decoration-color: currentColor;
	}

	.toggle-row {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
		gap: 16px;
	}
	.toggle-text {
		display: grid;
		gap: 2px;
		min-width: 0;
	}

	.setup-note {
		display: flex;
		align-items: flex-start;
		gap: 8px;
		color: var(--muted-foreground);
		font-size: 0.8125rem;
		line-height: 1.25rem;
	}
	.setup-note :global(svg) {
		flex: none;
		margin-top: 2px;
	}

	/* ── Finish ────────────────────────────────────────────────────── */

	.setup-summary {
		display: grid;
		grid-template-columns: 9rem minmax(0, 1fr);
		margin: 0;
		border-top: 1px solid var(--sheet-line);
		font-size: 0.875rem;
		line-height: 1.25rem;
	}
	.setup-summary dt,
	.setup-summary dd {
		margin: 0;
		padding-block: 8px;
		border-bottom: 1px solid var(--sheet-line);
	}
	.setup-summary dt {
		color: var(--muted-foreground);
	}
	.setup-summary dd {
		color: var(--foreground);
		font-weight: 500;
		overflow-wrap: anywhere;
	}

	.data-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px 16px;
	}
	.data-row p {
		flex: 1 1 16rem;
		color: var(--muted-foreground);
		font-size: 0.875rem;
		line-height: 1.375rem;
	}

	/* ── Actions ───────────────────────────────────────────────────── */

	.setup-actions {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding-top: 16px;
		border-top: 1px solid var(--sheet-line);
	}
	/* Straight after a ruled list, the list's last line already closes the step. */
	:global(.setup-choices) + .setup-actions {
		padding-top: 0;
		border-top: 0;
	}

	/* ── Phones ────────────────────────────────────────────────────── */

	@media (max-width: 640px) {
		.setup-sheet {
			padding: 24px 16px;
		}
		.step-head h2 {
			font-size: 1.25rem;
			line-height: 1.75rem;
		}
		.setup-summary {
			grid-template-columns: 7.5rem minmax(0, 1fr);
		}
	}
</style>
