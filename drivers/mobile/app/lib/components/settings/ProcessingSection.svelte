<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	import { tick } from 'svelte';
	import { appSettings, setSetting } from '#lib/stores/settings.js';
	import {
		cancelLanguageDownload,
		downloadLanguageData,
		languageData
	} from '#lib/stores/languageData.js';
	import { processingRequirements, type ProcessingTarget } from '#lib/stores/processing.js';
	import { defaultVoiceOf, getInstructionLanguage, getLanguage, getVoice } from '#lib/languages/index.js';
	import { languageReadinessCore } from '#lib/core-client/language.js';
	import { getProvider } from '#lib/adapters/llm/index.js';
	import SettingsSection from '#lib/components/settings/SettingsSection.svelte';
	import CapabilityRow from '#lib/components/settings/CapabilityRow.svelte';
	import TranscriptionSettings from '#lib/components/settings/TranscriptionSettings.svelte';
	import CorrectionSettings from '#lib/components/settings/CorrectionSettings.svelte';
	import ReadbackSettings from '#lib/components/settings/ReadbackSettings.svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import { formatBytes } from '#lib/utils/bytes.js';
	import { countLabel } from '#lib/utils/plural.js';
	import Progress from '#lib/components/ui/Progress.svelte';
	import { AlertTriangle, Check, Download } from '@lucide/svelte';

	interface Props {
		focus?: ProcessingTarget | null;
		/** Bumped by the Settings page so the same anchor can reopen a row. */
		focusNonce?: number;
	}

	let { focus = null, focusNonce = 0 }: Props = $props();

	const language = $derived(getLanguage($appSettings.targetLanguage));
	const voice = $derived(
		language
			? (getVoice(language.id, $appSettings.ttsVoice) ?? defaultVoiceOf(language))
			: undefined
	);
	const requirements = $derived($processingRequirements);
	const checking = $derived($languageData.status === 'checking');
	const downloading = $derived($languageData.status === 'downloading');
	const dataError = $derived($languageData.status === 'error' ? $languageData.error : null);
	const missing = $derived(requirements.filter((requirement) => !requirement.met));
	const ready = $derived(missing.length === 0 && !checking);
	const downloadBytes = $derived($languageData.pending?.storage ?? 0);
	const localMissing = $derived(
		($appSettings.sttMode === 'local' && language?.local.stt !== false && !$languageData.installed.stt) ||
			($appSettings.ttsMode === 'local' && language?.local.tts !== false && !$languageData.installed.voice) ||
			($appSettings.ttsMode === 'local' && language?.local.tts !== false && !$languageData.installed.explanationVoice)
	);
	/** The language explanations are in; its voice is the one optional download once practice is ready. */
	const instructionName = $derived(getInstructionLanguage($appSettings.instructionLanguage).name);
	const firstSetup = $derived(
		missing.find((requirement) => !requirement.id.endsWith('-download')) ?? null
	);

	/** The Rust core's offline verdict for the study language (STT/read-back/LLM). */
	let readiness = $state<import('../../../lib/core-client/bindings/OfflineReadiness.js').OfflineReadiness | null>(null);
	/** What the badge says: complete, missing STT, or still loading. */
	const readinessLabel = $derived(
		readiness === null
			? null
			: readiness.stt.status === 'ready' && readiness.tts.status === 'ready'
				? 'Offline complete'
				: readiness.stt.status === 'blocked'
					? 'Missing: local STT model'
					: 'Missing: local read-back'
	);
	$effect(() => {
		if (language) {
			readiness = null;
			void languageReadinessCore(language.id).then((result) => {
				readiness = result;
			});
		}
	});

	const correctionName = $derived(
		$appSettings.correctionMode === 'local'
			? hostOf($appSettings.localLlmUrl)
			: getProvider($appSettings.llmProvider).name
	);
	const readbackName = $derived(
		$appSettings.ttsCloudProvider === 'elevenlabs'
			? 'ElevenLabs'
			: hostOf($appSettings.ttsApiBaseUrl)
	);
	const cloudFlow = $derived(
		[
			$appSettings.sttMode === 'cloud' ? 'recordings → Groq' : null,
			$appSettings.correctionMode === 'cloud' ? `transcripts → ${correctionName}` : null,
			$appSettings.ttsMode === 'cloud' ? `corrected text → ${readbackName}` : null
		].filter((line): line is string => Boolean(line))
	);

	let open = $state<ProcessingTarget | null>(null);

	$effect(() => {
		focusNonce;
		if (focus) open = focus;
	});

	function hostOf(url: string): string {
		try {
			return new URL(url).host;
		} catch {
			return url || 'your server';
		}
	}

	function toggle(target: ProcessingTarget): void {
		open = open === target ? null : target;
	}

	async function focusRow(target: ProcessingTarget): Promise<void> {
		open = target;
		await tick();
		document.getElementById(target)?.scrollIntoView({ block: 'start', behavior: 'smooth' });
	}

	function changeMode(target: ProcessingTarget, value: string): void {
		if (value === 'local') {
			if (target === 'speech-to-text' && language?.local.stt === false) return;
			if (target === 'llm' && language?.local.correction === false) return;
			if (target === 'text-to-speech' && language?.local.tts === false) return;
		}

		if (target === 'speech-to-text') setSetting('sttMode', value as 'local' | 'cloud');
		else if (target === 'llm') setSetting('correctionMode', value as 'cloud' | 'local');
		else setSetting('ttsMode', value as 'local' | 'cloud');

		open = target;
	}

	function requirementFor(target: ProcessingTarget) {
		return requirements.find((requirement) => requirement.target === target);
	}

	/** A step's state in a word or two. It names a state, never an action (the row is not a button for it). */
	function statusFor(target: ProcessingTarget): string {
		if (checking) return 'Checking…';
		const requirement = requirementFor(target);
		if (requirement?.met) return 'Ready';
		return requirement?.id.endsWith('-download') ? 'Not installed' : 'Not set up';
	}

	/** What a step does, then what does it with the current choice. */
	function hintFor(target: ProcessingTarget): string {
		if (target === 'speech-to-text') {
			const engine =
				language?.local.stt === false
					? 'cloud only for this language: Groq Whisper'
					: $appSettings.sttMode === 'local'
						? 'Whisper small on this device'
						: 'Groq Whisper in the cloud';
			return `Turns your recording into text · ${engine}`;
		}

		if (target === 'llm') {
			const engine =
				language?.local.correction === false
					? 'cloud only for this language'
					: $appSettings.correctionMode === 'local'
						? 'your own OpenAI-compatible server'
						: `${getProvider($appSettings.llmProvider).name} in the cloud`;
			return `Corrects and explains what you said · ${engine}`;
		}

		const voiceEngine =
			language?.local.tts === false
				? 'cloud only for this language'
				: $appSettings.ttsMode === 'local'
					? `${voice?.name ?? 'Piper'} on this device`
					: $appSettings.ttsCloudProvider === 'elevenlabs'
						? 'ElevenLabs in the cloud'
						: 'an OpenAI-compatible speech API';
		return `Reads the corrected sentence back to you · ${voiceEngine}`;
	}

