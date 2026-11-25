<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * The practice screen: the bar with the prompt and its controls, the stack
	 * of takes, and the Feedback panel (a sidebar on desktop, a sheet on
	 * phones). The Practice page shows the learner's own session on it;
	 * Settings → Text size's live preview shows a sample session on the very
	 * same screen, so what the learner sizes there is what a session looks
	 * like. A sample session is not live (see `stores/practiceSession.ts`):
	 * the bar's real work (recording, a new prompt, renaming or deleting the
	 * session, the mode) does nothing and those keys are inert, the setup and
	 * usage notices are left out, and the navigation cannot leave the preview;
	 * scrolling the takes, folding their parts and Feedback work as usual.
	 */
	import { pageHref } from '#lib/pages.js';
	import { formatClock } from '#lib/utils/clock.js';
	import { OPEN_SIDEBAR_BY_DEFAULT_QUERY, SIDEBAR_LAYOUT_QUERY } from '#lib/practice/layout.js';

	import { flushSync, onMount, untrack } from 'svelte';
	import { fade, fly } from 'svelte/transition';
	import { goto } from '$app/navigation';
	import * as learnerSession from '#lib/stores/practice.js';
	import { LEARNER_SESSION, providePracticeSession, type PracticeSession } from '#lib/stores/practiceSession.js';
	import { appSettings } from '#lib/stores/settings.js';
	import { languageData } from '#lib/stores/languageData.js';
	import { reminders, snoozeReminders } from '#lib/stores/reminders.js';
	import {
		firstMissingRequirement,
		processingReady,
		processingRequirements
	} from '#lib/stores/processing.js';
	import { getInstructionLanguage, getLanguage } from '#lib/languages/index.js';
	import { exportSessionTranscript } from '#lib/utils/sessionTranscript.js';
	import { usageWarningsStore as usageWarnings } from '#lib/usage/view.js';
	import { pacingWait } from '#lib/core-client/llm.js';
	import { toast } from '#lib/stores/toast.js';
	import { MAX_RECORDING_SEC } from '#lib/config.js';
	import { asPracticeMode, PRACTICE_MODE_LABEL, PRACTICE_MODE_ORDER } from '#lib/practice/modes.js';
	import { countLabel } from '#lib/utils/plural.js';
	import AppHeader from '#lib/components/AppHeader.svelte';
	import AttemptStream from '#lib/components/AttemptStream.svelte';
	import { slowDrift } from '#lib/components/slowDrift.js';
	import { glideOnShift } from '#lib/components/glideOnShift.js';
	import FeedbackPanel from '#lib/components/FeedbackPanel.svelte';
	import ConfirmDialog from '#lib/components/ConfirmDialog.svelte';
	import { closeOnBack } from '#lib/platform/backButton.svelte.js';
	import { SwipeToOpen } from '#lib/gestures/swipeToOpen.js';
	import SegmentedControl from '#lib/components/ui/SegmentedControl.svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import Menu, { type MenuItem } from '#lib/components/ui/Menu.svelte';
	import TextField from '#lib/components/ui/TextField.svelte';
	import Progress from '#lib/components/ui/Progress.svelte';
	import {
		AlertTriangle,
		Bell,
		Check,
		Download,
		Layers,
		Loader2,
		MessageSquareText,
		Mic,
		MoreHorizontal,
		Pencil,
		SkipForward,
		Square,
		Trash2,
		X
	} from '@lucide/svelte';

	interface Props {
		/** The session shown: the learner's own unless given (the text-size preview's sample). */
		session?: PracticeSession;
	}

	let { session = LEARNER_SESSION }: Props = $props();
	// A screen shows one session for its whole life.
	const { state: practice, micLevel, live } = untrack(() => session);
	providePracticeSession(untrack(() => session));

	/** The bar's real work, done only in a live session; a sample session's keys look the same and do nothing. */
	function whenLive<Args extends unknown[]>(action: (...args: Args) => unknown): (...args: Args) => void {
		return (...args) => {
			if (live) void action(...args);
		};
	}
	const cancelRecording = whenLive(learnerSession.cancelRecording);

	/**
	 * A take shorter than this is thrown away at once: nothing worth keeping was
	 * said yet. A longer one asks first, since the × sits next to the timer and
	 * one stray tap lost up to a minute of speech with no way back.
	 */
	const DISCARD_WITHOUT_ASKING_SEC = 3;

	/** Discard's ×: at once for a take just started, otherwise after asking. */
	function askToDiscard(): void {
		if ($practice.elapsed < DISCARD_WITHOUT_ASKING_SEC) {
			void cancelRecording();
			return;
		}
		discardOpen = true;
	}

	// A take that reaches its time limit while the question is open goes on to be analysed.
	$effect(() => {
		if ($practice.phase !== 'recording') discardOpen = false;
	});

	/** The take was still recording while the question was open; it goes now. */
	function confirmDiscard(): void {
		discardOpen = false;
		void cancelRecording();
	}
	const clearError = whenLive(learnerSession.clearError);
	const newSession = whenLive(learnerSession.newSession);
	const nextPrompt = whenLive(learnerSession.nextPrompt);
	const setSessionMode = whenLive(learnerSession.setSessionMode);
	const startRecording = whenLive(learnerSession.startRecording);
	const stopAndAnalyze = whenLive(learnerSession.stopAndAnalyze);

	const BAR_COUNT = 36;
	/** The mode switch's options: one name per mode (see `practice/modes.ts`); Exam's selected key is red. */
	const MODE_OPTIONS = PRACTICE_MODE_ORDER.map((mode) => ({
		value: mode,
		label: PRACTICE_MODE_LABEL[mode],
		tone: mode === 'exam' ? ('error' as const) : ('brand' as const)
	}));
	/** Why a session with takes shows its mode but offers no switch. */
	const MODE_LOCKED_HINT = 'The mode is fixed once a session has takes. Start a new session to switch.';

	/** Switches a new session's mode from the switch or the phone's menu. */
	function chooseMode(value: string): void {
		const mode = asPracticeMode(value);
		if (mode) setSessionMode(mode);
	}

	/** Joins what is left to set up as a sentence does: "A, B and C". */
	const SPOKEN_LIST = new Intl.ListFormat('en-GB', { type: 'conjunction' });

	const language = $derived(getLanguage($appSettings.targetLanguage));
	const instructionLanguage = $derived(getInstructionLanguage($appSettings.instructionLanguage));
	const checkingData = $derived($languageData.status === 'checking');
	/* A sample session is ready by definition: its bar shows the key a ready session has. */
	const sessionReady = $derived(!live || $processingReady);
	const firstMissing = $derived($firstMissingRequirement);
	const missingRequirements = $derived(
		$processingRequirements.filter((requirement) => !requirement.met)
	);
	/*
	 * Until setup is done, the bar's main action is the one way to it, and it
	 * names where it goes: the LLM is set up on the guided Welcome page ("Set
	 * up onspot"), speech-to-text and read-aloud in their Settings sections.
	 */
	const setupDestination = $derived(
		firstMissing?.target === 'llm'
			? { href: pageHref('/welcome'), label: 'Set up onspot' }
			: { href: `${pageHref('/settings')}#${firstMissing?.target ?? 'text-to-speech'}`, label: 'Open Settings' }
	);
	/** "Speech-to-text, LLM and Text-to-speech": what is left to set up, in pipeline order. */
	const missingList = $derived(SPOKEN_LIST.format(missingRequirements.map((requirement) => requirement.title)));
	const active = $derived(
		$practice.attempts.find((attempt) => attempt.id === $practice.activeAttemptId) ?? null
	);
	const busy = $derived($practice.phase === 'transcribing' || $practice.phase === 'evaluating');

	/** A feedback request waiting for room under the provider's per-minute limit says so, instead of looking stuck. */
	const waitingText = $derived.by(() => {
		if ($practice.phase !== 'evaluating' || !$pacingWait) return null;
		const seconds = Math.max(1, Math.ceil(($pacingWait.until - Date.now()) / 1000));
		return `${$pacingWait.provider}'s per-minute limit: continuing in ${seconds} s…`;
	});

	const recording = $derived($practice.phase === 'recording');
	const locked = $derived($practice.sessionId !== null);
	/*
	 * The ambience follows the live practice mode. The mode can only be
	 * switched in a draft, so the glare has to react there; once a session has
	 * takes the mode is locked and the glare simply stays with it.
	 */
	const glareTone = $derived($practice.mode === 'exam' ? 'exam' : 'casual');

	let activeCorrectionId = $state<string | null>(null);
	let lastAttemptId: string | null = null;
	let deleteOpen = $state(false);
	/** Asking whether to throw away a take that is still recording. */
	let discardOpen = $state(false);
	let coachOpen = $state(true);
	/** Sidebar layout (wide screens, and phones on their side): Feedback is a column that slides. */
	let desktopLayout = $state(false);
	/*
	 * Desktop: the Feedback column and the panel's slide follow `coachOpen` one
	 * after the other. Giving the column to the takes, or taking it back,
	 * reflows every card (a few hundred ms on long takes in WebKitGTK); done in
	 * the frame the slide started, it swallowed the 180 ms slide and the panel
	 * seemed to vanish. Closing slides the panel out, then gives its column to
	 * the takes; opening takes the column back, then slides the panel in once
	 * the takes have reflowed. Elsewhere both follow `coachOpen` at once.
	 */
	/** The panel is slid in (and the bookmark tucked under it). */
	let coachShown = $state(true);
	/** The grid keeps the Feedback column's room. */
	let coachColumnOpen = $state(true);
	/** `--feedback-slide-duration` below. */
	const FEEDBACK_SLIDE_MS = 180;
	/** How narrow the Feedback sidebar can be without its toolbar or cards laying out differently (desktop only). */
	let feedbackContentWidth = $state<number | null>(null);
	/** That width as the `--feedback-content-width` the grid and the bookmark are sized by (none: the maximum). */
	const feedbackContentWidthStyle = $derived(feedbackContentWidth === null ? undefined : `${feedbackContentWidth}px`);
	/** How far a swipe has taken the Feedback sheet towards closing (0 to 1); the shade behind it fades with it. */
	let feedbackSwipeProgress = $state(0);
	/** The session's paper timeline; on phones it opens from a button in the top bar. */
	let timelineOpen = $state(false);
	/** Phone layout: Feedback and the timeline open from the top bar, and the mode moves into the session menu. */
	let phone = $state(false);
	// Android Back: close the timeline, or the Feedback sheet on phones (where it covers the page). The dialogs close themselves.
	closeOnBack(() => timelineOpen, () => (timelineOpen = false));
	closeOnBack(
		() => coachOpen && phone,
		() => (coachOpen = false)
	);
	let renaming = $state(false);
	let renameValue = $state('');

	/*
	 * Phones: swiping up on the bar pulls the Feedback sheet up with the finger
	 * (the bar's Feedback button still opens it with a tap). Its shade came in
	 * with the finger too, so it must not fade in again once the sheet is open.
	 */
	let bar = $state<HTMLElement>();
	let feedbackSheet = $state<HTMLElement>();
	let pulledOpen = $state(false);

	$effect(() => {
		if (!bar) return;
		const pullUp = new SwipeToOpen({
			surface: () => feedbackSheet,
			enabled: () => phone && !coachOpen,
			onPullStart: () => {
				pulledOpen = true;
				feedbackSwipeProgress = 1;
				coachOpen = true;
				flushSync();
			},
			onPullCancel: () => (coachOpen = false),
			onProgress: (openness) => (feedbackSwipeProgress = 1 - openness)
		});
		return pullUp.listen(bar);
	});

	// However it closes, it opens with its rise the next time unless pulled again.
	$effect(() => {
		if (!coachOpen) pulledOpen = false;
	});

	$effect(() => {
		const open = coachOpen;
		if (!desktopLayout) {
			coachShown = open;
			coachColumnOpen = open;
			return;
		}

		let cancelled = false;
		if (open) {
			coachColumnOpen = true;
			// Two frames: the first lays the takes out in the narrower stage, the second starts the slide.
			requestAnimationFrame(() => requestAnimationFrame(() => {
				if (!cancelled) coachShown = true;
			}));
			return () => (cancelled = true);
		}

		coachShown = false;
		const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)').matches;
		const timer = setTimeout(() => (coachColumnOpen = false), reducedMotion ? 0 : FEEDBACK_SLIDE_MS);
		return () => clearTimeout(timer);
	});

	$effect(() => {
		if ($practice.activeAttemptId !== lastAttemptId) {
			lastAttemptId = $practice.activeAttemptId;
			activeCorrectionId = null;
		}
	});

	/** The most serious usage problem, shown under the prompt so a take does not fail on a spent limit. */
	const usageWarning = $derived($usageWarnings[0] ?? null);
	const otherUsageWarnings = $derived(Math.max(0, $usageWarnings.length - 1));

	onMount(() => {
		// The transcript and recording controls deserve the first screenful on a
		// phone. Desktop keeps its review pane open until the user closes it.
		const desktop = matchMedia(SIDEBAR_LAYOUT_QUERY);
		const opensByDefault = () => matchMedia(OPEN_SIDEBAR_BY_DEFAULT_QUERY).matches;
		desktopLayout = desktop.matches;
		coachOpen = desktop.matches && opensByDefault();
		// Crossing the breakpoint resets the pane, or a desktop-open review pane
		// would arrive on a phone as a sheet covering the recording controls.
		const sync = (event: MediaQueryListEvent) => {
			desktopLayout = event.matches;
			coachOpen = event.matches && opensByDefault();
		};
		desktop.addEventListener('change', sync);

		const phoneQuery = matchMedia('(max-width: 640px)');
		phone = phoneQuery.matches;
		const syncPhone = (event: MediaQueryListEvent) => (phone = event.matches);
		phoneQuery.addEventListener('change', syncPhone);

		return () => {
			desktop.removeEventListener('change', sync);
			phoneQuery.removeEventListener('change', syncPhone);
		};
	});

	/*
	 * The take on top's errors (not its warnings or suggestions): the count on
	 * the desktop bookmark that reopens Feedback, and beside the phone's
	 * Feedback key. One number with one meaning on both.
	 */
	const errorCount = $derived(active?.corrections.filter((correction) => correction.severity === 'error').length ?? 0);

	function selectCorrection(attemptId: string, correctionId: string): void {
		// A correction in another take selects that take too, or Feedback would
		// keep showing the previous take's list. Recording the id first stops the
		// effect above from clearing the correction it is about to show.
		if (attemptId !== $practice.activeAttemptId) {
			lastAttemptId = attemptId;
			session.setActiveAttempt(attemptId);
		}
		activeCorrectionId = correctionId;
		coachOpen = true;
	}

	function beginRename(): void {
		renameValue = $practice.prompt.title;
		renaming = true;
	}

	async function commitRename(): Promise<void> {
		const sessionId = $practice.sessionId;
		const title = renameValue.trim();
		if (!live || !sessionId || !title || title === $practice.prompt.title) {
			renaming = false;
			return;
		}
		try {
			await learnerSession.renameSession(sessionId, title);
			renaming = false;
			toast('Session renamed');
		} catch (error) {
			toast(error instanceof Error ? `Could not rename: ${error.message}` : 'Could not rename the session.');
		}
	}

	async function deleteCurrent(): Promise<void> {
		const sessionId = $practice.sessionId;
		if (!live || !sessionId) return;
		try {
			await learnerSession.deleteSession(sessionId);
		} catch (error) {
			toast(error instanceof Error ? `Could not delete: ${error.message}` : 'Could not delete the session.');
			return;
		}
		newSession();
		activeCorrectionId = null;
		toast('Session deleted');
	}


	/**
	 * The waveform's fixed shape: tallest in the middle, with a deterministic
	 * texture, so the bars never change on their own.
	 */
	const WAVE_PROFILE = Array.from({ length: BAR_COUNT }, (_, index) => {
		const middle = (BAR_COUNT - 1) / 2;
		const envelope = 1 - Math.abs(index - middle) / middle;
		const texture = 0.58 + Math.abs(Math.sin(index * 1.73)) * 0.42;
		return 0.2 + envelope * texture;
	});

	/** How tall the whole waveform stands for the microphone's level (quiet still shows a shape). */
	const QUIET_WAVE_SCALE = 0.35;
	const LEVEL_WAVE_GAIN = 1.8;
	const waveScale = $derived(QUIET_WAVE_SCALE + $micLevel * LEVEL_WAVE_GAIN);

	/*
	 * The session menu. A session with takes can be exported, renamed or
	 * deleted (one divider keeps Delete apart). A new one has nothing to act on
	 * yet; on phones, where the Exam / Casual switch does not fit the bar, its
	 * menu offers the mode instead.
	 */
	const SESSION_ACTIONS: MenuItem[] = [
		{ value: 'export', label: 'Export transcript', before: sessionActionIcon },
		{ value: 'rename', label: 'Rename session', before: sessionActionIcon },
		{ value: 'delete', label: 'Delete session', before: sessionActionIcon, color: 'error', divider: { top: true } }
	];
	const modeMenu = $derived<MenuItem[]>([
		{
			value: 'mode',
			label: 'Practice mode',
			section: true,
			items: MODE_OPTIONS.map((option) => ({
				value: `mode:${option.value}`,
				label: option.label,
				after: modeCheck,
				type: 'radio' as const,
				checked: option.value === $practice.mode
			}))
		}
	]);
	/** Phones have no session line, so there the actions sit under the session's language, level and mode. */
	const sessionSummary = $derived(
		[language?.name ?? 'Language', $appSettings.level, PRACTICE_MODE_LABEL[$practice.mode]].join(' · ')
	);
	const lockedSessionMenu = $derived<MenuItem[]>(
		phone ? [{ value: 'session', label: sessionSummary, section: true, items: SESSION_ACTIONS }] : SESSION_ACTIONS
	);
	const sessionActions = $derived(locked ? lockedSessionMenu : modeMenu);
	/** Desktop shows the session menu once there is a session to rename; phones always need it for the mode. */
	const showSessionMenu = $derived((locked || phone) && !busy && !recording);

	function onSessionAction(item: MenuItem): void {
		const key = String(item.value);
		if (key === 'export') void exportCurrentTranscript();
		else if (key === 'rename') beginRename();
		else if (key === 'delete') deleteOpen = true;
		else if (key.startsWith('mode:')) chooseMode(key.slice('mode:'.length));
	}

	async function exportCurrentTranscript(): Promise<void> {
		const sessionId = $practice.sessionId;
		if (!live || !sessionId) return;
		try {
			if (await exportSessionTranscript(sessionId)) toast('Transcript exported');
		} catch (error) {
			toast(error instanceof Error ? `Could not export: ${error.message}` : 'Could not export the transcript.');
		}
	}

	const stats = $derived.by(() => {
		const attempts = $practice.attempts;
		return {
			attempts: attempts.length,
			words: attempts.reduce((sum, attempt) => sum + attempt.wordCount, 0),
			time: attempts.reduce((sum, attempt) => sum + attempt.durationSec, 0),
			errors: attempts.reduce(
				(sum, attempt) => sum + attempt.corrections.filter((item) => item.severity === 'error').length,
				0
			)
		};
	});
