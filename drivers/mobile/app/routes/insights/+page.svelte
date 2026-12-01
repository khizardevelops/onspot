<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * Insights: the teacher's notes on what keeps coming back. The totals are
	 * one quiet line of figures; the page itself is one ruled sheet of notes,
	 * each a recurring mistake with its tally and its latest correction in red
	 * pen. Opening a note lists every time it happened, in the learner's own
	 * sentence.
	 */
	import { pageHref } from '#lib/pages.js';
	import { formatClock } from '#lib/utils/clock.js';
	import { countLabel } from '#lib/utils/plural.js';
	import { dayLabel } from '#lib/utils/days.js';
	import { slipInContext } from '#lib/utils/slipInContext.js';
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import type { InsightsData, Occurrence, Pattern, Session } from '#lib/core-client/types.gen.js';
	import { openSession } from '#lib/stores/practice.js';
	import { toast } from '#lib/stores/toast.js';
	import { getCoreClient } from '#lib/core-client/client.js';
	import Button from '#lib/components/ui/Button.svelte';
	import { ArrowUpRight, ChevronRight } from '@lucide/svelte';
	import AppHeader from '#lib/components/AppHeader.svelte';
	import NotebookSheet from '#lib/components/NotebookSheet.svelte';
	import { closeOnBack } from '#lib/platform/backButton.svelte.js';

	/** Lower is more severe. */
	const SEVERITY_RANK: Record<string, number> = { error: 0, warning: 1, suggestion: 2 };

	/** A group of notes longer than this is split into two columns on a wide screen. */
	const ONE_COLUMN_MAX_NOTES = 3;

	/** The habits an exam marks down, by the category the core files them under. */
	const HABIT_CATEGORY_NAME: Record<string, string> = {
		register: 'Register',
		filler: 'Filler'
	};

	let data = $state<InsightsData | null>(null);
	let loading = $state(true);
	let loadError = $state('');
	let selectedKey = $state<string | null>(null);
	let scroller = $state<HTMLElement | null>(null);
	/** Each take's 1-based position inside its session, by take id. */
	let attemptIndex = $state<Record<string, number>>({});

	const selected = $derived(data?.patterns.find((pattern) => pattern.key === selectedKey) ?? null);

	/** The open pattern's occurrences, one group per session, newest first as the core sorts them. */
	const groups = $derived.by(() => {
		if (!selected) return [];
		const bySession = new Map<string, { session: Session | null; occurrences: Occurrence[] }>();
		for (const occurrence of selected.occurrences) {
			const key = occurrence.session?.id ?? 'unknown';
			let group = bySession.get(key);
			if (!group) {
				group = { session: occurrence.session, occurrences: [] };
				bySession.set(key, group);
			}
			group.occurrences.push(occurrence);
		}
		return [...bySession.values()];
	});

	async function load(): Promise<void> {
		loading = true;
		loadError = '';
		try {
			const client = await getCoreClient();
			const response = await client.command<{ data: InsightsData; takeNumbers: Record<string, number> }>(
				'insights.build'
			);
			data = response.data;
			attemptIndex = response.takeNumbers;
		} catch (error) {
			loadError = error instanceof Error ? error.message : 'The local database could not be opened.';
		} finally {
			loading = false;
		}
	}

	onMount(load);

	/** Opening or leaving a pattern starts at the top, not at the old scroll offset. */
	function select(key: string | null): void {
		selectedKey = key;
		scroller?.scrollTo({ top: 0 });
	}

	// Back (Android's, or the header's) leaves an open pattern for the list before it leaves the page.
	closeOnBack(() => selected !== null, () => select(null));

	async function open(sessionId: string) {
		try {
			await openSession(sessionId);
			await goto(pageHref('/'));
		} catch (error) {
			toast(`Opening the session failed: ${error instanceof Error ? error.message : String(error)}`);
		}
	}

	const hasSessions = $derived(Number(data?.totals.sessions ?? 0) > 0);

	/**
	 * The totals as one line: sessions, time spoken, words, then the
	 * corrections split as the core counts them (errors, warnings, and
	 * suggestions when there are any).
	 */
	const summary = $derived.by((): string[] => {
		if (!data) return [];
		const { totals } = data;
		const figures = [
			countLabel(totals.sessions, 'session'),
			`${formatClock(totals.speakingSeconds)} spoken`,
			countLabel(totals.words, 'word'),
			countLabel(totals.errors, 'error'),
			countLabel(totals.warnings, 'warning')
		];
		if (Number(totals.suggestions) > 0) figures.push(countLabel(totals.suggestions, 'suggestion'));
		return figures;
	});

	// Two groups, no pattern twice: register and filler habits the exam marks
	// down, then grammar, worst first ("error" before "warning"), then most frequent.
	const habitPatterns = $derived((data?.patterns ?? []).filter((pattern) => pattern.category !== 'grammar'));
	const grammarPatterns = $derived(
		(data?.patterns ?? [])
			.filter((pattern) => pattern.category === 'grammar')
			.sort((a, b) => {
				const rank = (SEVERITY_RANK[a.severity] ?? 9) - (SEVERITY_RANK[b.severity] ?? 9);
				if (rank !== 0) return rank;
				return Number(b.count) - Number(a.count);
			})
	);

	function habitName(pattern: Pattern): string {
		return HABIT_CATEGORY_NAME[pattern.category] ?? pattern.category;
	}

	/** "Take 2", or nothing when the take's place in its session is unknown. */
	function takeLabel(occurrence: Occurrence): string {
		const takeNumber = attemptIndex[occurrence.attempt.id];
		return takeNumber ? `Take ${takeNumber}` : '';
	}
