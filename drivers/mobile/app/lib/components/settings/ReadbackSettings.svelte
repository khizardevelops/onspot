<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	import { tick } from 'svelte';
	import {
		SPEECH_PACES,
		appSettings,
		resetVoiceTuning,
		setSetting,
		setVoiceTuning,
		voiceTuning
	} from '#lib/stores/settings.js';
	import { elevenLabsApiKey, openaiApiKey } from '#lib/stores/secrets.js';
	import { ttsApiRequiresKey } from '#lib/stores/ttsConfig.js';
	import {
		listElevenLabsVoices,
		type ElevenLabsVoice,
		type LibraryAccess
	} from '#lib/speech/tts/cloud/elevenLabsVoices.js';
	import {
		libraryRefusedKeys,
		libraryVoicesRefused,
		replaceUnusableElevenLabsVoice
	} from '#lib/stores/elevenLabsVoice.js';
	import {
		explanationVoicesFor,
		getExplanationVoice,
		getInstructionLanguage,
		getLanguage,
		getVoice,
		isNeutralTuning,
		requireLanguage,
		type VoiceTuning
	} from '#lib/languages/index.js';
	import { downloadLanguageData, languageData } from '#lib/stores/languageData.js';
	import { formatBytes } from '#lib/utils/bytes.js';
	import { countLabel } from '#lib/utils/plural.js';
	import { listLocalVoices } from '#lib/speech/tts/service.js';
	import { tuningBands } from '#lib/utils/audioEffects.js';
	import { pauseVoicePreview, playVoicePreview, ttsPreview } from '#lib/stores/ttsPreview.js';
	import VoicePreview from '#lib/components/VoicePreview.svelte';
	import SettingRow from '#lib/components/settings/SettingRow.svelte';
	import SettingSelect from '#lib/components/settings/SettingSelect.svelte';
	import SettingTextField from '#lib/components/settings/SettingTextField.svelte';
	import VoicePicker, { type VoiceOption } from '#lib/components/settings/VoicePicker.svelte';
	import VoiceTrigger from '#lib/components/settings/VoiceTrigger.svelte';
	import LanguageSupportNotice from '#lib/components/settings/LanguageSupportNotice.svelte';
	import { openVoiceLibrary, voiceLibrary } from '#lib/stores/voiceLibrary.js';
	import SecretInput from '#lib/components/settings/SecretInput.svelte';
	import VoiceEqualizer from '#lib/components/settings/VoiceEqualizer.svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import { Download, ExternalLink, Loader2, Pause, Play, RefreshCw, RotateCcw } from '@lucide/svelte';

	const TTS_PROVIDERS = [
		{ value: 'elevenlabs', label: 'ElevenLabs' },
		{ value: 'openai', label: 'OpenAI / local server' }
	];

	const OPENAI_PRESETS = [
		{
			value: 'openai',
			label: 'OpenAI',
			url: 'https://api.openai.com/v1',
			model: 'gpt-4o-mini-tts',
			voice: 'alloy'
		},
		{
			value: 'local',
			label: 'Local server',
			url: 'http://localhost:8880/v1',
			model: 'tts-1',
			voice: 'alloy'
		},
		{ value: 'custom', label: 'Custom', url: '', model: '', voice: '' }
	];

	const OPENAI_VOICES = [
		{ value: 'alloy', label: 'Alloy', description: 'Balanced and neutral' },
		{ value: 'ash', label: 'Ash', description: 'Clear and conversational' },
		{ value: 'ballad', label: 'Ballad', description: 'Warm and melodic' },
		{ value: 'coral', label: 'Coral', description: 'Bright and expressive' },
		{ value: 'echo', label: 'Echo', description: 'Smooth and measured' },
		{ value: 'fable', label: 'Fable', description: 'Narrative and expressive' },
		{ value: 'nova', label: 'Nova', description: 'Friendly and energetic' },
		{ value: 'onyx', label: 'Onyx', description: 'Deep and authoritative' },
		{ value: 'sage', label: 'Sage', description: 'Calm and thoughtful' },
		{ value: 'shimmer', label: 'Shimmer', description: 'Light and upbeat' },
		{ value: 'verse', label: 'Verse', description: 'Natural and versatile' }
	];

	const language = $derived(getLanguage($appSettings.targetLanguage));
	const local = $derived($appSettings.ttsMode === 'local' && language?.local.tts !== false);
	const provider = $derived($appSettings.ttsCloudProvider);
	const voices = $derived(listLocalVoices($appSettings.targetLanguage));
	const tuning = $derived(voiceTuning($appSettings, $appSettings.ttsVoice));
	const tuningActive = $derived(!isNeutralTuning(tuning));
	const voiceLabel = $derived(
		voices.find((voice) => voice.id === $appSettings.ttsVoice)?.label ?? 'this voice'
	);
	const bands = $derived(
		tuningBands(getVoice($appSettings.targetLanguage, $appSettings.ttsVoice)?.processing)
	);
	const previewPlaying = $derived($ttsPreview.playing);
	const apiNeedsKey = $derived(ttsApiRequiresKey($appSettings));

	let elevenVoices = $state<ElevenLabsVoice[]>([]);
	/** True once the account's voices have loaded, so a saved voice missing from them can be flagged. */
	let elevenVoicesLoaded = $state(false);
	let refreshingVoices = $state(false);
	let voiceMessage = $state('');
	let showAdvanced = $state(false);
	let advancedSection = $state<HTMLElement | null>(null);
	/** Key whose voices were already requested automatically, so it runs once per key. */
	let autoLoadedKey = '';

	// With a saved key, the picker should already list the account's voices instead
	// of asking for a manual refresh. A failed silent load keeps the manual button.
	$effect(() => {
		const key = $elevenLabsApiKey.trim();
		if (!key || key === autoLoadedKey) return;
		autoLoadedKey = key;
		void refreshVoices(true);
	});

	// When ElevenLabs refuses a library voice for this key (a take or a preview
	// hit HTTP 402), list the voices again so the ones it cannot use disappear.
	/** Key whose voices were listed again after a refusal, so it happens once per key. */
	let relistedAfterRefusal = '';
	$effect(() => {
		const key = $elevenLabsApiKey.trim();
		const refused = $libraryRefusedKeys && libraryVoicesRefused(key);
		if (!refused || key === relistedAfterRefusal || !elevenVoicesLoaded) return;
		relistedAfterRefusal = key;
		void refreshVoices(true);
	});

	/** Why library voices are missing from the list, in the learner's terms. */
	const HIDDEN_REASON: Record<Exclude<LibraryAccess, 'allowed'>, string> = {
		'free-plan': 'the free plan cannot use them through the API',
		refused: 'ElevenLabs refused one for this key, so its plan cannot use them',
		unknown:
			'this key cannot read your plan. If you are on a paid plan, give the key the "User: Read" permission and refresh'
	};

	const elevenModelOptions = $derived.by(() => {
		const options = [
			{ value: 'eleven_multilingual_v2', label: 'Multilingual v2 · best quality' },
			{ value: 'eleven_turbo_v2_5', label: 'Turbo v2.5 · faster, half the credits' }
		];
		const current = $appSettings.elevenLabsModel;
		if (current && !options.some((option) => option.value === current)) {
			options.push({ value: current, label: `${current} (saved)` });
		}
		return options;
	});

	const apiPreset = $derived.by(() => {
		const url = $appSettings.ttsApiBaseUrl.trim().replace(/\/+$/, '');
		if (url === 'https://api.openai.com/v1') return 'openai';

		try {
			const host = new URL(url).hostname;
			if (host === 'localhost' || host === '127.0.0.1') return 'local';
		} catch {
			// An incomplete URL is a custom endpoint until it is fixed.
		}

		return 'custom';
	});

	const chosenTargetVoice = $derived(getVoice($appSettings.targetLanguage, $appSettings.ttsVoice));

	/** What each speaking pace is called next to its percentage. */
	const PACE_NAMES: Record<(typeof SPEECH_PACES)[number], string> = { 0.8: 'slow', 0.9: 'relaxed', 1: 'natural', 1.1: 'brisk' };
	const paceOptions = SPEECH_PACES.map((pace) => ({ value: String(pace), label: `${Math.round(pace * 100)}% · ${PACE_NAMES[pace]}` }));

	/*
	 * The voice for explanations, in the language of instruction. It is chosen,
	 * tried and downloaded in the voice library; this row shows the choice and
	 * installs it with the language data.
	 */
	const targetLanguage = $derived(requireLanguage($appSettings.targetLanguage));
	const instruction = $derived(getInstructionLanguage($appSettings.instructionLanguage));
	const hasExplanationVoices = $derived(explanationVoicesFor(instruction.id).length > 0);
	const chosenExplanationVoice = $derived(getExplanationVoice(instruction.id, $appSettings.explanationVoice));

	/*
	 * A saved voice that is not in the list is named "Saved voice"; its raw id
	 * (e.g. "Xb7hH8MSUJpSbSDYk0k2") is a figure, shown in the meta face in the
	 * picker only.
	 */
	const elevenVoiceOptions = $derived.by((): VoiceOption[] => {
		const options: VoiceOption[] = elevenVoices.map((voice) => ({
			value: voice.id,
			label: voice.name,
			description: voice.description || 'ElevenLabs account voice'
		}));
		const current = $appSettings.elevenLabsVoiceId;
		if (current && !options.some((option) => option.value === current)) {
			// Not among the voices this key can use: a hidden library voice, or a
			// voice removed from the account.
			options.unshift({
				value: current,
				label: 'Saved voice',
				description: elevenVoicesLoaded
					? 'Not available to this account · choose another voice'
					: $elevenLabsApiKey.trim()
						? 'Refresh to load your account voices'
						: 'Add your API key to load your voices',
				meta: current
			});
		}
		if (!current) {
			options.unshift({ value: '', label: elevenVoices.length > 0 ? 'Choose a voice' : 'Refresh to load voices' });
		}
		return options;
	});

	const openAiVoiceOptions = $derived.by((): VoiceOption[] => {
		const options: VoiceOption[] = [...OPENAI_VOICES];
		const current = $appSettings.ttsApiVoice;
		if (current && !options.some((option) => option.value === current)) {
			options.unshift({
				value: current,
				label: 'Saved voice',
				description: 'Not a built-in OpenAI voice · choose one below',
				meta: current
			});
		}
		if (!current) {
			options.unshift({ value: '', label: 'Choose a voice' });
		}
		return options;
	});

	const previewLoading = $derived($ttsPreview.status === 'loading');
	const previewAvailable = $derived(
		local ||
			(provider === 'elevenlabs'
				? Boolean(
						$elevenLabsApiKey.trim() &&
						$appSettings.elevenLabsModel.trim() &&
						$appSettings.elevenLabsVoiceId.trim()
					)
				: Boolean(
						$appSettings.ttsApiBaseUrl.trim() &&
						$appSettings.ttsApiModel.trim() &&
						$appSettings.ttsApiVoice.trim() &&
						(!apiNeedsKey || $openaiApiKey.trim())
					))
	);
	const previewLabel = $derived(
		previewLoading ? 'Generating…' : previewPlaying ? 'Pause preview' : 'Preview voice'
	);

	function togglePreview(): void {
		if (previewPlaying) pauseVoicePreview();
		else void playVoicePreview();
	}

	function updateTuning(key: keyof VoiceTuning, value: number): void {
		setVoiceTuning($appSettings.ttsVoice, { [key]: value } as Partial<VoiceTuning>);
	}

	function showAdvancedSettings(): void {
		if (showAdvanced) return;
		showAdvanced = true;
		void tick().then(() => {
			const reduced = matchMedia('(prefers-reduced-motion: reduce)').matches;
			advancedSection?.scrollIntoView({ behavior: reduced ? 'auto' : 'smooth', block: 'center' });
		});
	}

	function chooseProvider(value: string): void {
		setSetting('ttsCloudProvider', value as 'elevenlabs' | 'openai');
		voiceMessage = '';
	}

	function chooseOpenAiPreset(value: string): void {
		const preset = OPENAI_PRESETS.find((entry) => entry.value === value);
		if (!preset) return;
		if (preset.url) setSetting('ttsApiBaseUrl', preset.url);
		if (preset.model) setSetting('ttsApiModel', preset.model);
		if (preset.voice) setSetting('ttsApiVoice', preset.voice);
	}

	async function refreshVoices(silent = false): Promise<void> {
		if (refreshingVoices) return;
		refreshingVoices = true;
		if (!silent) voiceMessage = '';

		try {
			const apiKey = $elevenLabsApiKey;
			const { voices, hiddenLibraryVoices, libraryAccess } = await listElevenLabsVoices(apiKey, {
				libraryRefused: libraryVoicesRefused(apiKey)
			});
			elevenVoices = voices;
			elevenVoicesLoaded = true;

			// A saved voice the plan certainly cannot use would fail on the next take;
			// swap it now. With an unreadable plan, the first refusal does it instead.
			const savedVoice = $appSettings.elevenLabsVoiceId;
			const savedVoiceUsable = voices.some((voice) => voice.id === savedVoice);
			const planCannotUseLibrary = libraryAccess === 'free-plan' || libraryAccess === 'refused';
			if (savedVoice && !savedVoiceUsable && planCannotUseLibrary) replaceUnusableElevenLabsVoice();

			const found = countLabel(voices.length, 'voice');
			const summary = silent ? `${found} from your account` : `Found ${found}`;
			const hidden =
				hiddenLibraryVoices > 0 && libraryAccess !== 'allowed'
					? `. ${countLabel(hiddenLibraryVoices, 'Voice Library voice')} hidden: ${HIDDEN_REASON[libraryAccess]}`
					: '';
			voiceMessage = summary + hidden;
		} catch (error) {
			voiceMessage = silent ? '' : error instanceof Error ? error.message : String(error);
			if (silent) autoLoadedKey = '';
		} finally {
			refreshingVoices = false;
		}
	}