</script>

{#snippet sessionActionIcon({ item }: { item: { value: unknown } })}
	{#if item.value === 'export'}<Download size={16} />{:else if item.value === 'rename'}<Pencil size={16} />{:else}<Trash2 size={16} />{/if}
{/snippet}

<!-- Title, language, level and mode; CSS draws the dots between them, so a short line never starts with one. -->
{#snippet sessionLine()}
	<span class="session-title" title={$practice.prompt.title || undefined}>{$practice.prompt.title || 'New session'}</span>
	<span>{language?.name ?? 'Language'}</span>
	<span>{$appSettings.level}</span>
	<span title={locked ? MODE_LOCKED_HINT : undefined}>{PRACTICE_MODE_LABEL[$practice.mode]}</span>
{/snippet}

<!--
	The bar's main action, the one filled key: start speaking (or open setup
	first), finish the take, or cancel the work in progress. Phones show it as
	a round icon.
-->
{#snippet mainAction()}
	{#if busy}
		<!-- A slow provider must not hold the learner hostage until its timeout. -->
		<Button variant="text" class="bar-action" onclick={cancelRecording}>Cancel</Button>
	{:else if recording}
		<Button variant="primary" shape={phone ? 'round' : 'rect'} class="bar-action main-action" aria-label="Finish take" onclick={() => stopAndAnalyze()}>
			{#snippet icon()}<Square size={14} />{/snippet}
			<!-- Phones: icon only, a round key. -->
			{#if !phone}<span>Finish take</span>{/if}
		</Button>
	{:else if sessionReady}
		<Button variant="primary" shape={phone ? 'round' : 'rect'} class="bar-action main-action" aria-label="Start speaking" inert={!live} onclick={() => startRecording()}>
			{#snippet icon()}<Mic size={16} />{/snippet}
			{#if !phone}<span>Start speaking</span>{/if}
		</Button>
	{:else}
		<Button variant="primary" class="bar-action" onclick={() => goto(setupDestination.href)}>
			{setupDestination.label}
		</Button>
	{/if}
{/snippet}

<!--
	Phones: the bar's second row, under the prompt: every button, the
	recording or the progress when there is one, and the main action last,
	under the thumb. (The navigation menu starts the row; see AppHeader.) The
	session line is left out: it cost room for nothing on a phone.
-->
{#snippet phoneRow()}
	{#if recording}
		{@render recordingLevel()}
		<Button variant="text" class="icon-button bar-button" aria-label="Discard this take" onclick={askToDiscard}>
			{#snippet icon()}<X size={16} />{/snippet}
		</Button>
	{:else if busy}
		{@render workInProgress()}
	{:else}
		<span class="min-w-0 flex-1" aria-hidden="true"></span>
	{/if}
	{#if !recording && !busy}
		<Button variant="text" class="icon-button bar-button" aria-label="New prompt" inert={!live} onclick={() => nextPrompt()}>
			{#snippet icon()}<SkipForward size={16} />{/snippet}
		</Button>
	{/if}
	{#if $practice.attempts.length > 0}
		<Button
			variant="text"
			class="icon-button bar-button"
			aria-label="Takes in this session"
			aria-controls="paper-timeline"
			aria-expanded={timelineOpen}
			data-timeline-toggle
			onclick={() => (timelineOpen = !timelineOpen)}
		>
			{#snippet icon()}<Layers size={16} />{/snippet}
		</Button>
	{/if}
	<Button
		variant="text"
		class="icon-button bar-button {errorCount > 0 ? 'with-count' : ''}"
		aria-label={errorCount > 0 ? `Feedback, ${countLabel(errorCount, 'error')}` : 'Feedback'}
		aria-expanded={coachOpen}
		onclick={() => (coachOpen = !coachOpen)}
	>
		{#snippet icon()}<MessageSquareText size={16} />{/snippet}
		{#if errorCount > 0}<span class="bar-count" aria-hidden="true">{errorCount}</span>{/if}
	</Button>
	{#if showSessionMenu}
		<Menu items={sessionActions} placement="top-end" onSelect={onSessionAction}>
			{#snippet trigger(props)}<Button {...props} variant="text" class="icon-button bar-button" aria-label="Session actions" inert={!live}>
				{#snippet icon()}<MoreHorizontal size={16} />{/snippet}
			</Button>{/snippet}
		</Menu>
	{/if}
	{@render mainAction()}
{/snippet}

<!-- Desktop: the prompt's controls beside it in the one row. -->
{#snippet desktopActions()}
	{#if busy}
		{@render workInProgress()}
	{:else if recording}
		{@render recordingLevel()}
		<Button variant="text" class="icon-button" aria-label="Discard this take" title="Discard this take" onclick={askToDiscard}>
			{#snippet icon()}<X size={16} />{/snippet}
		</Button>
	{:else}
		<Button variant="text" class="icon-button" aria-label="New prompt" title="New prompt" inert={!live} onclick={() => nextPrompt()}>
			{#snippet icon()}<SkipForward size={16} />{/snippet}
		</Button>
	{/if}
	{@render mainAction()}

	<!--
		The mode switch is offered only where it can be used: a new session,
		before its first take (the session line names the mode after that).
		While that take is recorded or processed it makes room, but stays
		mounted: mounted again, its tabs came back one at a time ("Exam" alone
		for a frame).
	-->
	{#if !locked}
		<div class="bar-mode" class:making-room={recording || busy}>
			<span class="bar-divider" aria-hidden="true"></span>
			<SegmentedControl
				value={$practice.mode}
				options={MODE_OPTIONS}
				ariaLabel="Practice mode"
				onValueChange={chooseMode}
				size="sm"
				class="practice-mode-control"
			/>
		</div>
	{/if}
	<!-- Renaming or deleting mid-take would race the take being saved into this session. -->
	{#if showSessionMenu}
		<Menu items={sessionActions} placement="bottom-end" onSelect={onSessionAction}>
			{#snippet trigger(props)}<Button {...props} variant="text" class="icon-button" aria-label="Session actions" inert={!live}>
				{#snippet icon()}<MoreHorizontal size={16} />{/snippet}
			</Button>{/snippet}
		</Menu>
	{/if}
{/snippet}

<!-- The live level and the timer while recording. -->
{#snippet recordingLevel()}
	<div class="bar-recording" in:fade={{ duration: 160 }}>
		<!-- The level scales the whole waveform at once: one transform per update, not one per bar. -->
		<div class="waveform" aria-hidden="true">
			<div class="wave-bars" style:transform={`scaleY(${waveScale})`}>
				{#each WAVE_PROFILE as height, index (index)}
					<span style:transform={`scaleY(${height})`}></span>
				{/each}
			</div>
		</div>
		<span class="bar-timer"><span class="text-foreground">{formatClock($practice.elapsed)}</span><span class="max-sm:hidden">{' / '}{formatClock(MAX_RECORDING_SEC)}</span></span>
	</div>
{/snippet}

<!-- Transcribing or evaluating: what is happening and how far along (phones keep the percentage for the bar alone). -->
{#snippet workInProgress()}
	<div class="bar-busy" aria-live="polite" in:fade={{ duration: 160 }}>
		<Loader2 class="size-4 shrink-0 animate-spin text-muted-foreground" />
		<div class="min-w-0 flex-1">
			<div class="flex items-center justify-between gap-2 text-[12px]">
				<span class="truncate font-medium">{waitingText ?? ($practice.statusText || 'Working…')}</span>
				{#if $practice.progress}<span class="meta shrink-0 max-sm:hidden">{$practice.progress.progress}%</span>{/if}
			</div>
			<Progress
				class="mt-1"
				value={$practice.progress?.progress ?? ($practice.phase === 'evaluating' ? 92 : 8)}
				color="var(--foreground)"
				height="4px"
				aria-label="Progress of this take"
			/>
		</div>
	</div>
{/snippet}

{#snippet modeCheck({ item }: { item: { value: unknown } })}
	<Check size={15} class="menu-check {String(item.value) === `mode:${$practice.mode}` ? '' : 'invisible'}" aria-hidden="true" />
{/snippet}

<div
	class="practice-grid relative grid h-full grid-cols-1"
	data-glare={glareTone}
	class:coach-closed={!coachShown}
	class:column-closed={!coachColumnOpen}
	class:pulled-open={pulledOpen}
	style:--feedback-content-width={feedbackContentWidthStyle}
>
	<section class="practice-stage relative flex min-h-0 min-w-0 flex-col overflow-clip">
		<!-- The mode's glare, clipped to the stage: its blobs reach past the edge, and the page must never pan sideways. -->
		<div class="ambience" aria-hidden="true">
			<div class="ambient ambient-one" use:slowDrift></div>
			<div class="ambient ambient-two" use:slowDrift></div>
			<div class="ambient ambient-three" use:slowDrift></div>
		</div>

		<!--
			One bar for the whole page: navigation, the prompt (or the recording, or
			the work in progress) and its controls, the mode and the session menu.
			Phones split it in two rows inside the same bar: the prompt above, every
			button below; swiping up on it pulls Feedback up.
		-->
		<AppHeader below={phone ? phoneRow : undefined} actions={phone ? undefined : desktopActions} preview={!live} bind:element={bar}>
			{#snippet heading()}
				{#if renaming}
					<form class="rename-form" onsubmit={(event) => { event.preventDefault(); void commitRename(); }} in:fly={{ y: -5, duration: 160 }} out:fade={{ duration: 120 }}>
						<TextField
							bind:value={renameValue}
							aria-label="Session name"
							class="rename-input"
							onkeydown={(event) => {
								if (event.key === 'Escape') renaming = false;
							}}
						/>
						<Button type="submit" variant="primary">Save</Button>
						<Button variant="text" class="icon-button" aria-label="Cancel rename" onclick={() => (renaming = false)}>
							{#snippet icon()}<X size={16} />{/snippet}
						</Button>
					</form>
				{:else}
					<!-- The prompt is the page's heading in every phase (it is what the learner talks about); the session is the line under it. -->
					<div class="bar-prompt" in:fade={{ duration: 200 }}>
						{#if $practice.mode === 'freeflow'}
							<h1 class="prompt-text freeflow-prompt" data-text-section="prompt" dir="auto">
								Talk about anything you like
							</h1>
						{:else}
							<h1
								class="prompt-text"
								class:with-note={$practice.promptEnglishFallback}
								data-text-section="prompt"
								dir="auto"
								title={$practice.prompt.text}
							>
								{$practice.prompt.text}
							</h1>
							{#if $practice.promptEnglishFallback}
								<p class="prompt-language-note" role="status">
									Shown in English: no prompt could be written in {instructionLanguage.name} yet.
								</p>
							{/if}
						{/if}
						{#if !phone}<p class="session-line">{@render sessionLine()}</p>{/if}
					</div>
				{/if}
			{/snippet}
		</AppHeader>

		<!-- Setup, usage, reminders and errors: a slim strip under the bar, only when there is something to say (and never for a sample session). -->
		{#if live && ($practice.error || (!busy && !recording && (!sessionReady || usageWarning || ($reminders.ready && $reminders.due && sessionReady))))}
			<div class="bar-notices" in:fly={{ y: -6, duration: 160 }} out:fade={{ duration: 140 }}>
				{#if $practice.error}
					<div class="bar-notice" data-tone="error" role="alert">
						<AlertTriangle class="notice-icon size-4 shrink-0" />
						<div class="min-w-0 flex-1">
							<p class="max-h-24 overflow-y-auto break-words whitespace-pre-wrap">{$practice.error}</p>
							<a class="ink-link" href={pageHref('/settings')}>Open Settings</a>
						</div>
						<Button variant="text" class="icon-button" aria-label="Dismiss error" onclick={clearError}>
							{#snippet icon()}<X size={16} />{/snippet}
						</Button>
					</div>
				{/if}
				{#if !busy && !recording && !sessionReady}
					<!-- What is left to set up; the bar's main action is the way there, so the line carries no link of its own. -->
					<div class="bar-notice" data-tone="note" role="status">
						<p class="min-w-0">
							{#if checkingData}
								Checking {language?.name ?? 'language'} data…
							{:else if missingRequirements.length === 1 && firstMissing}
								{firstMissing.detail}
							{:else if missingRequirements.length > 1}
								Set up {missingList} first.
							{:else}
								Finish setup before you start speaking.
							{/if}
						</p>
					</div>
				{:else if !busy && !recording && usageWarning}
					{@const tone = usageWarning.level === 'error' ? 'error' : 'warn'}
					<div class="bar-notice usage-notice" data-tone={tone} role="status">
						<AlertTriangle class="notice-icon size-4 shrink-0" />
						<p class="min-w-0">
							{usageWarning.message}
							{#if otherUsageWarnings > 0}<span class="text-muted-foreground"> (+{otherUsageWarnings} more)</span>{/if}
							<a class="ink-link" href={`${pageHref('/settings')}#usage`}>See usage</a>
						</p>
					</div>
				{/if}
				{#if !busy && !recording && sessionReady && $reminders.ready && $reminders.due}
					<div class="bar-notice reminder-notice" data-tone="note" role="status">
						<Bell class="notice-icon size-4 shrink-0" />
						<p class="min-w-0 flex-1">
							A short take now keeps {language?.name ?? 'your language'} fresh.
						</p>
						<Button class="reminder-start" onclick={() => startRecording()}>Start speaking</Button>
						<Button
							variant="text"
							class="icon-button"
							aria-label="Dismiss reminder"
							title="Not now"
							onclick={snoozeReminders}
						>
							{#snippet icon()}<X size={16} />{/snippet}
						</Button>
					</div>
				{/if}
			</div>
		{/if}

		<!-- The bar's notices come and go around every take: the stack glides to its new place instead of jumping. -->
		<div class="relative z-10 min-h-0 flex-1" use:glideOnShift>
			<AttemptStream {activeCorrectionId} onSelectCorrection={selectCorrection} bind:timelineOpen />
			{#if $practice.attempts.length === 0}
				<div class="empty-stage pointer-events-none absolute inset-0 grid place-items-center px-8 pb-12" in:fade={{ duration: 420 }} out:fade={{ duration: 160 }}>
					<div class="max-w-sm text-center">
						<p class="empty-title">Answer the prompt out loud</p>
						<p class="empty-line">Each take lands here, with its corrections marked in your words.</p>
					</div>
				</div>
			{/if}
		</div>

	</section>

	<!-- Phones: Feedback opens as a sheet over the page (from the bar's button, or pulled up from the bar); tapping outside or swiping it down closes it, and the shade follows it. -->
	{#if coachOpen}
		<button
			type="button"
			class="coach-scrim"
			aria-label="Close feedback"
			style:opacity={1 - feedbackSwipeProgress}
			onclick={() => (coachOpen = false)}
		></button>
	{/if}
	<FeedbackPanel
		attempt={active}
		{activeCorrectionId}
		{stats}
		bind:open={coachOpen}
		bind:contentWidth={feedbackContentWidth}
		bind:shell={feedbackSheet}
		onSelectCorrection={selectCorrection}
		onSwipeProgress={(progress) => (feedbackSwipeProgress = progress)}
	/>

	<!--
		A paper index tab in the Feedback sidebar, poking out of its left edge with
		the take's error count. Open, the sidebar covers it (tucked in); collapsed,
		it rides the edge out and pops out to open the sidebar again. Phones open
		Feedback from the top bar instead.
	-->
	{#if !phone}
		<button
			type="button"
			class="feedback-bookmark"
			style:--feedback-content-width={feedbackContentWidthStyle}
			class:tucked={coachOpen}
			class:clean={errorCount === 0}
			aria-label={`Open feedback: ${countLabel(errorCount, 'error')}`}
			title="Open feedback"
			inert={coachOpen}
			onclick={() => (coachOpen = true)}
		>
			<span class="tab-paper">
				<MessageSquareText size={12} />
				<span class="tab-count">{errorCount}</span>
			</span>
		</button>
	{/if}
</div>

<ConfirmDialog
	bind:open={discardOpen}
	title="Discard this take?"
	description={`${formatClock($practice.elapsed)} recorded so far. A discarded take is not checked or saved.`}
	cancelLabel="Keep recording"
	confirmLabel="Discard take"
	tone="destructive"
	onconfirm={confirmDiscard}
/>

<!-- Worded as History's delete, so the same question reads the same wherever it is asked. -->
<ConfirmDialog
	bind:open={deleteOpen}
	title="Delete this session?"
	description={`“${$practice.prompt.title || 'New session'}” and all its takes, corrections and recordings will be removed. This cannot be undone.`}
	cancelLabel="Keep session"
	confirmLabel="Delete session"
	tone="destructive"
	onconfirm={() => {
		deleteOpen = false;
		void deleteCurrent();
	}}
/>

<style>
	/* Set per element, never inherited: see the desktop layout below. */
	@property --feedback-content-width {
		syntax: '*';
		inherits: false;
	}

	.practice-grid {
		/* Transparent so the app's paper texture shows behind the practice stage. */
		background: transparent;
		/* How long the Feedback sidebar takes to slide in or out (desktop). */
		--feedback-slide-duration: 180ms;
		--feedback-slide-easing: cubic-bezier(0.22, 1, 0.36, 1);
		/*
		 * The Feedback sheet (phones, tablets) comes up on a curve that starts
		 * gently (`SHEET_CURVE`, gestures/sheetMotion.ts): it travels most of the
		 * screen, and 180 ms on a front-loaded curve moved it 263 px in one frame,
		 * which read as a jump. It goes down faster than it came, accelerating away.
		 */
		--feedback-sheet-rise: 420ms;
		--feedback-sheet-drop: 260ms;
		--feedback-sheet-easing: cubic-bezier(0.35, 0.1, 0.3, 1);
		/* The ambience's two inks: brand by default, mode-coloured once a session exists. */
		--glare-one: var(--brand);
		--glare-two: var(--brand);
		--glare-three: var(--brand);
		--glare-soft: var(--brand);
		/* Perceptual strength: red needs more colour at the same alpha to read as bright as cyan. */
		--glare-strength-one: 14%;
		--glare-strength-two: 12%;
		--glare-strength-three: 10%;
		--glare-strength-soft: 10%;
	}
	:global(.practice-grid[data-glare='casual']) {
		--glare-one: var(--brand);
		--glare-two: var(--brand-2);
		--glare-three: var(--brand-3);
		--glare-soft: var(--brand-2);
	}
	:global(.practice-grid[data-glare='exam']) {
		--glare-one: var(--error);
		--glare-two: var(--destructive);
		--glare-three: var(--error);
		--glare-soft: var(--error);
		--glare-strength-one: 22%;
		--glare-strength-two: 18%;
		--glare-strength-three: 16%;
		--glare-strength-soft: 16%;
	}
	.practice-stage {
		isolation: isolate;
		/* The app's paper shows through; only the faint mode glow sits on it. */
		background: radial-gradient(circle at 8% 4%, color-mix(in srgb, var(--glare-soft) var(--glare-strength-soft), transparent), transparent 28%);
	}
	/*
	 * The glare's layer, the size of the stage and clipped to it. Its blobs
	 * reach past the stage's edges (26rem wide on a 390px phone); unclipped, they
	 * made the stage wider than the screen, and tapping a word panned the whole
	 * take sideways.
	 */
	.ambience {
		position: absolute;
		inset: 0;
		z-index: -1;
		overflow: clip;
		pointer-events: none;
	}
	/* ------------------------------------------------------------------ The bar's prompt and controls */

	.bar-prompt {
		min-width: 0;
	}
	/*
	 * The prompt, as the page's heading: the serif of the takes, up to two
	 * lines. Two 18px lines and the 12px session line fill the bar's 48px row
	 * exactly, so a long prompt never makes the bar taller.
	 */
	.prompt-text {
		display: -webkit-box;
		overflow: hidden;
		font-family: var(--font-serif);
		font-size: calc(0.9375rem * var(--text-scale-prompt, 1));
		font-weight: 600;
		line-height: 1.2;
		-webkit-box-orient: vertical;
		-webkit-line-clamp: 2;
		line-clamp: 2;
	}
	/* With the note under it, the prompt keeps to one line so the row still fits. */
	.prompt-text.with-note {
		-webkit-line-clamp: 1;
		line-clamp: 1;
	}
	.freeflow-prompt {
		color: var(--muted-foreground);
		font-weight: 500;
	}
	/* Says why the prompt is in English, in one quiet line that never takes a third line on phones. */
	.prompt-language-note {
		overflow: hidden;
		color: var(--muted-foreground);
		font-size: 12px;
		line-height: 14px;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	/*
	 * Title · language · level · mode. The title gives way first, but never
	 * to nothing: a bare "· French" read as a broken line. Its line box is
	 * 12px tall (see the prompt); the letters' tails may hang below it, so it
	 * clips only sideways.
	 */
	.session-line {
		display: flex;
		align-items: baseline;
		min-width: 0;
		overflow-x: clip;
		color: var(--muted-foreground);
		font-size: 12px;
		line-height: 12px;
		white-space: nowrap;
	}
	.session-line > span {
		flex-shrink: 0;
	}
	.session-line > span + span::before {
		content: '·';
		margin-inline: 6px;
		color: var(--faint);
	}
	.session-line > .session-title {
		flex-shrink: 1;
		min-width: 6ch;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	/* Beside the prompt on desktop; in the second row on phones. */
	.bar-recording {
		display: flex;
		flex: 1 1 auto;
		align-items: center;
		gap: 0.625rem;
		width: 9rem;
		min-width: 0;
	}
	/* Clips the bars to the bar's height when a loud level scales them past it. */
	.waveform {
		display: flex;
		flex: 1;
		align-items: center;
		justify-content: center;
		min-width: 0;
		height: 2rem;
		overflow: hidden;
	}
	.wave-bars {
		display: flex;
		align-items: center;
		gap: 3px;
		height: 100%;
		transform-origin: center;
		transition: transform 75ms;
	}
	/* Pencil-grey strokes: the record key beside them carries the accent. */
	.waveform span {
		flex-shrink: 0;
		width: 3px;
		height: 1.75rem;
		border-radius: 999px;
		background: var(--muted-foreground);
		transform-origin: center;
	}
	.bar-timer {
		flex-shrink: 0;
		color: var(--muted-foreground);
		font-family: var(--font-mono);
		font-size: 0.8125rem;
		font-variant-numeric: tabular-nums;
	}
	.bar-busy {
		display: flex;
		flex: 1 1 auto;
		align-items: center;
		gap: 0.5rem;
		width: 12rem;
		min-width: 0;
	}
	.practice-grid :global(.ui-button.bar-action) {
		height: 32px;
		padding-inline: 12px;
		gap: 6px;
		font-weight: 500;
	}
	.bar-mode {
		display: contents;
	}
	.bar-mode.making-room {
		display: none;
	}
	.bar-divider {
		width: 1px;
		height: 20px;
		margin-inline: 0.25rem;
		background: var(--border);
	}

	/*
	 * Setup, usage, reminder and error notices: a slim strip under the bar.
	 * Only a problem is tinted (ochre for a limit near, brick for a failure);
	 * a to-do or a reminder is plain card stock.
	 */
	.bar-notices {
		position: relative;
		z-index: 15;
		display: grid;
		gap: 0.5rem;
		padding: 0.5rem var(--page-gutter) 0;
	}
	.bar-notice {
		--tone: var(--warn);
		display: flex;
		align-items: flex-start;
		gap: 0.5rem;
		padding: 0.5rem 0.75rem;
		border: 1px solid color-mix(in srgb, var(--tone) 30%, transparent);
		border-radius: var(--radius);
		background: color-mix(in srgb, var(--tone) 9%, var(--card));
		color: var(--foreground);
		font-size: 0.8125rem;
		line-height: 1.45;
	}
	.bar-notice[data-tone='error'] {
		--tone: var(--error);
	}
	.bar-notice[data-tone='note'] {
		border-color: var(--sheet-line);
		background: var(--card);
	}
	.bar-notice[data-tone='note'] :global(.notice-icon) {
		color: var(--muted-foreground);
	}
	.reminder-notice {
		flex-wrap: wrap;
		align-items: center;
	}
	.reminder-notice p {
		flex: 1 1 10rem;
	}
	.bar-notice :global(.ui-button.reminder-start) {
		height: 28px;
		padding-inline: 0.625rem;
		font-size: 0.75rem;
	}
	.bar-notice :global(.notice-icon) {
		margin-top: 0.125rem;
		color: var(--tone);
	}

	.practice-grid :global(.ui-button.icon-button) { width: 32px; height: 32px; padding: 0; color: var(--muted-foreground); }

	/* The rename field takes the heading's room (the heading slot itself flexes; the form must too, or it collapsed to "Lo…"). */
	.rename-form {
		display: flex;
		flex: 1;
		align-items: center;
		gap: 0.25rem;
		min-width: 16rem;
		max-width: 28rem;
	}
	:global(.rename-input) { min-width: 0; flex: 1; }

	/* A new session's empty stage: what to do, in a line, where the first take will land. */
	.empty-title {
		font-size: 0.9375rem;
		font-weight: 500;
		line-height: 1.4;
	}
	.empty-line {
		margin-top: 0.25rem;
		color: var(--muted-foreground);
		font-size: 0.875rem;
		line-height: 1.45;
		text-wrap: pretty;
	}
	/*
	 * The mode's glow: two large soft colours that drift slowly out of phase,
	 * the way Apple's tinted backgrounds move. The animation is transform-only,
	 * so the compositor runs it; the paper underneath never repaints. The
	 * gradients are the blur; no filter is needed.
	 */
	.ambient {
		position: absolute;
		z-index: -1;
		border-radius: 999px;
		pointer-events: none;
		opacity: 0.5;
		will-change: transform;
	}
	/* Large and low, where the page is visible under the cards, so the colour actually reads. */
	.ambient-one {
		right: 6%;
		bottom: 2%;
		width: 24rem;
		height: 24rem;
		background: radial-gradient(circle, color-mix(in srgb, var(--glare-one) var(--glare-strength-one), transparent), transparent 68%);
		animation: glare-drift-one 38s ease-in-out infinite alternate;
	}
	.ambient-two {
		bottom: 16%;
		left: 2%;
		width: 20rem;
		height: 20rem;
		background: radial-gradient(circle, color-mix(in srgb, var(--glare-two) var(--glare-strength-two), transparent), transparent 68%);
		animation: glare-drift-two 46s ease-in-out -12s infinite alternate;
	}
	.ambient-three {
		bottom: 6%;
		left: 30%;
		width: 26rem;
		height: 26rem;
		background: radial-gradient(circle, color-mix(in srgb, var(--glare-three) var(--glare-strength-three), transparent), transparent 70%);
		animation: glare-drift-three 52s ease-in-out -20s infinite alternate;
	}
	@keyframes glare-drift-one {
		0% { transform: translate3d(0, 0, 0) scale(1); }
		50% { transform: translate3d(-7%, 5%, 0) scale(1.14); }
		100% { transform: translate3d(6%, -6%, 0) scale(0.92); }
	}
	@keyframes glare-drift-two {
		0% { transform: translate3d(0, 0, 0) scale(1); }
		50% { transform: translate3d(8%, -6%, 0) scale(0.9); }
		100% { transform: translate3d(-6%, 5%, 0) scale(1.16); }
	}
	@keyframes glare-drift-three {
		0% { transform: translate3d(0, 0, 0) scale(1); }
		50% { transform: translate3d(-8%, -5%, 0) scale(1.1); }
		100% { transform: translate3d(7%, 4%, 0) scale(0.94); }
	}
	/*
	 * Running, the drift had the whole window redrawn every frame (23 ms frames
	 * against 16.7 paused, 2026-11-08; half a core at idle in WebKitGTK,
	 * 2026-11-21) and stuttered everything else on this page. So its animations
	 * stay paused and `slowDrift` moves their clocks on twice a second, in
	 * steps of about a pixel: nothing is redrawn in between.
	 */
	.ambient-one,
	.ambient-two,
	.ambient-three {
		animation-play-state: paused;
	}
	@media (prefers-reduced-motion: reduce) {
		.ambient {
			animation: none;
			will-change: auto;
		}
	}
	@media (prefers-reduced-motion: reduce) {
		.practice-grid { --feedback-slide-duration: 1ms; --feedback-sheet-rise: 1ms; --feedback-sheet-drop: 1ms; }
		.wave-bars { transition-duration: 1ms !important; }
	}
	/*
	 * Desktop: the sidebar lies over the right of the page and slides in and
	 * out whole (a transform, so the compositor moves it), instead of squeezing
	 * its text. Its column only keeps the room free: it changes at once, so the
	 * takes reflow once, under the sidebar or into the room it is sliding into.
	 * (Animating the column itself laid out the whole stack, every word of
	 * every card, on every frame of the slide.)
	 *
	 * Its width follows its content: FeedbackPanel reports the narrowest width
	 * at which its toolbar and cards lay out as they do at the maximum
	 * (`--feedback-content-width`), and the takes get the rest. The maximum is
	 * the old fixed width; the minimum keeps a usable column. A content change
	 * resizes the column and the sidebar together, at once.
	 *
	 * That width is set on just the elements that use it (the grid, the panel
	 * and the bookmark) and does not inherit (see `@property` above): on the
	 * grid an inherited variable restyled every word of every card whenever it
	 * changed (57 ms on the long takes), which happens as each take is shown.
	 */
	/* SIDEBAR_LAYOUT condition, as in src/lib/practice/layout.ts */
	@media (min-width: 1024px) or ((min-width: 700px) and (max-height: 520px)) {
		.practice-grid {
			--feedback-min-width: 330px;
			--feedback-max-width: clamp(var(--feedback-min-width), 31vw, 440px);
			grid-template-columns: minmax(0, 1fr) clamp(
				var(--feedback-min-width),
				var(--feedback-content-width, var(--feedback-max-width)),
				var(--feedback-max-width)
			);
		}
		.practice-grid.column-closed { grid-template-columns: minmax(0, 1fr) 0px; }
		.practice-grid :global(aside.feedback-shell),
		.feedback-bookmark {
			--feedback-open-width: clamp(
				var(--feedback-min-width),
				var(--feedback-content-width, var(--feedback-max-width)),
				var(--feedback-max-width)
			);
		}
		.practice-grid :global(aside.feedback-shell) {
			position: absolute;
			top: 0;
			right: 0;
			bottom: 0;
			width: var(--feedback-open-width);
			transition: transform var(--feedback-slide-duration) var(--feedback-slide-easing);
		}
		/* Its shadow goes once it is out of sight, or a sliver would stay at the window's edge. */
		.practice-grid.coach-closed :global(aside.feedback-shell) {
			box-shadow: none;
			transform: translateX(100%);
			transition:
				transform var(--feedback-slide-duration) var(--feedback-slide-easing),
				box-shadow 0s linear var(--feedback-slide-duration);
		}
	}
	/* SIDEBAR_LAYOUT condition, as in src/lib/practice/layout.ts */
	@media not ((min-width: 1024px) or ((min-width: 700px) and (max-height: 520px))) {
		.practice-grid { grid-template-rows: minmax(0, 1fr) 42%; }
		.practice-grid.coach-closed { grid-template-rows: minmax(0, 1fr) 0px; }
	}
	/* Tablets: the panel rises into the room under the takes. */
	/* SIDEBAR_LAYOUT condition, as in src/lib/practice/layout.ts */
	@media (min-width: 641px) and (not ((min-width: 1024px) or ((min-width: 700px) and (max-height: 520px)))) {
		.practice-grid:not(.coach-closed) :global(aside.feedback-shell) {
			animation: sheet-in var(--feedback-sheet-rise) var(--feedback-sheet-easing);
		}
	}
	.coach-scrim { display: none; }
	/* Below desktop, collapsed feedback is gone entirely; the bookmark (or, on phones, the top bar) brings it back. */
	/* SIDEBAR_LAYOUT condition, as in src/lib/practice/layout.ts */
	@media not ((min-width: 1024px) or ((min-width: 700px) and (max-height: 520px))) {
		.practice-grid.coach-closed :global(aside.feedback-shell) { display: none; }
	}

	/*
	 * The bookmark: a manila card-stock tab sticking out of the sidebar's left
	 * edge, like a divider tab in a notebook. The button rides the sidebar's
	 * edge (moved by its width, with the sidebar's own slide), and the
	 * paper sits under the sidebar, so sliding the paper right tucks it in.
	 * Tucking is quick; coming out waits for the sidebar to start leaving and
	 * overshoots a little. Both are transforms, so the compositor runs them.
	 * Its deckled edge is a clip, so its shadow is on the button around it.
	 */
	.feedback-bookmark {
		position: absolute;
		top: 68px;
		right: 0;
		z-index: 12;
		padding: 0;
		border: 0;
		background: none;
		filter:
			drop-shadow(-1px 1px 1px rgb(60 40 15 / 0.35))
			drop-shadow(-3px 5px 6px rgb(60 40 15 / 0.2));
		cursor: pointer;
		transform: translateX(calc(-1 * var(--feedback-open-width, 0px)));
		transition: transform var(--feedback-slide-duration) var(--feedback-slide-easing);
	}
	.practice-grid.coach-closed .feedback-bookmark {
		transform: translateX(0);
	}
	.feedback-bookmark .tab-paper {
		transition: transform 260ms cubic-bezier(0.34, 1.45, 0.64, 1) 100ms;
	}
	.feedback-bookmark.tucked .tab-paper {
		transform: translateX(105%);
		transition: transform 140ms cubic-bezier(0.4, 0, 1, 1);
	}
	.feedback-bookmark:not(.tucked):hover .tab-paper,
	.feedback-bookmark:not(.tucked):focus-visible .tab-paper {
		transform: translateX(-3px);
		transition: transform 0.18s cubic-bezier(0.22, 1, 0.36, 1);
	}
	/*
	 * Manila card stock: fibres and grain, crumpled light and shade, one
	 * crease, a deckled outer edge, and a darker band where it slides under the
	 * sidebar. The count is written on it in red pencil (graphite green when
	 * the take is clean).
	 */
	.feedback-bookmark .tab-paper {
		--manila: #e8d4a4;
		--paper-glow: rgb(255 252 240 / 0.45);
		--paper-shadow: rgb(120 85 35 / 0.18);
		--fold-shade: rgb(105 75 30 / 0.3);
		--crease-light: rgb(255 250 235 / 0.45);
		--crease-dark: rgb(110 80 30 / 0.22);
		--pencil: #a3271b;
		--icon-opacity: 0.75;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 1px;
		width: 32px;
		height: 50px;
		padding-right: 3px;
		background-color: var(--manila);
		background-image:
			radial-gradient(ellipse 70% 45% at 30% 22%, var(--paper-glow), transparent 70%),
			radial-gradient(ellipse 60% 40% at 70% 78%, var(--paper-shadow), transparent 72%),
			linear-gradient(112deg, transparent 44%, var(--crease-light) 47%, var(--crease-dark) 49.5%, transparent 53%),
			linear-gradient(270deg, var(--fold-shade), transparent 7px),
			url('../textures/bookmark-grain.webp'),
			url('../textures/bookmark-fibres.webp');
		background-size: auto, auto, auto, auto, 120px 120px, 90px 90px;
		background-blend-mode: screen, multiply, normal, multiply, multiply, soft-light;
		color: var(--pencil);
		clip-path: polygon(
			4px 0, 100% 0, 100% 100%, 4px 100%,
			2px 94%, 3px 87%, 0 80%, 2px 72%, 1px 64%, 3px 56%, 0 48%,
			2px 40%, 1px 32%, 3px 24%, 0 16%, 2px 8%
		);
	}
	.feedback-bookmark.clean .tab-paper {
		--pencil: #2f5f57;
	}
	/*
	 * Dark: kraft card stock dark enough for light pencil, with the light and
	 * the crease kept faint. A bright patch behind the count or the icon left
	 * them at 2.7:1; now the worst spot is 5.8:1 (measured at 4x, 2026-11-01).
	 */
	:global([data-theme='dark']) .feedback-bookmark .tab-paper {
		--manila: #4f412b;
		--paper-glow: rgb(255 240 210 / 0.07);
		--paper-shadow: rgb(0 0 0 / 0.22);
		--fold-shade: rgb(0 0 0 / 0.4);
		--crease-light: rgb(255 240 210 / 0.06);
		--crease-dark: rgb(0 0 0 / 0.25);
		--pencil: #ffd9cc;
		--icon-opacity: 1;
	}
	:global([data-theme='dark']) .feedback-bookmark.clean .tab-paper {
		--pencil: #cdeee5;
	}
	.feedback-bookmark .tab-paper :global(svg) {
		opacity: var(--icon-opacity);
	}
	/* The count is printed, not handwritten: the timeline beside the takes keeps the app's one hand. */
	.tab-count {
		font-family: var(--font-mono);
		font-size: 12px;
		font-weight: 600;
		line-height: 1;
		font-variant-numeric: tabular-nums;
	}
	@media (prefers-reduced-motion: reduce) {
		.feedback-bookmark,
		.feedback-bookmark .tab-paper {
			transition-duration: 1ms !important;
			transition-delay: 0s !important;
		}
	}
	/* The phone's bar buttons; Feedback widens for its error count, printed after the icon like the bookmark's. */
	.practice-grid :global(.ui-button.bar-button) { width: 32px; height: 32px; }
	.practice-grid :global(.ui-button.bar-button.with-count) {
		width: auto;
		padding-inline: 8px;
	}
	.bar-count {
		color: var(--muted-foreground);
		font-family: var(--font-mono);
		font-size: 12px;
		font-weight: 500;
		line-height: 1;
		font-variant-numeric: tabular-nums;
	}

	/*
	 * Phones. There is no room to split the screen between takes and feedback,
	 * so Feedback is a bottom sheet over the page (the layout keeps nothing when
	 * closed), and the bar takes a second row for its small controls.
	 */
	@media (max-width: 640px) {
		/* Feedback opens from the bar; closed, it takes no room in the layout. */
		.practice-grid,
		.practice-grid.coach-closed { grid-template-rows: minmax(0, 1fr); }
		/*
		 * The sheet stays laid out when closed, just below the screen, on a
		 * layer of its own. Shown from `display: none`, its first frame laid out
		 * and drew the whole sheet at once (a 70–110 ms stall as it was pulled
		 * up, measured on a Galaxy S24 FE), and giving up its layer after each
		 * swipe drew it again. The button slides it; swipes move it directly.
		 */
		.practice-grid :global(aside.feedback-shell),
		.practice-grid.coach-closed :global(aside.feedback-shell) {
			display: flex;
			position: fixed;
			inset: auto 0 0 0;
			z-index: 70;
			height: min(82dvh, calc(100% - 56px));
			border-top: 1px solid var(--sheet-line);
			border-radius: var(--radius-dialog) var(--radius-dialog) 0 0;
			background-color: var(--card);
			box-shadow: var(--shadow-float);
			translate: 0 0;
			transition: translate var(--feedback-sheet-rise) var(--feedback-sheet-easing);
			will-change: translate;
		}
		/*
		 * Out of sight, its shadow too; it leaves faster than it came. Once it is
		 * gone it is hidden, so its card list (1,168 px tall with long takes) holds
		 * no layer on the graphics chip while the sheet is closed.
		 */
		.practice-grid.coach-closed :global(aside.feedback-shell) {
			box-shadow: none;
			translate: 0 calc(100% + 24px);
			visibility: hidden;
			transition:
				translate var(--feedback-sheet-drop) cubic-bezier(0.4, 0, 1, 1),
				visibility 0s linear var(--feedback-sheet-drop);
		}
		.coach-scrim {
			display: block;
			position: fixed;
			inset: 0;
			z-index: 65;
			border: 0;
			background: color-mix(in srgb, #000 32%, transparent);
			animation: scrim-in var(--feedback-sheet-rise) ease-out;
			/* Its own layer: it fades with every move of a swipe, which otherwise redrew the screen under it. */
			will-change: opacity;
		}
		/* Pulled up from the bar: the shade already came in with the finger. */
		.practice-grid.pulled-open .coach-scrim {
			animation: none;
		}
		/* The bar is at the bottom (see AppHeader); notices sit just above it. */
		.bar-notices { order: 98; padding: 0 var(--page-gutter) 0.375rem; }
		/*
		 * The bar's main action is a round icon key, one step above the 36px
		 * touch floor of the tools beside it, so the thumb finds it first; its
		 * label is the accessible name.
		 */
		.practice-grid { --main-action-size: 40px; }
		.practice-grid :global(.ui-button.bar-action.main-action) {
			width: var(--main-action-size);
			height: var(--main-action-size);
			min-width: var(--main-action-size);
			min-height: var(--main-action-size);
			padding: 0;
		}
		.prompt-text { font-size: calc(0.875rem * var(--text-scale-prompt, 1)); }
		.bar-recording, .bar-busy { width: auto; }
	}
	@keyframes sheet-in { from { transform: translateY(100%); } }
	@keyframes scrim-in { from { opacity: 0; } }
	@media (prefers-reduced-motion: reduce) {
		.practice-grid :global(aside.feedback-shell), .coach-scrim { animation: none !important; }
	}
</style>
