<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * The floating meaning of the word under the pointer, the last tapped one,
	 * or a selected range. It lives on <body>: takes sit in a scrolling,
	 * 3D-transformed list, which would clip a label inside the card or misplace a
	 * fixed one. floating-ui keeps it beside its anchor, flips it near an edge,
	 * follows the anchor while the list scrolls, and hides while the anchor is
	 * scrolled out of sight (out of a partial view's window, say). It also hides
	 * while something is drawn over the anchor (a newer take dropped onto its
	 * card, a sheet), so the label never floats over unrelated text.
	 *
	 * A selection's label can also read its words aloud (`onSpeak`). That label
	 * takes the pointer, with a bridge over the gap to its words, so the pointer
	 * can travel from the words to the speaker without passing over anything
	 * that would replace it. A word's label lets the pointer through.
	 */
	import { flip, hide, offset, shift, type ComputePositionReturn, type Middleware, type ReferenceElement } from '@floating-ui/dom';
	import { HoverCard, useHoverCard } from '@ark-ui/svelte/hover-card';
	import { Portal } from '@ark-ui/svelte/portal';
	import { Volume2 } from '@lucide/svelte';
	import { placeUnderZoom, zoomAwarePositioning } from '#lib/components/ui/positioning.js';

	interface Props {
		/** A word element, or a selection's box; nothing is shown without one. */
		anchor: ReferenceElement | null;
		/** What to show: the meaning, or a status such as "Translating…". */
		text: string;
		/** An optional second, quieter line. */
		detail?: string;
		/** Status text is styled quieter than a meaning. */
		isStatus?: boolean;
		/** Above a hovered word; below a selection, clear of the phone's selection menu. */
		placement?: 'top' | 'bottom';
		/** Reads the selected words aloud; without it there is no speaker button. */
		onSpeak?: () => void;
	}

	let { anchor, text, detail, isStatus = false, placement = 'top', onSpeak }: Props = $props();

	/** Space between the word and the label, and between the label and the viewport edge. */
	const GAP_PX = 6;
	const EDGE_PADDING_PX = 8;

	/** The anchor is scrolled out of every container that shows it, or something is drawn over it. */
	let anchorOutOfSight = $state(false);
	/** Where the label ended up: below or above its anchor (`flip` moves it where there is room). */
	let placedSide = $state<'top' | 'bottom'>('bottom');

	/**
	 * True when something else is drawn over the middle of the anchor's first
	 * line: a newer take dropped onto its card, a sheet, a dialog. floating-ui's
	 * `hide` only sees an anchor clipped by a scroller, and a buried card is
	 * not clipped, just covered. Hit testing passes through inert content, so
	 * the words of a card in the pile never count as showing.
	 */
	function isCovered(reference: ReferenceElement): boolean {
		const owner = reference instanceof Element ? reference : reference.contextElement;
		if (!owner) return false;

		const lines = Array.from(reference.getClientRects?.() ?? []).filter((box) => box.width > 0 && box.height > 0);
		const line = lines[0] ?? reference.getBoundingClientRect();
		const topmost = document.elementFromPoint(line.left + line.width / 2, line.top + line.height / 2);
		return !topmost || !owner.contains(topmost);
	}

	/** Beside the word, flipped near an edge, slid back inside the window, and told when the word is out of sight. */
	function glossSteps(zoom: number): Middleware[] {
		return [
			offset(GAP_PX * zoom),
			flip(),
			shift({ padding: EDGE_PADDING_PX * zoom }),
			hide({ strategy: 'referenceHidden' })
		];
	}

	/** Records where the label went, and whether its word is still in sight. */
	function notePlacement(placed: ComputePositionReturn, reference: ReferenceElement): void {
		anchorOutOfSight = (placed.middlewareData.hide?.referenceHidden ?? false) || isCovered(reference);
		placedSide = placed.placement.startsWith('top') ? 'top' : 'bottom';
	}

	let nextFrame = 0;

	/*
	 * The takes' stack poses its cards in the frame after a scroll (see
	 * AttemptStream). Placed only when the scroll arrives, the label would
	 * trail its word by a frame and judge what covers it by the old poses,
	 * so it is placed again in that frame, after the cards have moved.
	 */
	function placedThenAgainNextFrame(placed: ComputePositionReturn, positioner: HTMLElement): void {
		const reference = anchor;
		if (!reference) return;
		notePlacement(placed, reference);

		cancelAnimationFrame(nextFrame);
		nextFrame = requestAnimationFrame(async () => {
			notePlacement(await placeUnderZoom(reference, positioner, placement, glossSteps), reference);
		});
	}

	/* Ark's hover card, shown while the transcript names a word (under the pointer, tapped, or selected). */
	const glossId = $props.id();
	const hoverCard = useHoverCard(() => ({
		id: glossId,
		open: Boolean(anchor && text),
		positioning: zoomAwarePositioning(() => anchor, () => placement, glossSteps, placedThenAgainNextFrame)
	}));

	// Another word (or the selection) takes the label: it moves there at once.
	$effect(() => {
		if (!anchor) return;
		void placement;
		hoverCard().reposition();
	});

	$effect(() => () => cancelAnimationFrame(nextFrame));
</script>

<HoverCard.RootProvider value={hoverCard} lazyMount unmountOnExit>
	<Portal>
		<HoverCard.Positioner class="word-gloss-positioner">
			<!-- Pressing a selection's label must not move the document's selection, or the selection (and this label) would go. -->
			<HoverCard.Content
				class={['word-gloss', { 'holds-pointer': Boolean(onSpeak), above: placedSide === 'top', 'is-status': isStatus, 'out-of-sight': anchorOutOfSight }]}
				style="--gloss-gap: {GAP_PX}px"
				onmousedown={onSpeak ? (event: MouseEvent) => event.preventDefault() : undefined}
			>
				<span class="word-gloss-text" dir="auto" role="tooltip">
					{text}
					{#if detail}<span class="word-gloss-detail">{detail}</span>{/if}
				</span>
				{#if onSpeak}
					<button type="button" class="word-gloss-speak" aria-label="Hear the selected words" title="Hear it" onclick={onSpeak}>
						<Volume2 size={14} />
					</button>
				{/if}
			</HoverCard.Content>
		</HoverCard.Positioner>
	</Portal>
</HoverCard.RootProvider>

<style>
	/* The positioner never takes the pointer; a selection's label does (below). */
	:global(.word-gloss-positioner) {
		pointer-events: none;
	}

	/*
	 * A small slip of card stock beside the word, in the look every floating
	 * surface shares (a tooltip's corners, the float's hairline and short
	 * shadow): the meaning in ink, anything more in pencil grey.
	 */
	:global(.word-gloss) {
		position: relative;
		/* Above the takes and their sheets; Zag lifts the positioner to this layer. */
		z-index: 140;
		max-width: min(18rem, calc(var(--ui-vw) - 16px));
		padding: 0.25rem 0.5rem;
		border-radius: var(--radius-tag);
		background: var(--card);
		color: var(--foreground);
		box-shadow: var(--shadow-float);
		font-family: var(--font-sans);
		font-size: 0.8125rem;
		font-weight: 500;
		line-height: 1.35;
		pointer-events: none;
		white-space: normal;
	}
	:global(.word-gloss.out-of-sight) {
		visibility: hidden;
	}
	/* A selection's label: the pointer stops on it, and on the gap between it and its words. */
	:global(.word-gloss.holds-pointer) {
		pointer-events: auto;
	}
	:global(.word-gloss.holds-pointer::before) {
		content: '';
		position: absolute;
		left: 0;
		right: 0;
		bottom: 100%;
		height: var(--gloss-gap);
	}
	:global(.word-gloss.holds-pointer.above::before) {
		top: 100%;
		bottom: auto;
	}
	/* As wide as the meaning plus the speaker, no wider. */
	:global(.word-gloss:has(.word-gloss-speak)) {
		display: flex;
		align-items: center;
		gap: 0.125rem;
		padding-right: 0.25rem;
	}
	:global(.word-gloss-speak) {
		position: relative;
		display: grid;
		flex: none;
		place-items: center;
		width: 1.25rem;
		height: 1.25rem;
		border: 0;
		border-radius: var(--radius-tag);
		background: transparent;
		color: var(--muted-foreground);
	}
	:global(.word-gloss-speak:hover) {
		background: var(--control-hover);
		color: var(--foreground);
	}
	:global(.word-gloss-speak:focus-visible) {
		outline: 2px solid var(--ring);
		outline-offset: 1px;
	}
	/* Phones: the same small icon, with a target a finger can hit around it (36 px). */
	@media (hover: none) {
		:global(.word-gloss-speak::after) {
			content: '';
			position: absolute;
			inset: -0.5rem;
		}
	}
	:global(.word-gloss-detail) {
		display: block;
		margin-top: 0.125rem;
		color: var(--muted-foreground);
		font-size: 0.75rem;
		font-weight: 400;
	}
	/* "Translating…", "Could not translate": said quietly, not as a meaning. */
	:global(.word-gloss.is-status) {
		color: var(--muted-foreground);
		font-weight: 400;
	}
</style>