</script>

<svelte:head><title>Insights · onspot</title></svelte:head>

<div class="flex h-full flex-col">
	<AppHeader title="Insights" />
	<div class="min-h-0 flex-1 overflow-y-auto" bind:this={scroller}>
		<div class="insights-page" class:is-reading={selected !== null}>
			{#if loading}
				<NotebookSheet>
					<p class="sheet-note">Loading…</p>
				</NotebookSheet>
			{:else if loadError}
				<NotebookSheet>
					<p class="sheet-heading">Insights could not be loaded</p>
					<p class="sheet-note">{loadError}</p>
					<div class="sheet-actions">
						<Button onclick={() => void load()}>Try again</Button>
					</div>
				</NotebookSheet>
			{:else if selected}
				{@render patternDetail(selected)}
			{:else if data}
				{#if hasSessions}
					<p class="summary meta">
						<span class="summary-line">
							{#each summary as figure}<span class="summary-figure">{figure}</span>{/each}
						</span>
					</p>
				{/if}

				<NotebookSheet>
					{#if data.patterns.length === 0}
						<p class="sheet-heading">No patterns yet</p>
						<p class="sheet-note">
							{#if hasSessions}
								Corrections from your takes collect here, grouped by what went wrong.
							{:else}
								Answer a prompt on <a class="ink-link" href={pageHref('/')}>Practice</a>; its corrections collect here, grouped by what went wrong.
							{/if}
						</p>
					{:else}
						<div class="pattern-groups">
							<section aria-labelledby="habits-heading">
								<h2 id="habits-heading" class="notes-heading">Register and fillers</h2>
								{#if habitPatterns.length === 0}
									<p class="sheet-note">No register or filler habits yet</p>
								{:else}
									<ul class="notes" class:is-split={habitPatterns.length > ONE_COLUMN_MAX_NOTES}>
										{#each habitPatterns as pattern (pattern.key)}
											{@render patternNote(pattern, habitName(pattern))}
										{/each}
									</ul>
								{/if}
							</section>

							<section aria-labelledby="grammar-heading">
								<h2 id="grammar-heading" class="notes-heading">Grammar</h2>
								{#if grammarPatterns.length === 0}
									<p class="sheet-note">No grammar patterns yet</p>
								{:else}
									<ul class="notes" class:is-split={grammarPatterns.length > ONE_COLUMN_MAX_NOTES}>
										{#each grammarPatterns as pattern (pattern.key)}
											{@render patternNote(pattern, '')}
										{/each}
									</ul>
								{/if}
							</section>
						</div>
					{/if}
				</NotebookSheet>
			{/if}
		</div>
	</div>
</div>

<!--
	A correction in red pen, as the attempt card marks one: what was said
	struck through, then the fix. Either may be missing (a word to add, a word
	to drop).
-->
{#snippet redPen(said: string, fix: string)}{#if said.trim()}<s class="said">{said}</s>{/if}{#if said.trim() && fix.trim()}{' '}{/if}{#if fix.trim()}<span class="fix">{fix}</span>{/if}{/snippet}

<!--
	One note: how many times, the mistake, and the latest time it was
	corrected. Every note is two ruled lines, so the two columns keep step.
-->
{#snippet patternNote(pattern: Pattern, category: string)}
	{@const latest = pattern.occurrences[0]?.correction}
	<li class="note">
		<button
			type="button"
			class="note-open"
			title={pattern.label}
			aria-label={`${pattern.label}, ${countLabel(pattern.count, 'time')}`}
			onclick={() => select(pattern.key)}
		>
			<span class="note-count meta">{Number(pattern.count)}×</span>
			<span class="note-label">{pattern.label}</span>
			{#if category}<span class="note-category">{category}</span>{/if}
			<ChevronRight class="note-chevron" aria-hidden="true" />
			{#if latest}
				<span class="note-correction" dir="auto">{@render redPen(latest.original, latest.replacement)}</span>
			{/if}
		</button>
	</li>
{/snippet}

<!-- Every time one pattern happened, by session, each in the sentence the learner said. -->
{#snippet patternDetail(pattern: Pattern)}
	{@const category = pattern.category === 'grammar' ? '' : habitName(pattern)}
	<NotebookSheet margin>
		<div class="sheet-text">
			<h2 class="detail-title">{pattern.label}</h2>
			<p class="meta detail-meta">
				{countLabel(pattern.count, 'occurrence')} across {countLabel(pattern.sessionIds.length, 'session')}{category ? ` · ${category}` : ''}
			</p>
		</div>

		{#each groups as group (group.session?.id ?? 'unknown')}
			<section class="detail-session">
				{#if group.session}
					{@const session = group.session}
					<p class="session-day">{dayLabel(session.createdAt)}</p>
					<h3 class="session-heading">
						<button type="button" class="session-link" title="Open this session" onclick={() => open(session.id)}>
							<span class="session-title">{session.title}</span>
							<ArrowUpRight class="session-link-icon" aria-hidden="true" />
						</button>
					</h3>
				{:else}
					<h3 class="session-heading is-deleted">Deleted session</h3>
				{/if}

				<ol class="occurrences">
					{#each group.occurrences as occurrence (occurrence.correction.id)}
						{@const correction = occurrence.correction}
						{@const context = slipInContext(occurrence.attempt.transcript, correction)}
						{@const take = takeLabel(occurrence)}
						<li class="occurrence">
							{#if take}<span class="take-label meta">{take}</span>{/if}
							<p class="said-sentence" dir="auto">
								{#if context}{context.before}{@render redPen(context.said, correction.replacement)}{context.after}{:else}{@render redPen(correction.original, correction.replacement)}{/if}
							</p>
							{#if correction.explanation}
								<p class="explanation">{correction.explanation}</p>
							{/if}
						</li>
					{/each}
				</ol>
			</section>
		{/each}
	</NotebookSheet>
{/snippet}

<style>
	/* The notes take two columns on a wide screen; one pattern's story is read at History's width. */
	.insights-page {
		max-width: 60rem;
		margin-inline: auto;
		padding: 1.5rem 1rem 3rem;
	}

	.insights-page.is-reading {
		max-width: 45rem;
	}

	@media (min-width: 640px) {
		.insights-page {
			padding: 2rem 2rem 4rem;
		}
	}

	/* The totals: one quiet line of figures, set far enough above the sheet to clear its tape. */
	.summary {
		margin: 0 0 1.75rem;
		padding-inline: 0.25rem;
		overflow: hidden;
	}

	/*
	 * Each figure carries the dot before it. The line starts one dot to the
	 * left, out of view, so a line that wraps never begins with a dot.
	 */
	.summary-line {
		--separator-width: 1.25rem;
		display: flex;
		flex-wrap: wrap;
		row-gap: 0.25rem;
		margin-left: calc(-1 * var(--separator-width));
	}

	.summary-figure {
		white-space: nowrap;
	}

	.summary-figure::before {
		content: '·';
		display: inline-block;
		width: var(--separator-width);
		text-align: center;
	}


	/*
	 * Each group reads on its own, in order: its heading across the sheet,
	 * then its notes. On a wide screen a longer group is balanced into two
	 * columns (7 notes go 4 and 3), so neither column ends in an empty corner
	 * and a heading always stands over its own notes; a note never splits.
	 */
	@media (min-width: 900px) {
		.notes.is-split {
			column-count: 2;
			column-gap: 3rem;
		}
	}

	.pattern-groups section + section {
		margin-top: var(--rule-gap);
	}

	.notes-heading {
		color: var(--muted-foreground);
		font-size: 0.8125rem;
		font-weight: 500;
		line-height: var(--rule-gap);
	}

	.note {
		break-inside: avoid;
	}

	/*
	 * A note, two ruled lines: the tally in the margin, the mistake, its
	 * category for the exam habits, then its latest correction in red pen.
	 */
	.note-open {
		display: grid;
		grid-template-columns: 2rem minmax(0, 1fr) auto auto;
		grid-template-areas:
			'count label category chevron'
			'. correction correction correction';
		column-gap: 0.5rem;
		align-items: start;
		width: 100%;
		margin-inline: -0.5rem;
		padding: 0 0.5rem;
		box-sizing: content-box;
		border: 0;
		border-radius: 4px;
		background: none;
		color: var(--foreground);
		text-align: left;
		cursor: pointer;
	}

	/* A faint band under the pointer; a finger has no hover to show. */
	@media (hover: hover) {
		.note-open:hover {
			background-color: color-mix(in srgb, var(--foreground) 4%, transparent);
		}
	}

	.note-count {
		grid-area: count;
		line-height: var(--rule-gap);
		text-align: right;
	}

	.note-label {
		grid-area: label;
		font-family: var(--font-serif);
		font-size: 0.9375rem;
		font-weight: 500;
		line-height: var(--rule-gap);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.note-category {
		grid-area: category;
		color: var(--muted-foreground);
		font-size: 0.75rem;
		line-height: var(--rule-gap);
	}

	/* Centred on the first line, beside the label. */
	.note-open :global(.note-chevron) {
		grid-area: chevron;
		width: 0.875rem;
		height: 0.875rem;
		margin-top: calc((var(--rule-gap) - 0.875rem) / 2);
		color: var(--muted-foreground);
	}

	.note-correction {
		grid-area: correction;
		font-family: var(--font-serif);
		font-size: 0.9375rem;
		line-height: var(--rule-gap);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	/*
	 * The attempt card's red pen (Transcript.svelte), copied as that card is
	 * not to change: what was said struck through, small and quiet; the fix
	 * in bold with a green band and underline, in the text's own ink.
	 */
	.said {
		color: color-mix(in srgb, var(--error) 80%, var(--muted-foreground));
		font-size: 0.88em;
		text-decoration: line-through;
		text-decoration-color: var(--error);
		text-decoration-thickness: 1.5px;
	}

	.fix {
		background-color: color-mix(in srgb, var(--good) 15%, transparent);
		font-weight: 600;
		text-decoration: underline solid var(--good) 1.5px;
		text-underline-offset: 3px;
	}

	/* One pattern, opened: its name and how often, then every time it happened. */
	.detail-title {
		font-family: var(--font-serif);
		font-size: 1.25rem;
		font-weight: 500;
		line-height: var(--rule-gap);
		text-wrap: balance;
	}

	.detail-meta {
		line-height: var(--rule-gap);
	}

	/* A session: its day in the margin beside its title, a blank line before it. */
	.detail-session {
		display: grid;
		grid-template-columns: var(--sheet-margin) minmax(0, 1fr);
		column-gap: var(--sheet-margin-gap);
		margin-top: var(--rule-gap);
	}

	.session-day {
		grid-column: 1;
		grid-row: 1;
		padding-right: 0.75rem;
		color: var(--muted-foreground);
		font-size: 0.8125rem;
		font-weight: 500;
		line-height: var(--rule-gap);
		text-align: right;
		white-space: nowrap;
	}

	.session-heading {
		grid-column: 2;
		grid-row: 1;
		min-width: 0;
		font-size: 0.9375rem;
		line-height: var(--rule-gap);
	}

	.session-heading.is-deleted {
		color: var(--muted-foreground);
		font-family: var(--font-serif);
		font-weight: 500;
	}

	/* A session title is a link to it: ink, underlined in pencil, with an arrow out. */
	.session-link {
		display: inline-flex;
		align-items: center;
		gap: 0.25rem;
		max-width: 100%;
		padding: 0;
		border: 0;
		background: none;
		color: var(--foreground);
		font-family: var(--font-serif);
		font-size: 0.9375rem;
		font-weight: 500;
		line-height: var(--rule-gap);
		cursor: pointer;
	}

	.session-title {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		text-decoration: underline;
		text-decoration-color: var(--muted-foreground);
		text-decoration-thickness: 1px;
		text-underline-offset: 3px;
	}

	.session-link:hover .session-title {
		text-decoration-color: var(--foreground);
	}

	.session-link :global(.session-link-icon) {
		flex-shrink: 0;
		width: 0.875rem;
		height: 0.875rem;
		color: var(--muted-foreground);
	}

	.occurrences {
		grid-column: 2;
		grid-row: 2;
	}

	/* An occurrence: the take's number in the margin, the sentence as said, then why. */
	.occurrence {
		position: relative;
	}

	.take-label {
		position: absolute;
		top: 0;
		right: calc(100% + var(--sheet-margin-gap));
		width: var(--sheet-margin);
		padding-right: 0.75rem;
		line-height: var(--rule-gap);
		text-align: right;
		white-space: nowrap;
	}

	.said-sentence {
		font-family: var(--font-serif);
		font-size: 0.9375rem;
		line-height: var(--rule-gap);
	}

	.explanation {
		color: var(--muted-foreground);
		font-size: 0.875rem;
		line-height: var(--rule-gap);
		text-wrap: pretty;
	}

	/* A phone: labels wrap (one column, nothing to keep in step with), and the margin's notes take their own lines. */
	@media (max-width: 639.98px) {
		.note-label {
			white-space: normal;
		}

		.session-day {
			grid-column: 2;
			text-align: left;
			padding-right: 0;
		}

		.session-heading {
			grid-row: 2;
		}

		.occurrences {
			grid-row: 3;
		}

		.take-label {
			display: block;
			position: static;
			width: auto;
			padding-right: 0;
			text-align: left;
		}
	}
</style>
