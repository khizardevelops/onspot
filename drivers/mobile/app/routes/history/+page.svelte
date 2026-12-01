<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * History: every session, written into one ruled exercise-book sheet as an
	 * index of dated entries. The day sits in the margin, each session is one
	 * or two ruled lines (title, time · takes · length · mode, the start of
	 * its latest take), and its rarer actions wait behind one "…" menu.
	 */
	import { pageHref } from '#lib/pages.js';
	import { formatClock } from '#lib/utils/clock.js';
	import { countLabel } from '#lib/utils/plural.js';
	import { dayLabel, startOfDay, timeOfDay } from '#lib/utils/days.js';
	import { onDestroy, onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import AppHeader from '#lib/components/AppHeader.svelte';
	import ConfirmDialog from '#lib/components/ConfirmDialog.svelte';
	import NotebookSheet from '#lib/components/NotebookSheet.svelte';
	import Menu, { type MenuItem } from '#lib/components/ui/Menu.svelte';
	import RestoreDatabaseButton from '#lib/components/RestoreDatabaseButton.svelte';
	import type { Attempt, Session } from '#lib/adapters/db/index.js';
	import { getCoreClient } from '#lib/core-client/client.js';
	import type {
		AttemptPreviewView,
		HistoryResponse,
		SessionView
	} from '#lib/core-client/types.gen.js';
	import { PRACTICE_MODE_LABEL } from '#lib/practice/modes.js';
	import { exportSessionTranscript } from '#lib/utils/sessionTranscript.js';
	import { importLegacyJsonBackup } from '#lib/utils/export.js';
	import {
		compileMatcher,
		markFirstMatch,
		regexProblem,
		sessionExcerpt,
		type MarkedText
	} from '#lib/utils/historySearch.js';
	import {
		hydrateLatestSession,
		openSession,
		playStoredAudio
	} from '#lib/stores/practice.js';
	import { toast } from '#lib/stores/toast.js';
	import { audioPlayer, stopAudio } from '#lib/stores/audio.js';
	import Button from '#lib/components/ui/Button.svelte';
	import ToggleButton from '#lib/components/ui/ToggleButton.svelte';
	import TextField from '#lib/components/ui/TextField.svelte';
	import FileButton from '#lib/components/ui/FileButton.svelte';
	import {
		CalendarArrowDown,
		CalendarArrowUp,
		CaseSensitive,
		Check,
		Download,
		Ellipsis,
		Pencil,
		Play,
		Regex,
		Search,
		SlidersHorizontal,
		Square,
		Trash2,
		Upload
	} from '@lucide/svelte';

	let sessions = $state<Session[]>([]);
	let attemptsBySession = $state<Record<string, Attempt[]>>({});
	let loading = $state(true);
	let loadError = $state('');
	let restoring = $state(false);
	/** The session whose transcript is being written, so a second export waits for it. */
	let exportingSessionId = $state<string | null>(null);

	let query = $state('');
	let regex = $state(false);
	let caseSensitive = $state(false);

	type SortOrder = 'newest' | 'oldest';
	const SORT_KEY = 'onspot.history.sort';
	/** Remembered per device; a view preference, not synced data. */
	let sortOrder = $state<SortOrder>(readSortOrder());

	function readSortOrder(): SortOrder {
		try {
			return localStorage.getItem(SORT_KEY) === 'oldest' ? 'oldest' : 'newest';
		} catch {
			return 'newest';
		}
	}

	const sortItems = $derived<MenuItem[]>(
		(['newest', 'oldest'] as const).map((value) => ({
			value,
			label: value === 'newest' ? 'Newest first' : 'Oldest first',
			after: menuCheck,
			type: 'radio' as const,
			checked: sortOrder === value
		}))
	);

	function setSortOrder(value: string): void {
		sortOrder = value === 'oldest' ? 'oldest' : 'newest';
		try {
			localStorage.setItem(SORT_KEY, sortOrder);
		} catch {
			// Storage may be disabled; the order still applies for this visit.
		}
	}

	/*
	 * Search options are on/off rows in a menu, which stays open so both can be
	 * set at once. Their key wears the options that are on, so a search that
	 * behaves unusually says why without opening anything.
	 */
	const optionItems = $derived<MenuItem[]>([
		{
			value: 'regex',
			label: 'Regex',
			before: optionIcon,
			after: menuCheck,
			keepOpenOnSelect: true,
			type: 'checkbox',
			checked: regex
		},
		{
			value: 'case',
			label: 'Match case',
			before: optionIcon,
			after: menuCheck,
			keepOpenOnSelect: true,
			type: 'checkbox',
			checked: caseSensitive
		}
	]);

	const activeOptionNames = $derived([regex ? 'Regex' : '', caseSensitive ? 'Match case' : ''].filter(Boolean));

	function toggleOption(value: string): void {
		if (value === 'regex') regex = !regex;
		else if (value === 'case') caseSensitive = !caseSensitive;
	}

	function isMenuRowChecked(value: unknown): boolean {
		if (value === 'regex') return regex;
		if (value === 'case') return caseSensitive;
		return value === sortOrder;
	}

	/** Groups takes by session and keeps each session's takes in the order they were made. */
	function groupAttempts(attemptRows: Attempt[]): Record<string, Attempt[]> {
		const grouped: Record<string, Attempt[]> = {};
		for (const attempt of attemptRows) (grouped[attempt.sessionId] ??= []).push(attempt);
		for (const list of Object.values(grouped)) {
			list.sort((a, b) => new Date(a.createdAt).getTime() - new Date(b.createdAt).getTime());
		}
		return grouped;
	}

	/**
	 * A bridge session has every column the screen reads. Its takes are previews:
	 * history only needs the transcript, duration and audio key, so the other
	 * attempt fields are left empty rather than inventing values.
	 */
	function coreSession(view: SessionView): Session {
		return {
			id: view.id,
			title: view.title,
			mode: view.mode as Session['mode'],
			startedAt: view.startedAt,
			endedAt: view.endedAt,
			createdAt: view.createdAt,
			updatedAt: view.updatedAt,
			setup: view.setup
				? {
						targetLanguage: view.setup.targetLanguage,
						instructionLanguage: view.setup.instructionLanguage,
						ttsMode: view.setup.ttsMode as 'local' | 'cloud',
						ttsVoice: view.setup.ttsVoice,
						explanationVoice: view.setup.explanationVoice,
						targetSpeechPace: view.setup.targetSpeechPace
					}
				: null
		};
	}

	function coreAttempt(view: AttemptPreviewView, sessionId: string): Attempt {
		return {
			id: view.id,
			sessionId,
			promptId: null,
			promptText: '',
			transcript: view.transcript,
			correctedText: null,
			translation: null,
			translations: null,
			ttsVoice: null,
			explanation: null,
			followUp: null,
			wordGlosses: null,
			durationSec: view.durationSec,
			wordCount: 0,
			audioKey: view.audioKey,
			createdAt: view.createdAt,
			updatedAt: view.createdAt
		};
	}

	async function load() {
		loading = true;
		loadError = '';
		try {
			const client = await getCoreClient();
			const response = await client.command<HistoryResponse>('history.list');
			sessions = response.sessions.map((entry) => coreSession(entry.session));
			attemptsBySession = groupAttempts(
				response.sessions.flatMap((entry) =>
					entry.attempts.map((attempt) => coreAttempt(attempt, entry.session.id))
				)
			);
		} catch (error) {
			loadError = error instanceof Error ? error.message : 'The local database could not be opened.';
		} finally {
			loading = false;
		}
	}

	async function restoreBackup(file: File): Promise<void> {
		if (restoring) return;
		restoring = true;
		try {
			const restored = await importLegacyJsonBackup(file);
			await hydrateLatestSession();
			toast(`Restored ${countLabel(restored.sessions, 'session')} and ${countLabel(restored.attempts, 'take')}`);
			await load();
		} catch (error) {
			toast(error instanceof Error ? error.message : 'Restore failed');
		} finally {
			restoring = false;
		}
	}

	onMount(load);

	/** The query as one non-global RegExp (literal text is escaped), or an error. */
	const matcher = $derived(compileMatcher(query, { regex, caseSensitive }));
	const isSearching = $derived(query.trim() !== '');

	const result = $derived.by((): { sessions: Session[]; error: string } => {
		const { re, error } = matcher;
		if (error) return { sessions: [], error };
		if (!re) return { sessions, error: '' };
		return {
			sessions: sessions.filter(
				(session) =>
					re.test(session.title) ||
					attemptsFor(session).some((attempt) => re.test(attempt.transcript))
			),
			error: ''
		};
	});

	/** "3 of 6 sessions" while a valid search is typed; nothing otherwise. */
	const searchCount = $derived(
		isSearching && !result.error ? `${result.sessions.length} of ${countLabel(sessions.length, 'session')}` : ''
	);

	/** Matching sessions in the chosen order, split into one group per calendar day. */
	const groups = $derived.by(() => {
		const direction = sortOrder === 'newest' ? -1 : 1;
		const ordered = [...result.sessions].sort(
			(a, b) => direction * (Date.parse(a.createdAt) - Date.parse(b.createdAt))
		);

		const days: { day: number; label: string; sessions: Session[] }[] = [];
		for (const session of ordered) {
			const day = startOfDay(session.createdAt);
			let group = days.at(-1);
			if (!group || group.day !== day) {
				group = { day, label: dayLabel(session.createdAt), sessions: [] };
				days.push(group);
			}
			group.sessions.push(session);
		}
		return days;
	});

	function attemptsFor(session: Session): Attempt[] {
		return attemptsBySession[session.id] ?? [];
	}

	/** "2 takes · 8:00 · Casual": how many takes, how long they ran in all, and the mode. */
	function entryMeta(session: Session): string {
		const takes = attemptsFor(session);
		const spokenSeconds = takes.reduce((sum, take) => sum + take.durationSec, 0);
		const modeName = PRACTICE_MODE_LABEL[session.mode] ?? PRACTICE_MODE_LABEL.casual;

		return [countLabel(takes.length, 'take'), formatClock(spokenSeconds), modeName].join(' · ');
	}

	function excerptFor(session: Session): MarkedText {
		const transcripts = attemptsFor(session).map((take) => take.transcript);
		return sessionExcerpt(transcripts, matcher.re);
	}

	function failed(action: string, error: unknown): void {
		toast(`${action} failed: ${error instanceof Error ? error.message : String(error)}`);
	}

	async function open(session: Session) {
		try {
			await openSession(session.id);
			await goto(pageHref('/'));
		} catch (error) {
			failed('Opening the session', error);
		}
	}

	async function exportTranscript(session: Session) {
		if (exportingSessionId) return;
		exportingSessionId = session.id;
		try {
			if (await exportSessionTranscript(session.id)) toast('Transcript exported');
		} catch (error) {
			failed('Exporting the transcript', error);
		} finally {
			exportingSessionId = null;
		}
	}

	/** The take whose recording is playing, if it is a recording (History's replay, or Practice's). */
	const playingRecordingId = $derived(
		$audioPlayer.playing && $audioPlayer.track?.kind === 'recording' ? $audioPlayer.track.attemptId : null
	);
	/** Takes History started playing: only those are stopped when the page goes. */
	const replayedHere = new Set<string>();

	function isReplaying(session: Session): boolean {
		return playingRecordingId !== null && attemptsFor(session).at(-1)?.id === playingRecordingId;
	}

	onDestroy(() => {
		if (playingRecordingId && replayedHere.has(playingRecordingId)) stopAudio();
	});

	async function replay(session: Session) {
		if (isReplaying(session)) {
			stopAudio();
			return;
		}
		const last = attemptsFor(session).at(-1);
		if (!last) {
			toast('No recording in this session');
			return;
		}
		try {
			replayedHere.add(last.id);
			await playStoredAudio(last.id);
		} catch (error) {
			failed('Playback', error);
		}
	}

	/*
	 * Rename and delete ask in the app's own dialogs. They used `window.prompt`
	 * and `window.confirm`, which the desktop app's WebKitGTK draws as plain
	 * GTK dialogs, unlike anything else in the app (2026-11-21).
	 */
	let renameOpen = $state(false);
	let renameTarget = $state<Session | null>(null);
	let renameValue = $state('');
	let deleteOpen = $state(false);
	let deleteTarget = $state<Session | null>(null);

	function rename(session: Session) {
		renameTarget = session;
		renameValue = session.title;
		renameOpen = true;
	}

	/** Selects the old name once the dialog's field has it, as a rename field in a file manager does. */
	function selectOnOpen(field: HTMLElement): void {
		if (!(field instanceof HTMLInputElement)) return;
		requestAnimationFrame(() => {
			field.focus();
			field.select();
		});
	}

	async function commitRename() {
		renameOpen = false;
		const session = renameTarget;
		const title = renameValue.trim();
		// An empty name or an unchanged one leaves the session as it is.
		if (!session || !title || title === session.title) return;
		try {
			const client = await getCoreClient();
			await client.command('history.rename', { sessionId: session.id, title });
			await load();
			toast('Session renamed');
		} catch (error) {
			failed('Rename', error);
		}
	}

	function remove(session: Session) {
		deleteTarget = session;
		deleteOpen = true;
	}

	async function confirmDelete() {
		deleteOpen = false;
		const session = deleteTarget;
		if (!session) return;
		try {
			const client = await getCoreClient();
			await client.command('history.delete', { sessionId: session.id });
			toast('Session deleted');
		} catch (error) {
			failed('Delete', error);
		}
		await load();
	}

	/** Play stays on the line; the rarer actions share one "…" menu, at every width. */
	function sessionMenuItems(session: Session): MenuItem[] {
		return [
			{
				value: 'export',
				label: 'Export transcript',
				before: sessionMenuIcon,
				disabled: exportingSessionId !== null
			},
			{ value: 'rename', label: 'Rename', before: sessionMenuIcon },
			{ value: 'delete', label: 'Delete', before: sessionMenuIcon, color: 'error' }
		];
	}

	function onSessionMenu(session: Session, item: MenuItem): void {
		if (item.value === 'export') void exportTranscript(session);
		else if (item.value === 'rename') rename(session);
		else if (item.value === 'delete') remove(session);
	}
</script>

<svelte:head><title>History · onspot</title></svelte:head>

<div class="flex h-full flex-col">
	<AppHeader title="History" />
	<div class="min-h-0 flex-1 overflow-y-auto">
		<div class="history-page">
			<!-- Search and sort only once there is something to search: an empty page has no tools. -->
			{#if sessions.length > 0}
				<div class="history-tools" role="search">
					<TextField
						class="history-search-field"
						placeholder="Search sessions"
						aria-label="Search sessions"
						bind:value={query}
						clearable
						clearLabel="Clear the search"
					>
						{#snippet before()}<Search class="search-icon size-4" />{/snippet}
						{#snippet after()}
							{#if searchCount}<span class="search-count meta" aria-hidden="true">{searchCount}</span>{/if}
						{/snippet}
					</TextField>

					<Menu items={sortItems} placement="bottom-end" onSelect={(item) => setSortOrder(item.value)}>
						{#snippet trigger(props)}<Button
							{...props}
							class="history-tool"
							aria-label={`Sort by date, ${sortOrder} first`}
							title="Sort"
						>
							{#snippet icon()}
								{#if sortOrder === 'newest'}<CalendarArrowDown class="size-4" />{:else}<CalendarArrowUp class="size-4" />{/if}
							{/snippet}
							<span class="tool-label">{sortOrder === 'newest' ? 'Newest' : 'Oldest'}</span>
						</Button>{/snippet}
					</Menu>

					<Menu items={optionItems} placement="bottom-end" onSelect={(item) => toggleOption(item.value)}>
						{#snippet trigger(props)}<Button
							{...props}
							class="history-tool {activeOptionNames.length > 0 ? 'is-selected' : ''}"
							aria-label={activeOptionNames.length > 0 ? `Search options: ${activeOptionNames.join(', ')}` : 'Search options'}
							title="Search options"
						>
							{#snippet icon()}
								{#if activeOptionNames.length === 0}
									<SlidersHorizontal class="size-4" />
								{:else}
									{#if regex}<Regex class="size-4" />{/if}
									{#if caseSensitive}<CaseSensitive class="size-4" />{/if}
								{/if}
							{/snippet}
							{#if activeOptionNames.length > 0}
								<span class="tool-label">{activeOptionNames.join(' · ')}</span>
							{/if}
						</Button>{/snippet}
					</Menu>
				</div>
				<p class="sr-only" aria-live="polite">{searchCount}</p>
			{/if}

			<NotebookSheet margin>
				{#if loading}
					<p class="sheet-text sheet-note">Loading…</p>
				{:else if loadError}
					<div class="sheet-text">
						<p class="sheet-heading">History could not be loaded</p>
						<p class="sheet-note">{loadError}</p>
						<div class="sheet-actions">
							<Button onclick={() => void load()}>Try again</Button>
						</div>
					</div>
				{:else if sessions.length === 0}
					<div class="sheet-text">
						<p class="sheet-heading">No sessions yet</p>
						<p class="sheet-note">
							Answer a prompt on <a class="ink-link" href={pageHref('/')}>Practice</a> and the session is filed here, by day.
						</p>
						<p class="sheet-note sheet-gap">Or restore sessions from a backup:</p>
						<div class="sheet-actions">
							<RestoreDatabaseButton label="Restore .sqlite backup" onrestored={() => load()} />
							<FileButton accept="application/json,.json" onpick={restoreBackup} disabled={restoring} loading={restoring}>
								{#snippet icon()}<Upload class="size-4" />{/snippet}
								{restoring ? 'Restoring…' : 'Restore .json backup'}
							</FileButton>
						</div>
					</div>
				{:else if result.error}
					<p class="sheet-text sheet-note is-error" role="alert">Not a valid regex: {regexProblem(result.error)}</p>
				{:else if result.sessions.length === 0}
					<p class="sheet-text sheet-note">
						Nothing matches “{query.trim()}”.
						<button type="button" class="ink-link" onclick={() => (query = '')}>Clear search</button>
					</p>
				{:else}
					{#each groups as group (group.day)}
						<section class="day" aria-labelledby={`day-${group.day}`}>
							<h2 id={`day-${group.day}`} class="day-label">{group.label}</h2>
							<ol class="entries">
								{#each group.sessions as session (session.id)}
									{@render entry(session)}
								{/each}
							</ol>
						</section>
					{/each}
				{/if}
			</NotebookSheet>
		</div>
	</div>
</div>

<!--
	One session on the index: its title opens it (the whole entry is the
	target), Play replays its latest recording, and "…" holds the rest.
-->
{#snippet entry(session: Session)}
	{@const title = markFirstMatch(session.title, matcher.re)}
	{@const excerpt = excerptFor(session)}
	{@const hasExcerpt = excerpt.before !== '' || excerpt.match !== ''}
	{@const excerptId = `excerpt-${session.id}`}
	<li class="entry">
		<button
			type="button"
			class="entry-open"
			aria-describedby={hasExcerpt ? excerptId : undefined}
			onclick={() => open(session)}
		>
			{@render marked(title)}
		</button>
		<span class="entry-time meta">{timeOfDay(session.createdAt)}</span>
		<span class="entry-meta meta">{entryMeta(session)}</span>
		<span class="entry-actions">
			<ToggleButton
				class="session-action"
				variant="text"
				bind:pressed={() => isReplaying(session), () => void replay(session)}
				aria-label={isReplaying(session) ? `Stop the recording of ${session.title}` : `Replay the last recording of ${session.title}`}
				title={isReplaying(session) ? 'Stop' : 'Replay the last recording'}
			>
				{#snippet icon()}
					{#if isReplaying(session)}<Square class="size-4" />{:else}<Play class="size-4" />{/if}
				{/snippet}
			</ToggleButton>
			<Menu items={sessionMenuItems(session)} placement="bottom-end" onSelect={(item) => onSessionMenu(session, item)}>
				{#snippet trigger(props)}<Button {...props} class="session-action" variant="text" aria-label={`More actions for ${session.title}`} title="More">
					{#snippet icon()}<Ellipsis class="size-4" />{/snippet}
				</Button>{/snippet}
			</Menu>
		</span>
		{#if hasExcerpt}
			<p id={excerptId} class="entry-excerpt" dir="auto">{@render marked(excerpt)}</p>
		{/if}
	</li>
{/snippet}

<!-- A title or an excerpt with the search's match struck through with a highlighter. -->
{#snippet marked(text: MarkedText)}{text.before}{#if text.match}<mark class="search-mark">{text.match}</mark>{/if}{text.after}{/snippet}

{#snippet menuCheck({ item }: { item: { value: unknown } })}
	<Check size={16} class="menu-check {isMenuRowChecked(item.value) ? '' : 'invisible'}" aria-hidden="true" />
{/snippet}

{#snippet optionIcon({ item }: { item: { value: unknown } })}
	{#if item.value === 'regex'}<Regex class="size-4" />{:else}<CaseSensitive class="size-4" />{/if}
{/snippet}

{#snippet sessionMenuIcon({ item }: { item: { value: unknown } })}
	{#if item.value === 'export'}<Download class="size-4" />{:else if item.value === 'rename'}<Pencil class="size-4" />{:else}<Trash2 class="size-4" />{/if}
{/snippet}

<ConfirmDialog
	bind:open={renameOpen}
	title="Rename session"
	confirmLabel="Rename"
	confirmDisabled={renameValue.trim() === ''}
	onconfirm={commitRename}
>
	<TextField bind:value={renameValue} aria-label="Session name" {@attach selectOnOpen} />
</ConfirmDialog>

<ConfirmDialog
	bind:open={deleteOpen}
	title="Delete this session?"
	description={`“${deleteTarget?.title ?? ''}” and all its takes, corrections and recordings will be removed. This cannot be undone.`}
	cancelLabel="Keep session"
	confirmLabel="Delete session"
	tone="destructive"
	onconfirm={confirmDelete}
/>

<style>
	/* One reading width for History and Insights' notes: an index, not a dashboard. */
	.history-page {
		max-width: 45rem;
		margin-inline: auto;
		padding: 1.5rem 1rem 3rem;
	}

	@media (min-width: 640px) {
		.history-page {
			padding: 2rem 2rem 4rem;
		}
	}

	/* The tools sit above the sheet, far enough that the tape on its top edge stays clear of them. */
	.history-tools {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		margin-bottom: 1.75rem;
	}

	.history-tools :global(.history-search-field) {
		flex: 1 1 auto;
		min-width: 0;
	}

	@media (min-width: 640px) {
		.history-tools :global(.history-search-field) {
			flex: 0 1 22rem;
			margin-right: auto;
		}
	}

	.history-tools :global(.search-icon) {
		color: var(--muted-foreground);
	}

	.search-count {
		white-space: nowrap;
		padding-inline: 0.25rem;
	}

	.history-tools :global(.ui-button.history-tool) {
		height: 2.25rem;
		min-width: 2.25rem;
		flex-shrink: 0;
		color: var(--foreground);
	}

	/* On a phone the keys are icons only; the menus say the rest. */
	@media (max-width: 639.98px) {
		.tool-label {
			display: none;
		}
	}

	/* Out-ranks the sheet's own note colour. */
	p.sheet-note.is-error {
		color: var(--error);
	}

	.sheet-gap {
		margin-top: var(--rule-gap);
	}


	/*
	 * A day: its name alone on a line in the margin, which also leaves a gap
	 * after the day before; then its sessions, each with its time in the margin.
	 */
	.day {
		display: grid;
		grid-template-columns: var(--sheet-margin) minmax(0, 1fr);
		column-gap: var(--sheet-margin-gap);
	}

	.day-label {
		grid-column: 1;
		padding-right: 0.75rem;
		color: var(--muted-foreground);
		font-size: 0.8125rem;
		font-weight: 500;
		line-height: var(--rule-gap);
		text-align: right;
		white-space: nowrap;
	}

	.entries {
		grid-column: 2;
		grid-row: 2;
	}

	/*
	 * A session: title, meta and keys on the first line, the start of its
	 * latest take on the second. The whole entry opens the session (the
	 * title's button stretches over it); the keys sit above that.
	 */
	.entry {
		position: relative;
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto auto;
		grid-template-areas:
			'title meta actions'
			'excerpt excerpt excerpt';
		column-gap: 0.75rem;
	}

	/* A faint band under the pointer, a little wider than the text; a finger has no hover to show. */
	.entry::before {
		content: '';
		position: absolute;
		inset: 0 -0.5rem;
		border-radius: 4px;
		pointer-events: none;
	}

	@media (hover: hover) {
		.entry:hover::before {
			background-color: color-mix(in srgb, var(--foreground) 4%, transparent);
		}
	}

	.entry-open {
		grid-area: title;
		min-width: 0;
		padding: 0;
		border: 0;
		background: none;
		color: var(--foreground);
		font-family: var(--font-serif);
		font-size: 1rem;
		font-weight: 500;
		line-height: var(--rule-gap);
		text-align: left;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
		cursor: pointer;
	}

	.entry-open::after {
		content: '';
		position: absolute;
		inset: 0 -0.5rem;
		border-radius: 4px;
	}

	/* The focus ring goes round the whole entry the button stands for, not round its title alone. */
	.entry-open:focus-visible {
		outline: none !important;
	}

	.entry-open:focus-visible::after {
		outline: 2px solid var(--ring);
		outline-offset: 2px;
	}

	/* The time, written in the margin beside its title, right against the red line. */
	.entry-time {
		position: absolute;
		top: 0;
		right: calc(100% + var(--sheet-margin-gap));
		width: var(--sheet-margin);
		padding-right: 0.75rem;
		line-height: var(--rule-gap);
		text-align: right;
	}

	.entry-meta {
		grid-area: meta;
		line-height: var(--rule-gap);
		white-space: nowrap;
	}

	.entry-actions {
		grid-area: actions;
		position: relative;
		z-index: 1;
		display: flex;
		align-items: center;
		gap: 0.125rem;
		height: var(--rule-gap);
	}

	.entry-actions :global(.ui-button.session-action) {
		width: 2rem;
		height: 2rem;
		padding: 0;
		color: var(--muted-foreground);
	}

	.entry-excerpt {
		grid-area: excerpt;
		color: var(--muted-foreground);
		font-family: var(--font-serif);
		font-size: 0.875rem;
		line-height: var(--rule-gap);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	/* A search match, struck through with a highlighter as the attempt card marks words (Transcript.svelte). */
	.search-mark {
		--highlighter-ink: rgb(255 230 0 / 0.5);
		padding-inline: 0.1em;
		margin-inline: -0.1em;
		border-radius: 2px;
		background: linear-gradient(transparent 12%, var(--highlighter-ink) 12% 88%, transparent 88%);
		color: inherit;
	}

	:global([data-theme='dark']) .search-mark {
		--highlighter-ink: rgb(250 204 21 / 0.3);
	}

	/*
	 * A phone has no room in the margin: the day takes its own line above its
	 * sessions, after a blank one, and a session gets the width it needs:
	 * title and keys, then time and meta, then two lines of its latest take.
	 */
	@media (max-width: 639.98px) {
		.day + .day {
			margin-top: var(--rule-gap);
		}

		.day-label {
			grid-column: 2;
			padding-right: 0;
			text-align: left;
		}

		.entry {
			grid-template-columns: auto minmax(0, 1fr) auto;
			grid-template-areas:
				'title title actions'
				'time meta meta'
				'excerpt excerpt excerpt';
			column-gap: 0;
		}

		.entry-time {
			grid-area: time;
			position: static;
			width: auto;
			padding-right: 0;
		}

		.entry-time::after {
			content: ' · ';
			white-space: pre;
		}

		.entry-actions {
			margin-left: 0.5rem;
		}

		.entry-excerpt {
			display: -webkit-box;
			-webkit-box-orient: vertical;
			-webkit-line-clamp: 2;
			line-clamp: 2;
			white-space: normal;
		}
	}
</style>
