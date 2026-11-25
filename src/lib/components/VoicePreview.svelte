<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * Settings → Text-to-speech: the chosen voice reading the language's sample
	 * sentence. It is one more block of the step's panel (no box of its own):
	 * its state in the meta face, the sentence as written text, and the keys.
	 */
	import { onDestroy } from 'svelte';
	import { getLanguage } from '#lib/languages/index.js';
	import { appSettings } from '#lib/stores/settings.js';
	import { elevenLabsApiKey, openaiApiKey } from '#lib/stores/secrets.js';
	import { ttsApiRequiresKey } from '#lib/stores/ttsConfig.js';
	import {
		pauseVoicePreview,
		playVoicePreview,
		regenerateVoicePreview,
		stopVoicePreview,
		toggleVoicePreviewLoop,
		ttsPreview
	} from '#lib/stores/ttsPreview.js';
	import ConfirmDialog from '#lib/components/ConfirmDialog.svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import ToggleButton from '#lib/components/ui/ToggleButton.svelte';
	import Progress from '#lib/components/ui/Progress.svelte';
	import { AlertTriangle, Loader2, Pause, Play, Repeat, RotateCcw } from '@lucide/svelte';

	const language = $derived(getLanguage($appSettings.targetLanguage));
	const loading = $derived($ttsPreview.status === 'loading');
	const playing = $derived($ttsPreview.playing);
	const failed = $derived($ttsPreview.status === 'error');
	const local = $derived($appSettings.ttsMode === 'local');
	const provider = $derived($appSettings.ttsCloudProvider);
	const apiBase = $derived(
		provider === 'elevenlabs' ? 'https://api.elevenlabs.io/v1' : $appSettings.ttsApiBaseUrl
	);
	const apiModel = $derived(
		provider === 'elevenlabs' ? $appSettings.elevenLabsModel : $appSettings.ttsApiModel
	);
	const apiVoice = $derived(
		provider === 'elevenlabs' ? $appSettings.elevenLabsVoiceId : $appSettings.ttsApiVoice
	);
	const apiKey = $derived(provider === 'elevenlabs' ? $elevenLabsApiKey : $openaiApiKey);
	const apiNeedsKey = $derived(ttsApiRequiresKey($appSettings));
	const available = $derived(
		local ||
			(Boolean(apiBase) &&
				Boolean(apiModel) &&
				Boolean(apiVoice) &&
				(!apiNeedsKey || Boolean(apiKey)))
	);
	const unavailableHint = $derived(
		provider === 'elevenlabs'
			? 'Add an ElevenLabs API key to preview the cloud voice'
			: apiNeedsKey
				? 'Add an OpenAI API key to preview cloud voices'
				: 'Start the local speech server and set its model and voice to preview it'
	);

	/** Where the preview is, in a word: a figure while it is made, then its state. */
	const previewState = $derived.by(() => {
		if (loading) return `${Math.round($ttsPreview.progress)}%`;
		if (failed) return 'Failed';
		if (playing) return local ? 'Playing live' : 'Playing';
		if ($ttsPreview.status === 'ready') return $ttsPreview.fromCache ? 'Cached' : 'Generated';
		return 'Not generated';
	});

	let regenerateOpen = $state(false);

	// The preview owns its own audio graph; never leave it running off-page.
	onDestroy(stopVoicePreview);
</script>

<div class="voice-preview">
	<div class="flex items-baseline justify-between gap-3">
		<p class="text-sm leading-5 font-medium">Preview</p>
		<p class="meta" class:preview-failed={failed}>{previewState}</p>
	</div>

	<!-- Target-language text, set as the attempt card sets it: upright serif, in the text's own direction. -->
	<p class="preview-sample" dir="auto" lang={language?.locale}>{language?.preview}</p>

	<div class="mt-3 flex flex-wrap items-center gap-2">
		<Button
			disabled={loading || !available}
			onclick={() => (playing ? pauseVoicePreview() : void playVoicePreview())}
		>
			{#snippet icon()}
				{#if loading}
					<Loader2 class="size-4 animate-spin" />
				{:else if playing}
					<Pause class="size-4" />
				{:else}
					<Play class="size-4" />
				{/if}
			{/snippet}
			{loading ? 'Generating…' : playing ? 'Pause' : 'Play preview'}
		</Button>
		<ToggleButton bind:pressed={() => $ttsPreview.loop, () => toggleVoicePreviewLoop()}>
			{#snippet icon()}<Repeat class="size-4" />{/snippet}
			Loop
		</ToggleButton>
		<Button
			variant="text"
			class="ml-auto text-muted-foreground"
			aria-label="Regenerate voice preview"
			title="Regenerate preview"
			disabled={loading || !available}
			onclick={() => (regenerateOpen = true)}
		>
			{#snippet icon()}<RotateCcw class="size-4" />{/snippet}
		</Button>
	</div>

	{#if loading}
		<Progress value={$ttsPreview.progress} class="mt-3" aria-label="Voice preview progress" />
		{#if $ttsPreview.statusText}
			<p class="mt-1.5 text-xs text-muted-foreground">{$ttsPreview.statusText}</p>
		{/if}
	{/if}
	{#if $ttsPreview.error}
		<p class="mt-2 flex items-start gap-1.5 text-xs text-[var(--error)]">
			<AlertTriangle class="mt-0.5 size-3.5 shrink-0" />
			<span class="break-words">{$ttsPreview.error}</span>
		</p>
	{/if}
	<p class="mt-2 text-xs leading-4 text-muted-foreground">
		{available ? 'Made once, then cached on this device' : unavailableHint}
	</p>
</div>

<ConfirmDialog
	bind:open={regenerateOpen}
	title="Regenerate preview?"
	description="Replaces the cached preview. Cloud voices make one API request."
	confirmLabel="Regenerate"
	onconfirm={() => {
		regenerateOpen = false;
		void regenerateVoicePreview();
	}}
/>

<style>
	.voice-preview {
		padding: 0.75rem 0;
	}
	.preview-failed {
		color: var(--error);
	}
	.preview-sample {
		margin-top: 0.5rem;
		font-family: var(--font-serif);
		font-size: 0.9375rem;
		line-height: 1.5rem;
	}
</style>
