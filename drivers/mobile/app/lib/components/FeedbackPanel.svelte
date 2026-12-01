<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * Feedback for the selected take, as a page of a notebook: a pinned sheet of
	 * card stock at the top holds the filters, each correction is a card taped in
	 * below it, and the session's stats slide up from the bottom when asked for.
	 * Closed, the panel slides away (it stays rendered, inert, so it can slide
	 * out whole) and the Practice page's bookmark ribbon opens it again (on
	 * phones, a button in the top bar).
	 *
	 * Where the page caps its width (`--feedback-max-width`, desktop Practice),
	 * the panel reports how narrow it can be without its toolbar or cards laying
	 * out differently (`contentWidth`), so the page can give the takes the rest.
	 *
	 * Below desktop the panel is a sheet from the bottom of the screen, and on
	 * touch screens it is swiped like one: down from its grip or toolbar (or from
	 * the list once it is scrolled to the top) to close it, down on the stats to
	 * put them away, and sideways across the cards for the next or previous
	 * severity filter. On phones the Practice page also pulls it up from the
	 * bar (it binds `shell` for that).
	 *
	 * The session stats are a sheet over the bottom of the list that a tap
	 * anywhere else in the panel puts away, or, pinned, part of the panel that
	 * stays open (see `stores/statsPin.svelte.ts`).
	 */
	import { formatClock } from '#lib/utils/clock.js';
	import { SHEET_LAYOUT_QUERY, SIDEBAR_LAYOUT_QUERY } from '#lib/practice/layout.js';
	import { SwipeToDismiss } from '#lib/gestures/swipeToDismiss.js';
	import { SwipeBetweenTabs, type TabStep } from '#lib/gestures/swipeBetweenTabs.js';
	import { closeOnBack } from '#lib/platform/backButton.svelte.js';
	import { setStatsPinned, statsPin } from '#lib/stores/statsPin.svelte.js';
	import { untrack } from 'svelte';
	import { fade } from 'svelte/transition';
	import { MediaQuery } from 'svelte/reactivity';
	import type { Correction, CorrectionSeverity } from '#lib/adapters/db/index.js';
	import type { AttemptView } from '#lib/stores/practice.js';
	import { speakText } from '#lib/stores/practice.js';
	import { practiceSession } from '#lib/stores/practiceSession.js';
	import { isDeletion, isInsertion } from '#lib/utils/corrections.js';
	import { parseExplanation } from '#lib/adapters/llm/index.js';
	import { directionForText } from '#lib/utils/words.js';
	import { narrowestWidthKeepingLayout } from '#lib/utils/narrowestWidth.js';
	import Button from '#lib/components/ui/Button.svelte';
	import ToggleButton from '#lib/components/ui/ToggleButton.svelte';
	import Collapsible from '#lib/components/ui/Collapsible.svelte';
	import Tabs, { type TabItem } from '#lib/components/ui/Tabs.svelte';
	import Menu, { type MenuItem } from '#lib/components/ui/Menu.svelte';
	import {
		ArrowRight,
		ChartNoAxesColumn,
		Check,
		ChevronDown,
		CircleX,
		Lightbulb,
		List,
		ListFilter,
		PanelRightClose,
		Pin,
		TriangleAlert,
		Volume2
	} from '@lucide/svelte';

	type Severity = 'error' | 'warning' | 'suggestion';
	type Category = 'grammar' | 'register' | 'filler' | 'style';
	type Filter = 'all' | Severity | Category;

	interface SessionStats {
		attempts: number;
		words: number;
		time: number;
		errors: number;
	}

	interface Props {
		attempt: AttemptView | null;
		open?: boolean;
		activeCorrectionId?: string | null;
		stats: SessionStats;
		onSelectCorrection?: (attemptId: string, correctionId: string) => void;
		/**
		 * The narrowest width in px at which the toolbar and the cards showing lay
		 * out as they do at the page's maximum width; null where the page sets no
		 * maximum (phones and tablets, where the panel spans the window).
		 */
		contentWidth?: number | null;
		/** How far a swipe has taken the sheet towards closing, 0 to 1, so the page can fade what is behind it. */
		onSwipeProgress?: (progress: number) => void;
		/** The panel's own element (the sheet on phones), for the page's pull-up from its bar. */
		shell?: HTMLElement;
	}

	let {
		attempt,
		open = $bindable(true),
		activeCorrectionId = null,
		stats,
		onSelectCorrection,
		contentWidth = $bindable(null),
		onSwipeProgress,
		shell = $bindable()
	}: Props = $props();
	let filter = $state<Filter>('all');
	let expandedId = $state<string | null>(null);
	let knownAttemptId = $state<string | null>(null);
	/** Pinned stats are open from the start. */
	let statsOpen = $state(statsPin.pinned);

	const CATEGORIES: Category[] = ['grammar', 'register', 'filler', 'style'];

	const CATEGORY_LABEL: Record<string, string> = {
		grammar: 'Grammar',
		register: 'Register',
		filler: 'Fillers',
		style: 'Style'
	};

	const SEVERITY_LABEL: Record<CorrectionSeverity, string> = {
		error: 'Error',
		warning: 'Warning',
		suggestion: 'Suggestion'
	};

	/** A correction line reads in the direction of its own text, so "said → say" runs the right way. */
	function correctionLineDirection(correction: Correction): 'ltr' | 'rtl' {
		return directionForText(correction.original) === 'rtl' ? 'rtl' : 'ltr';
	}

	/** What the header says is showing. */
	const FILTER_LABEL: Record<Filter, string> = {
		all: 'All feedback',
		error: 'Errors',
		warning: 'Warnings',
		suggestion: 'Suggestions',
		grammar: 'Grammar',
		register: 'Register',
		filler: 'Fillers',
		style: 'Style'
	};

	/** The icon-only filter track; the name of the one pressed shows beside it. */
	const SEVERITY_FILTERS = [
		{ id: 'all', label: 'All feedback', icon: List },
		{ id: 'error', label: 'Errors', icon: CircleX },
		{ id: 'warning', label: 'Warnings', icon: TriangleAlert },
		{ id: 'suggestion', label: 'Suggestions', icon: Lightbulb }
	] as const;

	type SeverityFilter = (typeof SEVERITY_FILTERS)[number]['id'];

	function isSeverityFilter(value: Filter): value is SeverityFilter {
		return SEVERITY_FILTERS.some((option) => option.id === value);
	}

	const EXAM_BADGE: Record<string, string> = {
		'strictly-avoid': 'Avoid in exam',
		avoid: 'Avoid in exam',
		'use-sparingly': 'Use sparingly',
		allowed: 'Allowed'
	};

	const counts = $derived.by(() => {
		const list = attempt?.corrections ?? [];
		return {
			all: list.length,
			error: list.filter((item) => item.severity === 'error').length,
			warning: list.filter((item) => item.severity === 'warning').length,
			suggestion: list.filter((item) => item.severity === 'suggestion').length
		};
	});

	/** The severity filter's tabs: an icon with its count, named in words for screen readers; an empty one is quieter. */
	const severityTabs = $derived<TabItem[]>(
		SEVERITY_FILTERS.map((option) => ({
			value: option.id,
			label: option.label,
			ariaLabel: `${option.label}: ${counts[option.id]}`,
			title: option.label,
			attributes: { 'data-severity': option.id, 'data-empty': counts[option.id] === 0 ? '' : undefined }
		}))
	);

	const categoryCounts = $derived.by(() => {
		const list = attempt?.corrections ?? [];
		return Object.fromEntries(
			CATEGORIES.map((category) => [category, list.filter((item) => item.category === category).length])
		) as Record<Category, number>;
	});

	const corrections = $derived.by(() => {
		const list = [...(attempt?.corrections ?? [])].sort((a, b) => a.sortOrder - b.sortOrder);
		if (filter === 'all') return list;
		if (filter === 'error' || filter === 'warning' || filter === 'suggestion') {
			return list.filter((item) => item.severity === filter);
		}
		return list.filter((item) => item.category === filter);
	});

	/** The session's figures, in the order the stats sheet lists them; errors are status-coloured once there are any. */
	const STATS = $derived([
		{ label: 'Takes', value: stats.attempts.toLocaleString('en') },
		{ label: 'Words', value: stats.words.toLocaleString('en') },
		{ label: 'Time', value: formatClock(stats.time) },
		{ label: 'Errors', value: stats.errors.toLocaleString('en'), alert: stats.errors > 0 }
	]);

	$effect(() => {
		if (attempt?.id !== knownAttemptId) {
			knownAttemptId = attempt?.id ?? null;
			filter = 'all';
			expandedId = null;
		}
	});

	$effect(() => {
		const id = activeCorrectionId;
		if (!id || !attempt?.corrections.some((item) => item.id === id)) return;
		expandedId = id;
		// A filter that hides the correction clicked in the transcript would make the click look broken.
		if (!untrack(() => corrections).some((item) => item.id === id)) filter = 'all';
		// Bring it into view once the panel has rendered (it may have just opened).
		requestAnimationFrame(() =>
			document
				.querySelector(`[data-correction-id="${CSS.escape(id)}"]`)
				?.scrollIntoView({ block: 'nearest', behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' })
		);
	});

	/*
	 * Sizing to the content. The page caps the panel at `--feedback-max-width`;
	 * the panel works out how much of that its toolbar and cards actually use.
	 * Elements marked `data-keep-layout` must lay out exactly as they do at the
	 * full width (see narrowestWidth.ts). Expanded details are prose that
	 * reflows freely, so they are not marked: opening one never resizes the panel.
	 */
	const MAX_WIDTH_PROPERTY = '--feedback-max-width';
	/** A narrower panel is only worth a resize when it frees this much room; growing is never held back. */
	const MIN_WORTHWHILE_SHRINK_PX = 12;

	let list = $state<HTMLElement>();

	/*
	 * Only the desktop sidebar takes the narrowest width that keeps its layout;
	 * below it the panel is a full-width sheet. Watching its content there cost
	 * a style read on every change for nothing (every card of a filter swap).
	 */
	const sidebarLayout = new MediaQuery(SIDEBAR_LAYOUT_QUERY);

	$effect(() => {
		if (!shell || !list || !sidebarLayout.current) return;
		const panel = shell;
		const scroller = list;
		let frame = 0;

		// Changes come in bursts (a filter swaps the label and several cards): measure once per frame.
		const scheduleMeasure = (): void => {
			if (frame) return;
			frame = requestAnimationFrame(() => {
				frame = 0;
				contentWidth = measureContentWidth(panel, scroller);
			});
		};

		// Cards in or out, the filter's name, a translation arriving. Trial widths
		// are style changes, which this does not watch, so measuring never re-triggers it.
		const contentObserver = new MutationObserver(scheduleMeasure);
		contentObserver.observe(panel, { childList: true, subtree: true, characterData: true });
		// The maximum follows the window, and text changes width when a web font arrives.
		window.addEventListener('resize', scheduleMeasure);
		document.fonts.addEventListener('loadingdone', scheduleMeasure);
		scheduleMeasure();

		return () => {
			cancelAnimationFrame(frame);
			contentObserver.disconnect();
			window.removeEventListener('resize', scheduleMeasure);
			document.fonts.removeEventListener('loadingdone', scheduleMeasure);
		};
	});

	/**
	 * How narrow the panel should be now: the narrowest width that keeps the
	 * layout, made a little sticky so that small changes do not set it sliding.
	 *
	 * @param panel The panel itself, laid out at trial widths.
	 * @param scroller The card list, whose scroll position must survive the trials.
	 * @returns A width in px, or null when the page does not cap the panel's width.
	 */
	function measureContentWidth(panel: HTMLElement, scroller: HTMLElement): number | null {
		const pageCapsWidth = getComputedStyle(panel).getPropertyValue(MAX_WIDTH_PROPERTY) !== '';
		if (!pageCapsWidth) return null;

		// No take selected: Practice is still loading the saved session, or a new
		// one has just begun. Keep the width, so the panel does not slide in for
		// the placeholder and back out a moment later; the next take decides.
		if (!attempt) return contentWidth;

		// A card still fading out after a filter change is leaving; it no longer counts.
		const showingIds = new Set(corrections.map((correction) => correction.id));
		const isStaying = (element: HTMLElement): boolean => {
			const card = element.closest<HTMLElement>('[data-correction-id]');
			return !card || showingIds.has(card.dataset.correctionId ?? '');
		};
		const watched = [...panel.querySelectorAll<HTMLElement>('[data-keep-layout]')].filter(isStaying);

		const neededWidth = narrowestWidthKeepingLayout({
			box: panel,
			maxWidth: `var(${MAX_WIDTH_PROPERTY})`,
			watched,
			scrollers: [scroller]
		});

		if (contentWidth === null) return neededWidth;
		const mustGrow = neededWidth > contentWidth;
		const shrinkIsWorthwhile = contentWidth - neededWidth >= MIN_WORTHWHILE_SHRINK_PX;
		return mustGrow || shrinkIsWorthwhile ? neededWidth : contentWidth;
	}

	/*
	 * Swipes (touch screens). The panel is a sheet below desktop, in step with
	 * the Practice page's layout; on desktop it is a sidebar with its own close
	 * button and bookmark.
	 */

	let statsSheet = $state<HTMLElement>();

	$effect(() => {
		if (!shell) return;
		const sheetSwipe = new SwipeToDismiss({
			direction: 'down',
			surface: () => shell,
			scroller: () => list,
			enabled: () => open && matchMedia(SHEET_LAYOUT_QUERY).matches,
			onDismiss: () => (open = false),
			onProgress: (progress) => onSwipeProgress?.(progress)
		});
		return sheetSwipe.listen(shell);
	});

	$effect(() => {
		if (!statsSheet) return;
		const statsSwipe = new SwipeToDismiss({
			direction: 'down',
			surface: () => statsSheet,
			enabled: () => statsOpen,
			onDismiss: () => (statsOpen = false)
		});
		return statsSwipe.listen(statsSheet);
	});

	$effect(() => {
		if (!list) return;
		const filterSwipe = new SwipeBetweenTabs(stepSeverityFilter, () => (attempt?.corrections.length ?? 0) > 0);
		return filterSwipe.listen(list);
	});

	/** The next or previous severity filter; from a by-type filter, back to all feedback. */
	function stepSeverityFilter(step: TabStep): void {
		const index = SEVERITY_FILTERS.findIndex((option) => option.id === filter);
		if (index === -1) {
			filter = 'all';
			return;
		}
		const next = SEVERITY_FILTERS[index + step];
		if (next) filter = next.id;
	}

	// Android Back puts the stats away before it closes the panel.
	closeOnBack(() => statsOpen, () => (statsOpen = false));

	/**
	 * A tap anywhere else in the panel puts unpinned stats away. On the cards
	 * it does only that (it would otherwise also open a card the stats were
	 * hiding half of); the toolbar's controls still do what they say.
	 */
	function putStatsAwayOnTap(event: MouseEvent): void {
		if (!statsOpen || statsPin.pinned || !(event.target instanceof Element)) return;
		const target = event.target;
		if (statsSheet?.contains(target) || target.closest('[aria-controls="session-stats"]')) return;

		statsOpen = false;
		if (list?.contains(target)) {
			event.preventDefault();
			event.stopPropagation();
		}
	}

	function toggleStatsPin(): void {
		setStatsPinned(!statsPin.pinned);
		if (statsPin.pinned) statsOpen = true;
	}

	/** The header's name opens the filter by type (grammar, register, …). */
	const filterItems = $derived<MenuItem[]>([
		{
			value: 'all',
			label: 'All feedback',
			after: filterCount,
			divider: { bottom: true },
			type: 'radio',
			checked: filter === 'all'
		},
		{
			value: 'type',
			label: 'Feedback type',
			section: true,
			items: CATEGORIES.map((category) => ({
				value: category,
				label: CATEGORY_LABEL[category],
				after: filterCount,
				type: 'radio' as const,
				checked: filter === category
			}))
		}
	]);

	function onFilterSelect(item: MenuItem): void {
		filter = item.value as Filter;
	}

	function select(correction: Correction, open = true): void {
		if (!attempt) return;
		expandedId = open ? correction.id : null;
		onSelectCorrection?.(attempt.id, correction.id);
	}

	/** A sample session (Settings → Text size's live preview) plays nothing. */
	const live = practiceSession().live;

	/** "Hear it": reads the correction aloud. */
	function hear(text: string): void {
		if (live) void speakText(text);
	}

</script>

{#snippet severityTab(tab: TabItem)}
	{@const option = SEVERITY_FILTERS.find((candidate) => candidate.id === tab.value) ?? SEVERITY_FILTERS[0]}
	<span class="filter-segment" aria-hidden="true">
		<option.icon size={14} />
		<span class="filter-count">{counts[option.id]}</span>
	</span>
{/snippet}

{#snippet filterCount({ item }: { item: { value: unknown } })}
	{@const value = item.value as Filter}
	<span class="flex items-center gap-1.5 text-xs text-muted-foreground tabular-nums">
		{value === 'all' ? counts.all : categoryCounts[value as Category]}
		{#if filter === value}<Check class="size-3.5 text-[var(--primary)]" />{/if}
	</span>
{/snippet}

<aside
	bind:this={shell}
	class="feedback-shell relative flex min-h-0 flex-col overflow-hidden border-t"
	style:--feedback-content-width={contentWidth === null ? undefined : `${contentWidth}px`}
	data-state={open ? 'open' : 'closed'}
	inert={!open}
	onclickcapture={putStatsAwayOnTap}
>
		<!-- The pinned sheet, casting its shadow over the cards below. -->
		<!--
			One toolbar on the pinned sheet: what is showing (and the by-type menu)
			on the left; on the right, the severity filter and the panel's two
			actions, all the same height on one line.
		-->
		<header class="feedback-paper" data-keep-layout>
			<!-- The sheet's grip (below desktop): swiping down from it, or anywhere on the toolbar, closes the sheet. -->
			<span class="sheet-grip" aria-hidden="true"></span>
			<div class="filter-menu">
				<Menu items={filterItems} placement="bottom-start" onSelect={onFilterSelect}>
					{#snippet trigger(props)}
						<button {...props} type="button" class="filter-name" aria-label={`Showing ${FILTER_LABEL[filter]}. Filter by type`}>
							<ListFilter class="filter-name-icon size-4 shrink-0" />
							{#key filter}<span class="filter-name-label truncate" data-keep-layout in:fade={{ duration: 150 }}>{FILTER_LABEL[filter]}</span>{/key}
							<ChevronDown class="size-3.5 shrink-0 opacity-60" />
						</button>
					{/snippet}
				</Menu>
			</div>

			<!-- The severity filter: tabs, each an icon with its count beside it. A by-type filter leaves none selected. A new session has nothing to filter yet. -->
			{#if attempt}
				<div class="filter-track custom-selection">
					<Tabs
						aria-label="Filter feedback by severity"
						tabs={severityTabs}
						value={isSeverityFilter(filter) ? filter : null}
						onValueChange={(id) => (filter = id as Filter)}
						tab={severityTab}
					/>
				</div>

				<span class="toolbar-divider" aria-hidden="true"></span>
			{/if}

			<div class="toolbar-actions">
				{#if attempt}
					<Button
						variant="text"
						class="toolbar-action {statsOpen ? 'is-selected' : ''}"
						aria-label={statsOpen ? 'Hide session stats' : 'Show session stats'}
						aria-expanded={statsOpen}
						aria-controls="session-stats"
						title="Session stats"
						onclick={() => (statsOpen = !statsOpen)}
					>
						{#snippet icon()}<ChartNoAxesColumn size={16} />{/snippet}
					</Button>
				{/if}
				<Button variant="text" class="toolbar-action" aria-label="Close feedback" title="Close" onclick={() => (open = false)}>
					{#snippet icon()}
						<PanelRightClose class="close-rail-icon" size={16} />
						<ChevronDown class="close-sheet-icon" size={16} />
					{/snippet}
				</Button>
			</div>
		</header>

		<div class="feedback-list" class:stats-room={statsOpen && !statsPin.pinned} bind:this={list}>
			{#if !attempt}
				<p class="list-note" data-keep-layout in:fade={{ duration: 240 }}>Corrections from your first take are noted here</p>
			{:else if attempt.corrections.length === 0}
				<div class="list-note" data-keep-layout in:fade={{ duration: 280 }}>
					<p class="list-note-title">Clean take</p>
					<p>Nothing needs correcting</p>
				</div>
			{:else if corrections.length === 0}
				<p class="list-note" data-keep-layout in:fade={{ duration: 180 }}>No corrections of this kind</p>
			{:else}
				<!--
					Another take, or another filter, replaces the whole list with one
					fade. Cards used to fly in, fade out and slide (flip) one by one: a
					take change started a transition per card, each forcing a restyle,
					and a filter measured every card before and after, which dropped
					frames of up to 121 ms on a phone.
				-->
				{#key `${attempt.id}:${filter}`}
					<ul class="feedback-cards" in:fade={{ duration: 150 }}>
						{#each corrections as correction (correction.id)}
							{@const expanded = expandedId === correction.id}
							<li
								data-correction-id={correction.id}
								class="feedback-card"
								data-text-section="feedback"
								data-severity={correction.severity}
								class:expanded
								class:linked={correction.id === activeCorrectionId}
							>
								<Collapsible open={expanded} onOpenChange={(open) => select(correction, open)}>
									{#snippet trigger(triggerProps)}
										<button {...triggerProps({ class: 'card-summary' })} data-keep-layout>
											<!-- One row: title, category, chevron; the title wraps under itself. The card's paper shows its severity. -->
											<span class="card-heading">
												<span class="sr-only">{SEVERITY_LABEL[correction.severity]}:</span>
												<span class="card-title">{correction.title}</span>
												<span class="tag">{CATEGORY_LABEL[correction.category] ?? correction.category}</span>
												<ChevronDown class="card-chevron size-4" />
											</span>

											<!-- One line: what was said, struck through, then what to say. -->
											<span class="correction-line" dir={correctionLineDirection(correction)}>
												{#if isDeletion(correction)}
													<span class="wrong-text" dir={directionForText(correction.original)}>{correction.original}</span>
													<span class="tag tag-remove">Remove</span>
												{:else if isInsertion(correction)}
													<span class="tag tag-add">Add</span>
													<span class="right-text" dir={directionForText(correction.replacement)}>{correction.replacement}</span>
												{:else}
													<span class="wrong-text" dir={directionForText(correction.original)}>{correction.original}</span>
													<ArrowRight class="correction-arrow size-3.5 shrink-0 opacity-50" />
													<span class="right-text" dir={directionForText(correction.replacement)}>{correction.replacement}</span>
												{/if}
											</span>
											{#if correction.replacementTranslation && !isDeletion(correction)}
												<span class="card-gloss" dir="auto">{correction.replacementTranslation}</span>
											{/if}
										</button>
									{/snippet}

									<div class="card-details">
										<!-- The model marks words in explanations as it does on the card; show them, never the tags. -->
										{#if correction.explanation}
											<p dir="auto">
												{#each parseExplanation(correction.explanation) as part, position (position)}
													{#if part.highlight === 'wrong'}<s class="mark-wrong">{part.text}</s>{:else if part.highlight}<strong class="mark-word">{part.text}</strong>{:else}{part.text}{/if}
												{/each}
											</p>
										{/if}
										{#if correction.formalAlternatives.length > 0}
											<!-- Other ways to say it are things to say: written in the takes' serif, not as tags. -->
											<p class="alternatives">
												<span class="alternatives-label">Try instead</span>
												{#each correction.formalAlternatives as alternative, position (alternative)}
													<span class="alternative" dir={directionForText(alternative)}>{alternative}</span>{#if position < correction.formalAlternatives.length - 1}<span class="alternatives-separator">, </span>{/if}
												{/each}
											</p>
										{/if}
										<div class="mt-2 flex flex-wrap items-center gap-3">
											{#if correction.examStatus}
												<span class="tag" class:tag-remove={correction.examStatus === 'strictly-avoid' || correction.examStatus === 'avoid'}>
													{EXAM_BADGE[correction.examStatus] ?? correction.examStatus}
												</span>
											{/if}
											{#if correction.speakText || correction.replacement}
												<button type="button" class="ink-link hear-link" onclick={() => hear(correction.speakText ?? correction.replacement)}>
													<Volume2 size={14} /> Hear it
												</button>
											{/if}
										</div>
									</div>
								</Collapsible>
							</li>
						{/each}
					</ul>
				{/key}
			{/if}
		</div>

		<!--
			Takes no room until asked for; then it slides up over the bottom of the
			list. Pinned, it is part of the panel under the list instead.
		-->
		<section
			id="session-stats"
			class="stats-sheet"
			class:open={statsOpen}
			class:pinned={statsPin.pinned}
			aria-label="Session stats"
			inert={!statsOpen}
			bind:this={statsSheet}
		>
			<div class="stats-header">
				<h2 class="stats-title">Session stats</h2>
				<span class="stats-header-actions">
					<ToggleButton
						variant="text"
						class="stats-action"
						bind:pressed={() => statsPin.pinned, toggleStatsPin}
						aria-label={statsPin.pinned ? 'Unpin session stats' : 'Keep session stats open'}
						title={statsPin.pinned ? 'Unpin stats' : 'Keep stats open'}
					>
						<!-- One pin, filled in while pressed. -->
						{#snippet icon()}<Pin size={16} fill={statsPin.pinned ? 'currentColor' : 'none'} />{/snippet}
					</ToggleButton>
					<Button variant="text" class="stats-action" aria-label="Hide session stats" onclick={() => (statsOpen = false)}>
						{#snippet icon()}<ChevronDown size={16} />{/snippet}
					</Button>
				</span>
			</div>
			<!-- One ruled line of figures, label over figure, like the totals at the foot of a page. -->
			<dl class="stats-figures">
				{#each STATS as stat (stat.label)}
					<div class="stats-figure" data-keep-layout>
						<dt>{stat.label}</dt>
						<dd class:alert={stat.alert}>{stat.value}</dd>
					</div>
				{/each}
			</dl>
		</section>
</aside>

<style>
	/*
	 * A notebook page: warm paper, a red margin line and binder holes on the
	 * left. Everything written on it starts right of the margin.
	 *
	 * Its textures are images (src/lib/textures/), never inline SVG noise: a
	 * browser renders an feTurbulence filter again on every frame the sheet
	 * moves (33 fps when dragged on a phone, 120 fps without). The page's own
	 * all-over grain was dropped: at 7% it changed the paper by under one grey
	 * level.
	 */
	.feedback-shell {
		--notebook: var(--background);
		--pinned-paper: #fcfaf5;
		/*
		 * Index stock gone a little yellow with age, and one aged stock per
		 * severity: equally light and barely tinted, but with hues far apart
		 * (rose, straw, sage), so errors and warnings never read alike.
		 */
		--index-stock: #faf3e2;
		--error-stock: oklch(0.935 0.02 12);
		--warning-stock: oklch(0.945 0.026 90);
		--suggestion-stock: oklch(0.94 0.017 155);
		--index-hairline: rgb(120 95 60 / 0.16);
		--index-edge: rgb(150 105 45 / 0.16);
		--index-wear: rgb(140 100 50 / 0.12);
		--foxing: rgb(165 115 55 / 0.07);
		--ink: var(--foreground);
		--ruled-blue: rgb(43 91 132 / 0.26);
		--margin-red: rgb(229 168 161 / 0.75);
		--binder-hole: #c5c0b4;
		/*
		 * Card stock lies close to the page: a short, crisp shadow (the app's
		 * relief), a little deeper for the note that is open. The pinned
		 * toolbar sheet casts the same short shadow over the notes.
		 */
		--pinned-shadow: 0 1px 0 var(--index-hairline), 0 4px 6px -4px rgb(60 45 20 / 0.22);
		--card-shadow: 0 1px 2px rgb(60 45 20 / 0.12), 0 3px 6px -3px rgb(60 45 20 / 0.16);
		--card-shadow-lifted: 0 2px 3px rgb(60 45 20 / 0.12), 0 6px 10px -4px rgb(60 45 20 / 0.2);
		--tape: rgb(240 235 220 / 0.85);
		/* A narrow margin: the holes and the red line, then the content, as close as they look right. */
		--margin-at: 20px;
		--content-start: 28px;

		background-color: var(--notebook);
	}
	:global([data-theme='dark']) .feedback-shell {
		/*
		 * The panel is a sheet above the page, not the page itself: the raw
		 * background made it read as a dark hole beside the takes. Its cards
		 * then sit one clear step above the notebook.
		 */
		--notebook: #24211d;
		--pinned-paper: #2a2621;
		--index-stock: #2d2821;
		--error-stock: oklch(0.3 0.018 15);
		--warning-stock: oklch(0.31 0.02 85);
		--suggestion-stock: oklch(0.3 0.015 160);
		--index-hairline: rgb(255 240 215 / 0.14);
		--index-edge: rgb(0 0 0 / 0.42);
		--index-wear: rgb(0 0 0 / 0.28);
		--paper-top-light: rgb(255 240 215 / 0.1);
		border-color: rgb(255 245 225 / 0.1);
		--foxing: rgb(200 160 100 / 0.05);
		--ruled-blue: rgb(140 170 210 / 0.14);
		--margin-red: rgb(229 140 130 / 0.42);
		--binder-hole: #0d0c0a;
		--pinned-shadow: 0 1px 0 var(--index-hairline), 0 4px 6px -4px rgb(0 0 0 / 0.6);
		--card-shadow: 0 1px 2px rgb(0 0 0 / 0.4), 0 3px 6px -3px rgb(0 0 0 / 0.5), 0 0 0 1px rgb(255 240 215 / 0.06);
		--card-shadow-lifted: 0 2px 3px rgb(0 0 0 / 0.45), 0 6px 10px -4px rgb(0 0 0 / 0.55), 0 0 0 1px rgb(255 240 215 / 0.08);
		--tape: rgb(200 185 150 / 0.3);
	}
	.feedback-shell[data-state='open']::before {
		content: '';
		position: absolute;
		top: 0;
		bottom: 0;
		left: var(--margin-at);
		z-index: 1;
		width: 2px;
		background-color: var(--margin-red);
		pointer-events: none;
	}
	.feedback-shell[data-state='open']::after {
		content: '';
		position: absolute;
		top: 0;
		bottom: 0;
		left: 4px;
		z-index: 1;
		width: 10px;
		background-image: radial-gradient(circle, var(--binder-hole) 3.5px, transparent 4.5px);
		background-size: 10px 34px;
		background-position: 0 20px;
		background-repeat: repeat-y;
		filter: drop-shadow(1px 1px 0 rgb(255 255 255 / 0.6));
		pointer-events: none;
	}

	/* ------------------------------------------------------------------ The pinned sheet */

	/*
	 * The pinned sheet is the panel's chrome: plain card stock with a hairline
	 * under it. The ruling belongs to the page below; drawn across the sheet
	 * it ran through the middle of its keys.
	 */
	.feedback-paper {
		position: relative;
		z-index: 20;
		display: flex;
		flex-shrink: 0;
		align-items: center;
		padding: 0.5rem 0.625rem 0.5rem var(--content-start);
		border-bottom: 1px solid var(--index-hairline);
		background-color: var(--pinned-paper);
		box-shadow: var(--pinned-shadow);
	}
	.feedback-paper::before {
		content: '';
		position: absolute;
		top: 0;
		bottom: 0;
		left: var(--margin-at);
		width: 2px;
		background-color: var(--margin-red);
	}

	/* Every control in the toolbar is this tall, and they share one centre line. */
	.feedback-paper {
		--toolbar-height: 32px;
		--segment-width: 34px;
		container-type: inline-size;
		gap: 5px;
	}
	/* Touch screens: the app's touch floor (see app.css) for every control alike. */
	@media (pointer: coarse) {
		.feedback-paper {
			--toolbar-height: var(--touch-target, 36px);
		}
	}

	/* The sheet's grip, drawn like the stats sheet's; only where the panel is a sheet. */
	.sheet-grip {
		display: none;
	}
	/* SIDEBAR_LAYOUT condition, as in src/lib/practice/layout.ts */
	@media not ((min-width: 1024px) or ((min-width: 700px) and (max-height: 520px))) {
		.feedback-paper {
			padding-top: 1rem;
		}
		.sheet-grip {
			display: block;
			position: absolute;
			top: 6px;
			left: 50%;
			width: 36px;
			height: 4px;
			border-radius: 3px;
			background-color: color-mix(in srgb, var(--muted-foreground) 45%, transparent);
			transform: translateX(-50%);
		}
	}

	/* The name of what is showing; it also opens the filter by type. A menu trigger, so the UI face. */
	.filter-name {
		position: relative;
		z-index: 2;
		display: inline-flex;
		flex: 0 1 auto;
		align-items: center;
		gap: 4px;
		min-width: 0;
		height: var(--toolbar-height);
		padding: 0;
		margin-right: 4px;
		border: 0;
		background: none;
		color: var(--ink);
		font-size: 0.875rem;
		font-weight: 500;
		text-align: left;
		cursor: pointer;
	}
	.filter-name :global(.filter-name-icon) {
		display: none;
		color: var(--muted-foreground);
	}
	/* The filter menu takes the toolbar's spare room, and shrinks, or a narrow panel spills sideways. */
	.filter-menu {
		display: flex;
		flex: 1 1 0;
		min-width: 0;
		align-items: center;
	}

	/*
	 * The severity filter (ui/Tabs): segments of one width, each an icon with
	 * its count beside it in one ink, as tall as the toolbar; the chosen one
	 * takes its severity's colour, and an empty one is quieter.
	 */
	.filter-track {
		position: relative;
		z-index: 2;
		flex-shrink: 0;
	}
	.filter-track :global(.ui-tabs-list) {
		height: var(--toolbar-height);
		min-height: var(--toolbar-height);
		box-sizing: border-box;
	}
	.filter-track :global(.ui-tabs-trigger) {
		width: var(--segment-width);
		min-height: 0;
		padding: 0;
	}
	.filter-segment {
		display: inline-flex;
		align-items: center;
		gap: 4px;
	}
	.filter-count {
		min-width: 0.6em;
		font-family: var(--font-mono);
		font-size: 12px;
		font-weight: 500;
		line-height: 1;
		font-variant-numeric: tabular-nums;
		text-align: left;
	}
	/* An empty severity is quieter ink, still readable (it used to fade to 1.9:1). */
	.filter-track :global(.ui-tabs-trigger[data-empty]) {
		color: var(--faint);
	}
	.filter-track :global(.ui-tabs-trigger[data-selected][data-severity='error']) {
		color: var(--error);
	}
	.filter-track :global(.ui-tabs-trigger[data-selected][data-severity='warning']) {
		color: var(--warn);
	}
	.filter-track :global(.ui-tabs-trigger[data-selected][data-severity='suggestion']) {
		color: var(--good);
	}

	/* The panel's own actions, apart from the filter: the same flat neo buttons, the same size. */
	.toolbar-divider {
		position: relative;
		z-index: 2;
		flex-shrink: 0;
		width: 1px;
		height: 20px;
		background-color: color-mix(in srgb, var(--muted-foreground) 30%, transparent);
	}
	.toolbar-actions {
		position: relative;
		z-index: 2;
		display: flex;
		flex-shrink: 0;
		align-items: center;
		gap: 2px;
	}
	.toolbar-actions :global(.ui-button.toolbar-action) {
		width: var(--toolbar-height);
		height: var(--toolbar-height);
		min-width: var(--toolbar-height);
		min-height: var(--toolbar-height);
		padding: 0;
		color: var(--muted-foreground);
	}
	.toolbar-actions :global(.ui-button.toolbar-action.is-selected) {
		color: var(--primary);
	}
	/* Desktop closes into the bookmark on the right; smaller screens close downwards. */
	.toolbar-actions :global(.close-sheet-icon) {
		display: none;
	}
	/* SIDEBAR_LAYOUT condition, as in src/lib/practice/layout.ts */
	@media not ((min-width: 1024px) or ((min-width: 700px) and (max-height: 520px))) {
		.toolbar-actions :global(.close-rail-icon) {
			display: none;
		}
		.toolbar-actions :global(.close-sheet-icon) {
			display: block;
		}
	}

	/*
	 * A narrow desktop panel (1024px windows): the filter's name gives way to
	 * its icon, and below 300px the segments tighten and the divider goes, so
	 * the toolbar never crowds or truncates. The whole toolbar with its longest
	 * name ("All feedback", Inter 500) measured 343.4px, hence 344px: the
	 * panel sizes itself to its content, so it often sits right at this edge.
	 */
	@media (min-width: 641px) {
		@container (width < 344px) {
			.filter-name :global(.filter-name-icon) {
				display: block;
			}
			.filter-name :global(.filter-name-label) {
				display: none;
			}
			.filter-name {
				flex: 0 0 auto;
			}
			.filter-menu {
				flex: 0 0 auto;
				margin-right: auto;
			}
		}
		@container (width < 300px) {
			.filter-track :global(.ui-tabs-trigger) {
				width: 32px;
			}
			.toolbar-divider {
				display: none;
			}
		}
	}

	/*
	 * Phones: two rows, so the filter's name always fits. The name, stats and
	 * close share the first row; the severity filter spans the second, its
	 * segments sharing the width evenly.
	 */
	@media (max-width: 640px) {
		.feedback-paper {
			flex-wrap: wrap;
			row-gap: 6px;
		}
		.filter-track {
			order: 10;
			flex-basis: 100%;
		}
		.filter-track :global(.ui-tabs-trigger) {
			flex: 1 1 0;
			width: auto;
		}
		.toolbar-divider {
			display: none;
		}
	}

	/* ------------------------------------------------------------------ The taped-in cards */

	.feedback-list {
		position: relative;
		z-index: 2;
		flex: 1;
		min-height: 0;
		overflow-y: auto;
		/* Pulling down at the top swipes the sheet; it must not also scroll the page behind it. */
		overscroll-behavior: contain;
		padding: 0.5rem 0.875rem 1.5rem var(--content-start);
		scrollbar-width: thin;
	}
	/* Room to scroll the last card out from under the open stats. */
	.feedback-list.stats-room {
		padding-bottom: 8rem;
	}
	/*
	 * A sheet: no overscroll stretch either. Pulling down at the top drags the
	 * sheet; the list stretching under the finger as well made it flicker.
	 */
	/* SIDEBAR_LAYOUT condition, as in src/lib/practice/layout.ts */
	@media not ((min-width: 1024px) or ((min-width: 700px) and (max-height: 520px))) {
		.feedback-list {
			overscroll-behavior: none;
		}
	}
	.feedback-cards {
		margin: 0;
		padding: 0;
		list-style: none;
	}
	/*
	 * Compact, so a long take's corrections fit more to a screen; the tape still
	 * shows between cards. Each card is the take cards' paper (their stock and
	 * paper texture), aged: yellowed, browned and worn at the edges, with a
	 * couple of faint foxing spots, and corners not quite evenly cut. Its stock
	 * is its severity's: rose for errors, straw for warnings, sage for
	 * suggestions, matching the filter tabs' colours.
	 */
	.feedback-card {
		--severity-ink: var(--muted-foreground);
		--severity-paper: var(--index-stock);
		--paper-top-light: transparent;
		--paper-depth:
			inset 0 1px 0 var(--paper-top-light), inset 0 0 0 1px var(--index-hairline), inset 0 0 3px 1px var(--index-wear), inset 0 0 26px var(--index-edge);
		--foxing-spots:
			radial-gradient(circle at 88% 18%, var(--foxing), transparent 22%),
			radial-gradient(ellipse 30% 45% at 6% 92%, var(--foxing), transparent 70%);
		position: relative;
		margin: 0.625rem 0;
		border-radius: 3px 5px 4px 6px;
		background-color: var(--severity-paper);
		background-image: var(--foxing-spots), var(--paper-key, none);
		background-size: auto, auto, cover;
		background-blend-mode: var(--key-blend);
		box-shadow: var(--paper-depth), var(--card-shadow);
		/* The lift moves; its deeper shadow is there at once (a shadow is repainted on every frame it changes). */
		transition: transform var(--motion-slide) var(--motion-ease-out);
	}
	.feedback-card[data-severity='error'] {
		--severity-ink: var(--error);
		--severity-paper: var(--error-stock);
	}
	.feedback-card[data-severity='warning'] {
		--severity-ink: var(--warn);
		--severity-paper: var(--warning-stock);
	}
	.feedback-card[data-severity='suggestion'] {
		--severity-ink: var(--good);
		--severity-paper: var(--suggestion-stock);
	}
	.feedback-card.expanded {
		box-shadow: var(--paper-depth), var(--card-shadow-lifted);
		transform: translateY(-2px);
	}
	.wrong-text[dir='rtl'],
	.right-text[dir='rtl'],
	.alternative[dir='rtl'] {
		font-family: var(--font-arabic-script);
	}

	/* The correction picked in the transcript: a graphite ring (an accent one read as an error in Exam). */
	.feedback-card.linked {
		outline: 1.5px solid color-mix(in srgb, var(--foreground) 45%, transparent);
		outline-offset: 2px;
	}
	/* Masking tape holding the card in; alternate cards are taped a little off-centre. */
	.feedback-card::before {
		content: '';
		position: absolute;
		top: -8px;
		left: 50%;
		z-index: 1;
		width: 48px;
		height: 15px;
		border-right: 1px solid rgb(0 0 0 / 0.05);
		border-left: 1px solid rgb(255 255 255 / 0.4);
		background-color: var(--tape);
		box-shadow: 0 2px 4px rgb(0 0 0 / 0.08);
		transform: translateX(-50%) rotate(-2deg);
		pointer-events: none;
	}
	.feedback-card:nth-child(even) {
		--foxing-spots:
			radial-gradient(circle at 12% 24%, var(--foxing), transparent 18%),
			radial-gradient(ellipse 35% 40% at 94% 86%, var(--foxing), transparent 70%);
		border-radius: 5px 3px 6px 4px;
	}
	.feedback-card:nth-child(even)::before {
		left: 40%;
		transform: translateX(-50%) rotate(1.5deg);
	}

	.card-summary {
		display: flex;
		flex-direction: column;
		gap: 0.125rem;
		width: 100%;
		padding: 0.5rem 0.75rem 0.5625rem;
		border: 0;
		background: transparent;
		color: var(--ink);
		text-align: left;
		cursor: pointer;
	}
	.card-heading {
		display: flex;
		align-items: flex-start;
		gap: 0.375rem;
	}
	/* Tag and chevron stay on the title's first line, however far the title wraps. */
	.card-heading > .tag,
	.card-heading :global(.card-chevron) {
		flex-shrink: 0;
	}
	.card-heading :global(.card-chevron) {
		margin-top: 0.0625rem;
		color: var(--muted-foreground);
		transition: transform var(--motion-slide) var(--motion-ease-out);
	}
	.feedback-card.expanded .card-heading :global(.card-chevron) {
		transform: rotate(180deg);
	}
	/*
	 * A quiet word on the card: the correction's kind, Remove / Add, the exam
	 * status. A hairline edge rather than a grey wash, which took the pencil
	 * grey under 4.5:1 on the straw stock.
	 */
	.tag {
		padding: 0 6px;
		border-radius: var(--radius-tag);
		box-shadow: inset 0 0 0 1px var(--index-hairline);
		color: var(--muted-foreground);
		font-size: 12px;
		font-weight: 500;
		line-height: 18px;
		white-space: nowrap;
	}
	/* Status words in their status ink, a touch deeper so 12px text keeps 4.5:1 on the tinted stocks. */
	.tag-remove {
		box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--error) 35%, transparent);
		color: color-mix(in srgb, var(--error) 85%, var(--foreground));
	}
	.tag-add {
		box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--good) 35%, transparent);
		color: color-mix(in srgb, var(--good) 80%, var(--foreground));
	}
	.card-title {
		flex: 1;
		min-width: 0;
		font-size: calc(0.875rem * var(--text-scale-feedback, 1));
		font-weight: 600;
		line-height: 1.3;
	}
	.correction-line {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.3125rem;
		font-size: calc(0.8125rem * var(--text-scale-feedback, 1));
		line-height: 1.3;
	}
	/* Reading right-to-left, the arrow points from what was said to the fix. */
	.correction-line[dir='rtl'] :global(.correction-arrow) {
		rotate: 180deg;
	}
	.correction-line[dir='rtl'] .wrong-text,
	.correction-line[dir='rtl'] .right-text {
		line-height: 1.6;
	}
	.wrong-text {
		color: var(--muted-foreground);
		text-decoration: line-through;
		text-decoration-thickness: 1.5px;
		text-decoration-color: var(--error);
	}
	.right-text {
		font-weight: 600;
	}
	.card-gloss {
		color: var(--muted-foreground);
		font-size: calc(0.75rem * var(--text-scale-feedback, 1));
	}
	.card-details {
		padding: 0.75rem 0.875rem;
		border-top: 1px solid color-mix(in srgb, var(--muted-foreground) 15%, transparent);
		border-radius: 0 0 4px 4px;
		/* The same stock, a shade deeper, like the card's lower half. */
		background-color: color-mix(in srgb, var(--severity-ink) 5%, var(--severity-paper));
		color: var(--muted-foreground);
		font-size: calc(0.8125rem * var(--text-scale-feedback, 1));
		line-height: 1.45;
	}

	.mark-word {
		color: var(--ink);
		font-family: var(--font-serif);
		font-weight: 600;
	}
	.mark-wrong {
		text-decoration-color: var(--error);
	}

	/* "Try instead": the alternatives as text to say, in the takes' serif. */
	.alternatives {
		margin-top: 0.5rem;
	}
	.alternatives-label {
		margin-right: 0.375rem;
		color: var(--muted-foreground);
		font-size: 0.75rem;
	}
	.alternative {
		color: var(--ink);
		font-family: var(--font-serif);
	}

	/* "Hear it": an ink link (app.css), small and in the note's own ink. */
	.hear-link {
		display: inline-flex;
		align-items: center;
		gap: 0.25rem;
		padding: 0.25rem 0;
		color: var(--ink);
		font-size: 0.75rem;
		font-weight: 500;
		line-height: 1.2;
	}

	.list-note {
		display: grid;
		justify-items: center;
		gap: 0.25rem;
		padding: 2.5rem 1rem;
		color: var(--muted-foreground);
		font-size: 0.875rem;
		text-align: center;
		text-wrap: pretty;
	}
	.list-note-title {
		color: var(--ink);
		font-weight: 500;
	}

	/* ------------------------------------------------------------------ Session stats */

	/*
	 * The session's figures on a slip of the toolbar's card stock that slides
	 * up over the bottom of the notes: a hairline edge and the same short
	 * shadow as the toolbar, cast upwards.
	 */
	.stats-sheet {
		position: absolute;
		right: 0;
		bottom: 0;
		left: 0;
		z-index: 30;
		padding: 0.75rem 0.875rem 1rem var(--content-start);
		border-top: 1px solid var(--index-hairline);
		border-radius: var(--radius) var(--radius) 0 0;
		background-color: var(--pinned-paper);
		box-shadow: 0 -4px 6px -4px rgb(60 45 20 / 0.22);
		transform: translateY(100%);
		/* Leaving: accelerating away. */
		transition: transform var(--motion-sheet) var(--motion-ease-in);
	}
	.stats-sheet.open {
		transform: translateY(0);
		/* Arriving: decelerating into place. */
		transition-timing-function: var(--motion-ease-out);
	}
	:global([data-theme='dark']) .stats-sheet {
		box-shadow: 0 -4px 6px -4px rgb(0 0 0 / 0.6);
	}
	/* Touch screens swipe the slip down: its grip says so. Pinned, it does not move. */
	@media (pointer: coarse) {
		.stats-sheet:not(.pinned)::before {
			content: '';
			position: absolute;
			top: 6px;
			left: 50%;
			width: 36px;
			height: 4px;
			border-radius: 3px;
			background-color: color-mix(in srgb, var(--muted-foreground) 35%, transparent);
			transform: translateX(-50%);
		}
		.stats-sheet:not(.pinned) {
			padding-top: 1rem;
		}
	}
	.stats-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		margin-bottom: 0.5rem;
	}
	/* Named like every section outside the attempt card: sentence case, quiet ink. */
	.stats-title {
		margin: 0;
		color: var(--muted-foreground);
		font-size: 0.8125rem;
		font-weight: 500;
		line-height: 1.25rem;
	}
	.stats-header-actions {
		display: flex;
		align-items: center;
		gap: 2px;
	}
	.stats-header-actions :global(.ui-button.stats-action) {
		width: 28px;
		height: 28px;
		padding: 0;
		color: var(--muted-foreground);
	}
	.stats-header-actions :global(.ui-button.stats-action[data-state='on']) {
		color: var(--primary);
	}
	/* Touch screens: the app's touch floor (see app.css). */
	@media (pointer: coarse) {
		.stats-header-actions :global(.ui-button.stats-action) {
			width: var(--touch-target, 36px);
			height: var(--touch-target, 36px);
		}
	}
	/*
	 * Pinned: part of the panel, under the list, which ends where it begins
	 * (so nothing hides under it). Shown or hidden at once; it does not slide.
	 */
	.stats-sheet.pinned {
		position: relative;
		flex-shrink: 0;
		border-radius: 0;
		transform: none;
		transition: none;
	}
	.stats-sheet.pinned:not(.open) {
		display: none;
	}
	/* Four figures in one row, label over figure, parted by hairlines rather than boxed. */
	.stats-figures {
		display: flex;
		margin: 0;
	}
	.stats-figure {
		flex: 1;
		min-width: 0;
		padding-inline: 0.75rem;
	}
	.stats-figure:first-child {
		padding-left: 0;
	}
	.stats-figure + .stats-figure {
		border-left: 1px solid var(--index-hairline);
	}
	.stats-figure dt {
		color: var(--muted-foreground);
		font-size: 0.75rem;
		line-height: 1rem;
	}
	.stats-figure dd {
		margin: 0.125rem 0 0;
		color: var(--ink);
		font-family: var(--font-mono);
		font-size: 1rem;
		font-weight: 500;
		line-height: 1.5rem;
		font-variant-numeric: tabular-nums;
	}
	.stats-figure dd.alert {
		color: var(--error);
	}

	/* ------------------------------------------------------------------ Depth */

	/*
	 * The panel is a sheet lying over the takes: it casts a soft shadow onto
	 * them (to the left on desktop, upwards when it sits below them on tablets).
	 * Phones show it as a floating sheet, which has its own shadow.
	 */
	/* SIDEBAR_LAYOUT condition, as in src/lib/practice/layout.ts */
	@media (min-width: 1024px) or ((min-width: 700px) and (max-height: 520px)) {
		.feedback-shell {
			/* A column beside the takes: its edge is on the left. */
			border-top-width: 0;
			border-left-width: 1px;
			z-index: 15;
			box-shadow:
				-1px 0 0 rgb(60 50 35 / 0.08),
				-6px 0 12px -6px rgb(60 50 35 / 0.22);
		}
		:global([data-theme='dark']) .feedback-shell {
			box-shadow: -6px 0 12px -6px rgb(0 0 0 / 0.6);
		}
	}
	/* SIDEBAR_LAYOUT condition, as in src/lib/practice/layout.ts */
	@media (min-width: 641px) and (not ((min-width: 1024px) or ((min-width: 700px) and (max-height: 520px)))) {
		.feedback-shell {
			z-index: 15;
			box-shadow:
				0 -1px 0 rgb(60 50 35 / 0.08),
				0 -6px 12px -6px rgb(60 50 35 / 0.22);
		}
		:global([data-theme='dark']) .feedback-shell {
			box-shadow: 0 -6px 12px -6px rgb(0 0 0 / 0.6);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.feedback-card,
		.stats-sheet {
			transition-duration: 1ms;
		}
	}
</style>
