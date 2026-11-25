<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * The on-device voice library: one language's voices grouped by the model
	 * that speaks them, with each model's download (one for a shared model such
	 * as Supertonic, one per voice for Piper) and a way to try every voice.
	 * Choosing a voice applies it at once; the library stays open to compare.
	 *
	 * The Settings page places it: `beside` the settings when the page is wide
	 * enough, `over` them as a sheet otherwise (phones, narrow windows).
	 */
	import { onDestroy, onMount } from 'svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import { Toggle } from '@ark-ui/svelte/toggle';
	import TextField from '#lib/components/ui/TextField.svelte';
	import Progress from '#lib/components/ui/Progress.svelte';
	import { Check, Download, Loader2, Play, Square, X } from '@lucide/svelte';
	import {
		explanationVoicesFor,
		getInstructionLanguage,
		requireLanguage,
		voicesFor,
		type LanguageVoice
	} from '#lib/languages/index.js';
	import { appSettings, setSetting } from '#lib/stores/settings.js';
	import { languageData } from '#lib/stores/languageData.js';
	import {
		cancelVoiceDownload,
		downloadKeyOf,
		downloadVoice,
		groupVoicesByModel,
		refreshInstalled,
		stopTrial,
		tryVoice,
		voiceLibrary,
		type VoiceGroup,
		type VoiceRole
	} from '#lib/stores/voiceLibrary.js';
	import { closeOnBack } from '#lib/platform/backButton.svelte.js';
	import { formatBytes } from '#lib/utils/bytes.js';
	import { countLabel } from '#lib/utils/plural.js';

	interface Props {
		role: VoiceRole;
		/** `beside`: a column next to the settings; `over`: a sheet over them, when there is no room beside. */
		layout: 'beside' | 'over';
		onclose: () => void;
	}

	let { role, layout, onclose }: Props = $props();

	/** From this many voices the library offers a search field. */
	const SEARCH_FROM_VOICES = 7;

	/** Explanation voices speak at their natural pace; the target voice at the learner's. */
	const NATURAL_PACE = 1;

	const target = $derived(requireLanguage($appSettings.targetLanguage));
	const languageCode = $derived(role === 'target' ? target.id : $appSettings.instructionLanguage);
	const languageName = $derived(role === 'target' ? target.name : getInstructionLanguage(languageCode).name);
	const voices = $derived(role === 'target' ? voicesFor(languageCode) : explanationVoicesFor(languageCode));
	const selectedVoiceId = $derived(role === 'target' ? $appSettings.ttsVoice : $appSettings.explanationVoice);
	const selectedVoice = $derived(voices.find((voice) => voice.id === selectedVoiceId));
	const pace = $derived(role === 'target' ? $appSettings.targetSpeechPace : NATURAL_PACE);

	const title = $derived(role === 'target' ? `${languageName} voices` : `${languageName} voices for explanations`);
	/** What the voice is for and which one is in use, in one line under the title. */
	const subtitle = $derived(
		`${role === 'target' ? 'Read-back' : 'Explanations'} · ${selectedVoice ? `using ${selectedVoice.name}` : 'no voice chosen yet'}`
	);

	let query = $state('');
	const matchingVoices = $derived.by(() => {
		const needle = query.trim().toLowerCase();
		if (!needle) return voices;
		return voices.filter(
			(voice) => voice.name.toLowerCase().includes(needle) || voice.downloadSize.toLowerCase().includes(needle)
		);
	});
	const groups = $derived(groupVoicesByModel(matchingVoices));

	/** Language data is downloading; a second download now would compete with it for the voice worker. */
	const languageDataDownloading = $derived($languageData.status === 'downloading');

	let heading = $state<HTMLElement | null>(null);

	// Which downloads are on this device, whenever the list changes (another language or role).
	$effect(() => {
		void refreshInstalled(voices);
	});

	closeOnBack(() => true, () => onclose());

	onMount(() => heading?.focus({ preventScroll: true }));
	onDestroy(stopTrial);

	function choose(voice: LanguageVoice): void {
		setSetting(role === 'target' ? 'ttsVoice' : 'explanationVoice', voice.id);
	}

	function isInstalled(voice: LanguageVoice): boolean | undefined {
		return $voiceLibrary.installed[downloadKeyOf(voice)];
	}

	function onKeydown(event: KeyboardEvent): void {
		if (event.key !== 'Escape') return;
		event.stopPropagation();
		onclose();
	}

	/** A voice's own figures (size, sample rate); in a shared download they belong to the model above. */
	function voiceFigures(voice: LanguageVoice, group: VoiceGroup): string | null {
		return group.sharedDownload ? null : voice.downloadSize;
	}