</script>

<!-- The card's one filled action while practice still needs the download; an optional extra once it does not. -->
{#snippet installButton(what: string, primary: boolean)}
	<Button
		variant={primary ? 'primary' : 'key'}
		disabled={downloading || checking || downloadBytes === 0}
		onclick={() => void downloadLanguageData(language?.id)}
	>
		{#snippet icon()}<Download class="size-4" />{/snippet}
		Install {what}{downloadBytes > 0 ? ` · ${formatBytes(downloadBytes)}` : ''}
	</Button>
{/snippet}

<SettingsSection id="processing" title="Processing">
	<p class="processing-intro text-xs leading-4 text-muted-foreground">
		Each step runs on this device or in the cloud, on its own. Keys stay on this device and never sync.
	</p>

	{#if readinessLabel}
		<p
			class="offline-badge"
			class:complete={readinessLabel === 'Offline complete'}
			class:blocked={readinessLabel !== 'Offline complete'}
			role="status"
		>
			{#if readinessLabel === 'Offline complete'}
				<Check class="size-3.5" aria-hidden="true" />
			{:else}
				<AlertTriangle class="size-3.5" aria-hidden="true" />
			{/if}
			<span>{readinessLabel}</span>
		</p>
	{/if}

	<div class="capabilities">
		<CapabilityRow
			id="speech-to-text"
			title="Speech-to-text"
			hint={hintFor('speech-to-text')}
			mode={$appSettings.sttMode}
			status={statusFor('speech-to-text')}
			ready={Boolean(requirementFor('speech-to-text')?.met)}
			open={open === 'speech-to-text'}
			localAllowed={language?.local.stt !== false}
			onToggle={() => toggle('speech-to-text')}
			onModeChange={(value) => changeMode('speech-to-text', value)}
		>
			<TranscriptionSettings />
		</CapabilityRow>

		<CapabilityRow
			id="llm"
			title="LLM"
			hint={hintFor('llm')}
			mode={$appSettings.correctionMode}
			status={statusFor('llm')}
			ready={Boolean(requirementFor('llm')?.met)}
			open={open === 'llm'}
			localAllowed={language?.local.correction !== false}
			onToggle={() => toggle('llm')}
			onModeChange={(value) => changeMode('llm', value)}
		>
			<CorrectionSettings />
		</CapabilityRow>

		<CapabilityRow
			id="text-to-speech"
			title="Text-to-speech"
			hint={hintFor('text-to-speech')}
			mode={$appSettings.ttsMode}
			status={statusFor('text-to-speech')}
			ready={Boolean(requirementFor('text-to-speech')?.met)}
			open={open === 'text-to-speech'}
			localAllowed={language?.local.tts !== false}
			onToggle={() => toggle('text-to-speech')}
			onModeChange={(value) => changeMode('text-to-speech', value)}
		>
			<ReadbackSettings />
		</CapabilityRow>
	</div>

	<div class="processing-footer">
		{#if checking}
			<p class="text-xs text-muted-foreground">Checking installed data…</p>
		{:else if ready}
			<div class="flex flex-wrap items-center justify-between gap-3">
				<p class="flex items-center gap-1.5 text-sm font-medium text-[var(--good)]">
					<Check class="size-4" />
					Ready to practise
				</p>
				<!-- Practice does not wait for the explanation voice; installing it is still offered. -->
				{#if localMissing}{@render installButton(`${instructionName} voice`, false)}{/if}
			</div>
			{#if localMissing}
				<p class="mt-1 text-xs leading-4 text-muted-foreground">
					Optional: the {instructionName} voice reads explanations aloud on this device
				</p>
			{/if}
		{:else}
			<div class="flex flex-wrap items-center justify-between gap-3">
				<div class="min-w-0">
					<p class="text-sm leading-5 font-medium">{countLabel(missing.length, 'step')} left</p>
					<p class="max-w-md text-xs leading-4 text-muted-foreground">
						{missing.map((requirement) => requirement.title).join(' · ')}
					</p>
				</div>
				<div class="flex flex-wrap gap-2">
					{#if firstSetup}
						<Button onclick={() => void focusRow(firstSetup.target)}>
							Set up {firstSetup.title}
						</Button>
					{/if}
					{#if localMissing}{@render installButton('voices and models', true)}{/if}
				</div>
			</div>
		{/if}

		<!-- Where the learner's words go, endpoint by endpoint: a plain record, in the meta face. -->
		{#if cloudFlow.length > 0}
			<p class="meta mt-3">Leaves this device: {cloudFlow.join(' · ')}</p>
		{:else if ready}
			<p class="meta mt-3">No cloud API calls</p>
		{/if}

		{#if downloading}
			<div class="mt-3 flex flex-col gap-2">
				<Progress value={$languageData.progress} aria-label="Language data download progress" />
				<div class="flex items-center justify-between gap-3">
					<p class="min-w-0 truncate text-xs text-muted-foreground">
						{$languageData.statusText || 'Fetching model files…'}
					</p>
					<Button class="small-button" onclick={cancelLanguageDownload}>Cancel</Button>
				</div>
			</div>
		{/if}

		{#if dataError}
			<p class="mt-3 flex items-start gap-1.5 text-xs text-[var(--error)]">
				<AlertTriangle class="mt-0.5 size-3.5 shrink-0" />
				<span class="break-words">{dataError}</span>
			</p>
		{/if}
	</div>
</SettingsSection>

<style>
	/* The intro and the steps are rows of the sheet, on the same hairlines and rhythm as every other row. */
	.processing-intro {
		padding: 0.75rem 0;
		border-bottom: 1px solid var(--border);
	}
	.offline-badge {
		display: inline-flex;
		align-items: center;
		gap: 0.375rem;
		margin: 0.75rem 0 0;
		padding: 0.25rem 0.5rem;
		border-radius: 9999px;
		font-size: 0.75rem;
		line-height: 1rem;
		font-weight: 600;
	}
	.offline-badge.complete {
		color: var(--success-foreground);
		background-color: var(--success);
	}
	.offline-badge.blocked {
		color: var(--warning-foreground);
		background-color: var(--warning);
	}
	.capabilities {
		display: flex;
		flex-direction: column;
	}
	.capabilities > :global(.capability) + :global(.capability) {
		border-top: 1px solid var(--border);
	}
	.processing-footer {
		padding: 0.75rem 0;
		border-top: 1px solid var(--border);
	}
</style>