</script>

{#snippet previewButton()}
	<Button
		class="small-button"
		disabled={previewLoading || !previewAvailable}
		onclick={togglePreview}
	>
		{#snippet icon()}
			{#if previewLoading}
				<Loader2 class="size-3.5 animate-spin" />
			{:else if previewPlaying}
				<Pause class="size-3.5" />
			{:else}
				<Play class="size-3.5" />
			{/if}
		{/snippet}
		{previewLabel}
	</Button>
{/snippet}

{#snippet links(items: { href: string; label: string }[])}
	<p class="ink-link settings-links mt-2 @md/field-group:justify-end">
		{#each items as link (link.href)}
			<a href={link.href} target="_blank" rel="noreferrer" class="ink-link settings-link">
				{link.label} <ExternalLink class="size-3" aria-hidden="true" />
			</a>
		{/each}
	</p>
{/snippet}

<LanguageSupportNotice steps={['text-to-speech']} />

{#if local}
	<SettingRow label="Voice" for="ttsVoice">
		<VoiceTrigger
			id="ttsVoice"
			label={chosenTargetVoice?.name ?? 'Choose a voice'}
			meta={chosenTargetVoice?.downloadSize}
			expanded={$voiceLibrary.open === 'target'}
			opens="panel"
			controls={$voiceLibrary.open === 'target' ? 'voice-library' : undefined}
			onclick={() => openVoiceLibrary('target')}
		/>
		{#snippet below()}
			{#if !showAdvanced}
				<p class="mt-2 flex flex-wrap items-center gap-x-2 text-xs text-muted-foreground @md/field-group:justify-end">
					{tuningActive ? 'Equalizer adjusted for this voice' : 'Four-band equalizer'}
					<button type="button" class="ink-link settings-link" onclick={showAdvancedSettings}>Adjust</button>
				</p>
			{/if}
		{/snippet}
	</SettingRow>

	{#if showAdvanced}
		<div bind:this={advancedSection} class="equalizer setting-reveal">
			<div class="mb-3 flex items-start justify-between gap-3">
				<div class="min-w-0">
					<p class="text-sm leading-5 font-medium">Equalizer</p>
					<p class="max-w-sm text-xs leading-4 text-muted-foreground">
						Tunes {voiceLabel} from its approved sound, for every reply, word and preview
					</p>
				</div>
				<Button
					class="small-button shrink-0"
					disabled={!tuningActive}
					onclick={() => resetVoiceTuning($appSettings.ttsVoice)}
				>
					{#snippet icon()}<RotateCcw class="size-3.5" />{/snippet}
					Reset
				</Button>
			</div>

			<VoiceEqualizer {tuning} {bands} playing={previewPlaying} onchange={updateTuning} />
			<p class="mt-2 text-xs leading-4 text-muted-foreground">
				Loop the preview below to hear changes · double-tap a knob to zero it
			</p>
		</div>
	{/if}

	<SettingRow
		label="Speaking pace"
		for="targetSpeechPace"
		hint={`Read-back, tapped words and the ${targetLanguage.name} in explanations`}
	>
		<SettingSelect
			id="targetSpeechPace"
			label="Speaking pace"
			options={paceOptions}
			value={String($appSettings.targetSpeechPace)}
			onchange={(value) => setSetting('targetSpeechPace', Number(value))}
		/>
	</SettingRow>

	<SettingRow
		label={`${instruction.name} voice`}
		for="explanationVoice"
		hint={hasExplanationVoices
			? `Reads explanations; their ${targetLanguage.name} words keep the voice above`
			: `No on-device ${instruction.name} voice yet: explanations use Cloud text-to-speech`}
	>
		{#if hasExplanationVoices}
			<VoiceTrigger
				id="explanationVoice"
				label={chosenExplanationVoice?.name ?? 'Choose a voice'}
				meta={chosenExplanationVoice?.downloadSize}
				detail={chosenExplanationVoice ? undefined : 'Try them in the voice library'}
				expanded={$voiceLibrary.open === 'explanation'}
				opens="panel"
				controls={$voiceLibrary.open === 'explanation' ? 'voice-library' : undefined}
				onclick={() => openVoiceLibrary('explanation')}
			/>
		{/if}
		{#snippet below()}
			{#if hasExplanationVoices}
				<p class="mt-2 flex flex-wrap items-center gap-x-2 gap-y-1 text-xs text-muted-foreground @md/field-group:justify-end">
					{!chosenExplanationVoice
						? 'Pick one to hear explanations on this device'
						: $languageData.installed.explanationVoice
							? 'Installed on this device'
							: 'Not installed yet'}
					{#if chosenExplanationVoice && !$languageData.installed.explanationVoice && $languageData.status !== 'checking'}
						<Button
							class="small-button"
							disabled={$languageData.status === 'downloading'}
							onclick={() => void downloadLanguageData()}
						>
							{#snippet icon()}<Download class="size-3.5" />{/snippet}
							{$languageData.status === 'downloading'
								? 'Installing…'
								: `Install${$languageData.pending?.explanationVoice ? ` · ${formatBytes($languageData.pending.explanationVoice)}` : ''}`}
						</Button>
					{/if}
				</p>
			{/if}
		{/snippet}
	</SettingRow>
{:else}
	<SettingRow label="Provider" for="ttsProvider">
		<SettingSelect
			id="ttsProvider"
			label="Cloud text-to-speech provider"
			options={TTS_PROVIDERS}
			value={provider}
			onchange={chooseProvider}
		/>
	</SettingRow>

	{#if provider === 'elevenlabs'}
		<SettingRow label="API key" for="elevenLabsKey" hint="The free plan has a monthly character allowance">
			<SecretInput id="elevenLabsKey" label="ElevenLabs API key" bind:value={$elevenLabsApiKey} />
			{#snippet below()}
				{@render links([
					{ href: 'https://elevenlabs.io/app/settings/api-keys', label: 'ElevenLabs API keys' },
					{ href: 'https://elevenlabs.io/voice-library', label: 'Voice library' }
				])}
			{/snippet}
		</SettingRow>
		<SettingRow label="Model" for="elevenLabsModel">
			<SettingSelect
				id="elevenLabsModel"
				label="ElevenLabs model"
				options={elevenModelOptions}
				value={$appSettings.elevenLabsModel}
				onchange={(value) => setSetting('elevenLabsModel', value)}
			/>
		</SettingRow>
		<SettingRow
			label="Voice"
			for="elevenLabsVoice"
			hint={`Any voice speaks the model's languages; pick one that sounds right in ${targetLanguage.name}`}
		>
			<VoicePicker
				id="elevenLabsVoice"
				title="ElevenLabs voice"
				options={elevenVoiceOptions}
				value={$appSettings.elevenLabsVoiceId}
				onchange={(value) => {
					if (value) setSetting('elevenLabsVoiceId', value);
				}}
				note={voiceMessage}
			>
				{#snippet footer()}
					{@render previewButton()}
					<Button
						class="small-button"
						onclick={() => void refreshVoices()}
						disabled={refreshingVoices}
					>
						{#snippet icon()}<RefreshCw class="size-3.5 {refreshingVoices ? 'animate-spin' : ''}" />{/snippet}
						{refreshingVoices ? 'Refreshing…' : 'Refresh list'}
					</Button>
				{/snippet}
			</VoicePicker>
		</SettingRow>
	{:else}
		<SettingRow label="Endpoint" for="ttsApiPreset">
			<SettingSelect
				id="ttsApiPreset"
				label="Speech API"
				options={OPENAI_PRESETS.map((preset) => ({ value: preset.value, label: preset.label }))}
				value={apiPreset}
				onchange={chooseOpenAiPreset}
			/>
		</SettingRow>
		<SettingRow
			label="Base URL"
			for="ttsApiBaseUrl"
			hint={apiPreset === 'openai'
				? undefined
				: `A /v1 server that speaks ${targetLanguage.name} and takes OpenAI's /audio/speech request`}
		>
			<SettingTextField
				id="ttsApiBaseUrl"
				value={$appSettings.ttsApiBaseUrl}
				placeholder="https://api.openai.com/v1"
				oninput={(next) => setSetting('ttsApiBaseUrl', next)}
			/>
		</SettingRow>
		<SettingRow label="Model" for="ttsApiModel">
			<SettingTextField
				id="ttsApiModel"
				value={$appSettings.ttsApiModel}
				placeholder="gpt-4o-mini-tts"
				oninput={(next) => setSetting('ttsApiModel', next)}
			/>
		</SettingRow>
		<SettingRow
			label="Voice"
			for={apiPreset === 'openai' ? 'ttsApiVoiceSelect' : 'ttsApiVoice'}
			hint={apiPreset === 'openai' ? undefined : 'The voice id your speech server expects'}
		>
			{#if apiPreset === 'openai'}
				<VoicePicker
					id="ttsApiVoiceSelect"
					title="OpenAI voice"
					options={openAiVoiceOptions}
					value={$appSettings.ttsApiVoice}
					onchange={(value) => {
						if (value) setSetting('ttsApiVoice', value);
					}}
				>
					{#snippet footer()}{@render previewButton()}{/snippet}
				</VoicePicker>
			{:else}
				<SettingTextField
					id="ttsApiVoice"
					value={$appSettings.ttsApiVoice}
					placeholder="alloy"
					oninput={(next) => setSetting('ttsApiVoice', next)}
				/>
			{/if}
			{#snippet below()}
				{#if apiPreset !== 'openai'}
					<div class="mt-2 flex flex-wrap items-center gap-2 @md/field-group:justify-end">
						{@render previewButton()}
					</div>
				{/if}
			{/snippet}
		</SettingRow>
		<SettingRow
			label="API key"
			for="ttsApiKey"
			hint={apiNeedsKey ? 'Required by OpenAI' : 'Not needed for this local endpoint'}
		>
			<SecretInput id="ttsApiKey" label="Text-to-speech API key" bind:value={$openaiApiKey} />
			{#snippet below()}
				{#if apiNeedsKey}
					{@render links([{ href: 'https://platform.openai.com/api-keys', label: 'OpenAI API keys' }])}
				{/if}
			{/snippet}
		</SettingRow>
	{/if}
{/if}

<VoicePreview />

<style>
	/* The equalizer opens under its voice as one more row of the panel, on the same hairline. */
	.equalizer {
		padding: 0.75rem 0;
		border-bottom: 1px solid var(--border);
	}
</style>