</script>

{#snippet downloadControl(voice: LanguageVoice, what: string)}
	{@const key = downloadKeyOf(voice)}
	{@const running = $voiceLibrary.download?.key === key ? $voiceLibrary.download.progress : null}
	{@const installed = isInstalled(voice)}
	{@const failure = $voiceLibrary.errors[key]}
	{#if running}
		<div class="download-progress">
			<Progress value={running.progress} aria-label={`Downloading ${what}`} />
			<div class="download-status">
				<span>{running.status || 'Downloading…'}</span>
				<Button class="small-button" onclick={cancelVoiceDownload}>Cancel</Button>
			</div>
		</div>
	{:else if installed}
		<span class="installed"><Check class="size-3.5" aria-hidden="true" /> On this device</span>
	{:else if installed === false}
		<!-- The download icon and the size say it all, and keep the key on the voice's line on a phone. -->
		<Button
			class="small-button"
			aria-label={`Download ${what}, ${formatBytes(voice.downloadBytes)}`}
			disabled={Boolean($voiceLibrary.download) || languageDataDownloading}
			onclick={() => void downloadVoice(voice)}
		>
			{#snippet icon()}<Download class="size-3.5" />{/snippet}
			{formatBytes(voice.downloadBytes)}
		</Button>
	{/if}
	{#if failure}<p class="library-error" role="alert">{failure}</p>{/if}
{/snippet}

<!-- A play key, icon only, so a voice's keys fit on its name's line; its name says whose voice it plays. -->
{#snippet tryControl(voice: LanguageVoice)}
	{@const trial = $voiceLibrary.trial?.voiceId === voice.id ? $voiceLibrary.trial : null}
	{@const installed = isInstalled(voice) === true}
	{#if trial}
		<Button
			class="small-button"
			aria-label={trial.status === 'loading' ? `${voice.name} is getting ready to speak; stop` : `Stop ${voice.name}`}
			title="Stop"
			onclick={stopTrial}
		>
			{#snippet icon()}
				{#if trial.status === 'loading'}<Loader2 class="size-3.5 animate-spin" />{:else}<Square class="size-3.5" />{/if}
			{/snippet}
		</Button>
	{:else if installed || voice.samplePath}
		<Button
			class="small-button"
			aria-label={installed ? `Try ${voice.name}` : `Play a sample of ${voice.name}`}
			title={installed ? 'Try' : 'Sample'}
			onclick={() => void tryVoice(voice, languageCode, installed, pace)}
		>
			{#snippet icon()}<Play class="size-3.5" />{/snippet}
		</Button>
	{/if}
{/snippet}

{#snippet library()}
	<!-- Escape belongs to the whole library (search field included), not to one control in it. -->
	<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
	<section
		id="voice-library"
		class="voice-library"
		data-layout={layout}
		role={layout === 'over' ? 'dialog' : 'region'}
		aria-modal={layout === 'over' ? 'true' : undefined}
		aria-labelledby="voice-library-title"
		onkeydown={onKeydown}
	>
		<header class="library-header">
			<div class="min-w-0 flex-1">
				<h2 id="voice-library-title" class="library-title" tabindex="-1" bind:this={heading}>{title}</h2>
				<p class="library-subtitle">{subtitle}</p>
			</div>
			<Button variant="text" class="library-close" aria-label="Close the voice library" onclick={onclose}>
				{#snippet icon()}<X class="size-4" aria-hidden="true" />{/snippet}
			</Button>
		</header>

		{#if voices.length >= SEARCH_FROM_VOICES}
			<div class="library-search">
				<TextField
					id="voice-library-search"
					placeholder="Search by name"
					aria-label="Search voices"
					bind:value={query}
				/>
			</div>
		{/if}

		<div class="library-scroll">
			{#each groups as group (group.engine)}
				{@const groupInstalled = group.sharedDownload ? isInstalled(group.voices[0]) : undefined}
				<section class="model-group" aria-labelledby={`voice-model-${group.engine}`}>
					<header class="model-header">
						<h3 id={`voice-model-${group.engine}`} class="model-name">
							{group.model.name}
							<span class="meta">{countLabel(group.voices.length, 'voice')}</span>
						</h3>
						<p class="model-summary">{group.model.summary}</p>
						<p class="model-details">{group.model.details}</p>
						{#if group.sharedDownload}
							<div class="model-download">{@render downloadControl(group.voices[0], group.model.name)}</div>
							{#if groupInstalled === false && !$voiceLibrary.download}
								<p class="model-hint">Download once to try and use any of these voices.</p>
							{/if}
						{/if}
					</header>

					<!-- The chosen row's mark is its accent rule and check (settings.css), not the app's accent border. -->
					<ul class="choice-list custom-selection">
						{#each group.voices as voice (voice.id)}
							{@const selected = voice.id === selectedVoiceId}
							{@const installed = isInstalled(voice)}
							{@const figures = voiceFigures(voice, group)}
							<li class="voice-row choice-row" data-selected={selected}>
								<!-- Pressing the chosen voice again keeps it: one voice is always chosen. -->
								<Toggle.Root class="voice-choice" bind:pressed={() => selected, () => choose(voice)}>
									<span class="choice-name">
										{voice.name}
										{#if selected}<Check class="size-4" aria-hidden="true" />{/if}
									</span>
									<span class="voice-facts">
										{#if figures}<span class="meta">{figures}</span>{/if}
										<span>{voice.approval.status === 'approved' ? 'Listening-tested' : 'Not reviewed yet'}</span>
										{#if !group.sharedDownload && installed}
											<span class="installed">On this device</span>
										{/if}
									</span>
								</Toggle.Root>
								<div class="voice-actions">
									{@render tryControl(voice)}
									{#if !group.sharedDownload && installed !== true}
										{@render downloadControl(voice, voice.name)}
									{/if}
								</div>
								{#if $voiceLibrary.errors[voice.id]}
									<p class="library-error" role="alert">{$voiceLibrary.errors[voice.id]}</p>
								{/if}
							</li>
						{/each}
					</ul>
				</section>
			{:else}
				<p class="library-empty">
					{voices.length === 0
						? `There is no on-device ${languageName} voice yet; Cloud text-to-speech speaks it.`
						: `No voice matches “${query.trim()}”.`}
				</p>
			{/each}
		</div>

		<footer class="library-footer">
			<p class="library-note">Voices download to this device and then work offline</p>
			<Button variant="primary" onclick={onclose}>Done</Button>
		</footer>
	</section>
{/snippet}

{#if layout === 'over'}
	<div class="library-overlay">
		<button type="button" class="library-scrim" tabindex="-1" aria-label="Close the voice library" onclick={onclose}></button>
		{@render library()}
	</div>
{:else}
	{@render library()}
{/if}

<style>
	.voice-library {
		display: flex;
		flex-direction: column;
		height: 100%;
		min-height: 0;
		border: 1px solid var(--sheet-line);
		border-radius: var(--radius-dialog);
		background: var(--card);
		box-shadow: var(--sheet-highlight), var(--shadow-sheet);
		overflow: hidden;
	}

	/* Over the settings: a sheet from the right edge; on a phone, the whole screen. */
	.library-overlay {
		position: fixed;
		inset: 0;
		z-index: 110;
		display: flex;
		justify-content: flex-end;
	}
	.library-scrim {
		position: absolute;
		inset: 0;
		border: 0;
		background: var(--dialog-backdrop);
		cursor: default;
	}
	.voice-library[data-layout='over'] {
		position: relative;
		width: min(30rem, var(--ui-vw));
		height: var(--ui-vh);
		border-radius: var(--radius-dialog) 0 0 var(--radius-dialog);
		padding-bottom: env(safe-area-inset-bottom);
		animation: library-in 160ms var(--motion-ease-out);
	}
	@media (max-width: 520px) {
		.voice-library[data-layout='over'] {
			border-radius: 0;
			border-width: 0;
		}
	}
	.voice-library[data-layout='beside'] {
		animation: library-in 160ms var(--motion-ease-out);
	}
	@keyframes library-in {
		from {
			opacity: 0;
			transform: translateX(12px);
		}
	}
	@media (prefers-reduced-motion: reduce) {
		.voice-library {
			animation: none !important;
		}
	}

	.library-header {
		display: flex;
		align-items: flex-start;
		gap: 0.75rem;
		padding: 1rem 1rem 0.75rem 1.25rem;
	}
	.library-title {
		margin: 0;
		font-size: 1rem;
		font-weight: 500;
		line-height: 1.5rem;
	}
	.library-title:focus {
		outline: none;
	}
	.library-subtitle {
		font-size: 0.75rem;
		line-height: 1rem;
		color: var(--muted-foreground);
	}
	.library-header :global(.ui-button.library-close) {
		flex-shrink: 0;
		width: 36px;
		height: 36px;
		padding: 0;
		color: var(--muted-foreground);
	}

	.library-search {
		padding: 0 1.25rem 0.75rem;
	}

	.library-scroll {
		display: flex;
		flex: 1 1 auto;
		flex-direction: column;
		gap: 1.5rem;
		min-height: 0;
		overflow-y: auto;
		overscroll-behavior: contain;
		padding: 0.25rem 1.25rem 1rem;
	}

	.model-header {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		padding-bottom: 0.5rem;
		border-bottom: 1px solid var(--border);
	}
	.model-name {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		gap: 0.5rem;
		margin: 0;
		font-size: 0.875rem;
		font-weight: 500;
		line-height: 1.25rem;
	}
	.model-summary {
		font-size: 0.8125rem;
		line-height: 1.25rem;
	}
	.model-details,
	.model-hint {
		font-size: 0.75rem;
		line-height: 1rem;
		color: var(--muted-foreground);
	}
	.model-download {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.5rem;
		margin-top: 0.25rem;
	}

	/* A voice: its name and facts on the left (the choice), its keys on the right of the same line. */
	.voice-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.25rem 0.75rem;
		padding: 0.25rem 0;
	}
	/* Each voice is an Ark toggle (its own component), so the row is styled through the row. */
	.voice-row :global(.voice-choice) {
		display: flex;
		flex: 1 1 10rem;
		flex-direction: column;
		align-items: flex-start;
		gap: 0.125rem;
		min-width: 0;
		min-height: 36px;
		padding: 0.375rem 0.75rem;
		border: 0;
		border-radius: var(--radius-control);
		background: none;
		color: inherit;
		cursor: pointer;
		text-align: left;
	}
	.voice-row :global(.voice-choice:hover) {
		background: color-mix(in srgb, var(--surface-2) 60%, transparent);
	}
	/* Figures on one line, the review state on the next: a narrow row never breaks between them. */
	.voice-facts {
		display: flex;
		flex-direction: column;
		font-size: 0.75rem;
		line-height: 1rem;
		color: var(--muted-foreground);
	}
	.installed {
		display: inline-flex;
		align-items: center;
		gap: 0.25rem;
		font-size: 0.75rem;
		line-height: 1rem;
		color: var(--good);
	}
	.voice-actions {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: flex-end;
		gap: 0.375rem;
		margin-left: auto;
	}
	/* The project's touch floor, for every button in the library. */
	.voice-library :global(.ui-button) {
		min-height: 36px;
	}

	.download-progress {
		display: flex;
		flex: 1 1 14rem;
		flex-direction: column;
		gap: 0.375rem;
		min-width: 12rem;
	}
	.download-status {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.5rem;
		font-size: 0.75rem;
		color: var(--muted-foreground);
	}
	.library-error {
		flex-basis: 100%;
		padding-left: 0.75rem;
		font-size: 0.75rem;
		line-height: 1rem;
		color: var(--error);
	}
	.library-empty {
		padding: 1.5rem 0.25rem;
		font-size: 0.8125rem;
		line-height: 1.25rem;
		color: var(--muted-foreground);
	}

	.library-footer {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
		padding: 0.75rem 1.25rem 1rem;
		border-top: 1px solid var(--border);
	}
	.library-note {
		flex: 1 1 12rem;
		font-size: 0.75rem;
		line-height: 1rem;
		color: var(--muted-foreground);
	}
</style>
