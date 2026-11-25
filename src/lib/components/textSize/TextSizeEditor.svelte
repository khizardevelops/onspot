<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * Sizing text on Settings → Text size's live preview, over the practice
	 * screen (`.text-size-canvas`). A tap on any text selects that part: it
	 * wears a ring, and a small control floating over the screen makes it
	 * larger or smaller for the state it is in, this window's layout (phone,
	 * tablet, desktop, which follows the window as it is resized) and, for a
	 * take's own text, that take's length. The change applies at once, here
	 * and everywhere (`stores/textSize.svelte.ts`). The control's part menu
	 * reaches every part from the keyboard, and Done goes back to Settings.
	 *
	 * The ring is an outline just outside the part, so it moves with its card,
	 * nothing is redrawn as the takes scroll, and it never covers a letter.
	 */
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { pageHref } from '#lib/pages.js';
	import { hasPageBehind } from '#lib/navigation/back.svelte.js';
	import { closeOnBack } from '#lib/platform/backButton.svelte.js';
	import {
		DEFAULT_TEXT_SCALE,
		TEXT_DEVICES,
		TEXT_SCALE_MAX,
		TEXT_SCALE_MIN,
		TEXT_SECTIONS,
		currentTextDevice,
		setTextScale,
		stepTextScale,
		textScaleFor,
		type TakeLength,
		type TextSectionId
	} from '#lib/stores/textSize.svelte.js';
	import Menu, { type MenuItem } from '#lib/components/ui/Menu.svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import { AArrowDown, AArrowUp, Check, ChevronDown, RotateCcw } from '@lucide/svelte';

	/** The screen being sized (the route wraps the practice screen in it). */
	const CANVAS_SELECTOR = '.text-size-canvas';
	/** The ringed element carries this attribute; the ring is drawn from it. */
	const SELECTED_ATTRIBUTE = 'data-text-size-selected';
	/** The room a ring needs outside what it marks: its 2px line and a 2px gap. */
	const RING_ROOM_PX = 4;
	/**
	 * Parts whose only taps would be the words' own (a correction's jump to
	 * Feedback): on the preview a tap there selects the part and nothing else.
	 */
	const TEXT_ONLY_SECTIONS: readonly TextSectionId[] = ['said', 'corrected'];

	/** The part being sized, the take length it is in, and the element tapped (none when chosen from the menu and not on screen). */
	interface Selection {
		section: TextSectionId;
		length: TakeLength;
		element: HTMLElement | null;
	}

	let selection = $state<Selection | null>(null);

	const device = $derived(currentTextDevice());
	const deviceLabel = $derived(TEXT_DEVICES.find((layout) => layout.id === device)?.label ?? '');
	const section = $derived(selection ? (TEXT_SECTIONS.find((candidate) => candidate.id === selection?.section) ?? null) : null);
	const variant = $derived({ device, length: selection?.length ?? topTakeLength() });
	const scale = $derived(selection ? textScaleFor(selection.section, variant) : DEFAULT_TEXT_SCALE);
	/**
	 * Which state the size is for, short enough for a phone ("Phone · long"),
	 * and in full. The prompt and the Feedback cards are not part of a take:
	 * just the layout.
	 */
	const scope = $derived(section?.followsTakeLength ? `${deviceLabel} · ${variant.length}` : deviceLabel);
	const scopeInFull = $derived(
		section?.followsTakeLength ? `${deviceLabel}, ${variant.length} takes` : `${deviceLabel}, every take`
	);

	function percent(value: number): string {
		return `${Math.round(value * 100)}%`;
	}

	/** The length of the take on top of the stack: a part not in a take is sized there. */
	function topTakeLength(): TakeLength {
		const card = document.querySelector<HTMLElement>(`${CANVAS_SELECTOR} .stack-card.on-top [data-take-length]`);
		return card?.dataset.takeLength === 'long' ? 'long' : 'short';
	}

	function lengthOf(element: Element): TakeLength {
		const card = element.closest<HTMLElement>('[data-take-length]');
		if (!card) return topTakeLength();
		return card.dataset.takeLength === 'long' ? 'long' : 'short';
	}

	function select(id: TextSectionId, element: HTMLElement | null): void {
		selection = { section: id, length: element ? lengthOf(element) : topTakeLength(), element };
	}

	/** A tap on a part selects it (taps on its controls, folding or opening, still do what they do). */
	function pickOnTap(event: MouseEvent): void {
		if (!(event.target instanceof Element) || !event.target.closest(CANVAS_SELECTOR)) return;
		const part = event.target.closest<HTMLElement>('[data-text-section]');
		if (!part) return;
		const id = part.dataset.textSection as TextSectionId;
		select(id, part);
		if (TEXT_ONLY_SECTIONS.includes(id)) {
			event.preventDefault();
			event.stopPropagation();
		}
	}

	/** From the menu: the part as it shows in the take on top, or wherever it shows; otherwise just its name. */
	function selectFromMenu(id: TextSectionId): void {
		const onScreen = [...document.querySelectorAll<HTMLElement>(`${CANVAS_SELECTOR} [data-text-section="${id}"]`)].filter(
			(element) => element.getClientRects().length > 0
		);
		const element = onScreen.find((candidate) => candidate.closest('.stack-card.on-top')) ?? onScreen[0] ?? null;
		select(id, element);
		element?.scrollIntoView({ block: 'nearest', behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' });
	}

	/** True when an element cuts away what it paints outside its edges: an overflow clip, or a mask (a faded edge). */
	function cutsAway(element: HTMLElement): boolean {
		const style = getComputedStyle(element);
		return style.overflowX !== 'visible' || style.maskImage !== 'none';
	}

	/** The nearest ancestor that would cut a ring around the element away. */
	function clippingAncestorOf(element: HTMLElement): HTMLElement | null {
		for (let node = element.parentElement; node; node = node.parentElement) {
			if (cutsAway(node)) return node;
		}
		return null;
	}

	/**
	 * What the ring goes around: the part itself where a ring fits outside it,
	 * otherwise the nearest block around it where one does. A long "You said"
	 * fills a scrolling window edge to edge, and that window fades its foot
	 * with a mask, which would hide a ring of its own, so the ring goes around
	 * the window's block (its label and the window).
	 */
	function ringTargetFor(part: HTMLElement): HTMLElement {
		let target = part;

		while (target.parentElement) {
			if (getComputedStyle(target).maskImage !== 'none') {
				target = target.parentElement;
				continue;
			}

			const clip = clippingAncestorOf(target);
			if (!clip) return target;

			const targetBox = target.getBoundingClientRect();
			const clipBox = clip.getBoundingClientRect();
			const roomLeft = targetBox.left - clipBox.left;
			const roomRight = clipBox.right - targetBox.right;
			if (roomLeft >= RING_ROOM_PX && roomRight >= RING_ROOM_PX) return target;

			target = clip;
		}

		return part;
	}

	/** The ring: on the selected part only, for as long as it is selected. */
	$effect(() => {
		const part = selection?.element;
		if (!part) return;

		const ringed = ringTargetFor(part);
		ringed.setAttribute(SELECTED_ATTRIBUTE, '');
		return () => ringed.removeAttribute(SELECTED_ATTRIBUTE);
	});

	onMount(() => {
		document.addEventListener('click', pickOnTap, true);
		const clearOnEscape = (event: KeyboardEvent) => {
			if (event.key === 'Escape' && selection) selection = null;
		};
		document.addEventListener('keydown', clearOnEscape);
		return () => {
			document.removeEventListener('click', pickOnTap, true);
			document.removeEventListener('keydown', clearOnEscape);
		};
	});

	/** Back to Settings: the page it came from, or Settings itself when the preview was opened directly. */
	function done(): void {
		if (hasPageBehind()) history.back();
		else void goto(`${pageHref('/settings')}#text-size`, { replace: true });
	}
	// Android Back does the same when there is no page behind (it would go to Practice otherwise).
	closeOnBack(() => !hasPageBehind(), done);

	const partItems = $derived<MenuItem[]>(
		TEXT_SECTIONS.map((candidate) => ({
			value: candidate.id,
			label: candidate.label,
			description: candidate.detail,
			after: partSize,
			type: 'radio' as const,
			checked: candidate.id === selection?.section
		}))
	);
</script>

{#snippet partSize({ item }: { item: { value: unknown } })}
	{@const id = item.value as TextSectionId}
	{@const value = textScaleFor(id, variant)}
	<span class="menu-size">
		<span class="menu-figure" class:changed={value !== DEFAULT_TEXT_SCALE}>{percent(value)}</span>
		<Check size={14} class={id === selection?.section ? 'text-[var(--primary)]' : 'invisible'} aria-hidden="true" />
	</span>
{/snippet}

<!-- One row: the part (and, under its name, the state it is sized for), its size, Done. -->
<div class="size-control" role="group" aria-label="Text size">
	<div class="control-part">
		<Menu items={partItems} placement="bottom-start" onSelect={(item) => selectFromMenu(item.value as TextSectionId)}>
			{#snippet trigger(props)}<Button
				{...props}
				variant="text"
				class="part-picker"
				aria-label={section ? `Part: ${section.label}, sized for ${scopeInFull}. Choose another part` : 'Choose a part to size'}
				title={section ? `${section.label}: sizes for ${scopeInFull}` : undefined}
			>
				<span class="part-text">
					<span class="part-name">{section?.label ?? 'Parts'}</span>
					{#if section}<span class="control-scope">{scope}</span>{/if}
				</span>
				<ChevronDown size={14} class="shrink-0" />
			</Button>{/snippet}
		</Menu>
		{#if !section}<span class="control-hint">Tap any text to size it</span>{/if}
	</div>

	{#if section && selection}
		{@const selected = selection}
		<div class="control-size">
			<Button
				variant="text"
				class="size-key"
				aria-label="Smaller"
				title="Smaller"
				disabled={scale <= TEXT_SCALE_MIN}
				onclick={() => stepTextScale(selected.section, variant, -1)}
			>
				{#snippet icon()}<AArrowDown size={16} />{/snippet}
			</Button>
			<span class="size-value" class:changed={scale !== DEFAULT_TEXT_SCALE} aria-live="polite">{percent(scale)}</span>
			<Button
				variant="text"
				class="size-key"
				aria-label="Larger"
				title="Larger"
				disabled={scale >= TEXT_SCALE_MAX}
				onclick={() => stepTextScale(selected.section, variant, 1)}
			>
				{#snippet icon()}<AArrowUp size={16} />{/snippet}
			</Button>
			<Button
				variant="text"
				class="size-key size-reset"
				aria-label={`Reset ${section.label} to 100%`}
				title="Back to 100%"
				disabled={scale === DEFAULT_TEXT_SCALE}
				onclick={() => setTextScale(selected.section, variant, DEFAULT_TEXT_SCALE)}
			>
				{#snippet icon()}<RotateCcw size={16} />{/snippet}
			</Button>
		</div>
	{/if}

	<Button variant="primary" class="control-done" onclick={done}>Done</Button>
</div>

<style>
	/*
	 * The ring on the selected part, drawn just outside it so no letter is
	 * covered. A part with no room around it is ringed on the block around
	 * it instead (ringTargetFor). Under a mouse
	 * pointer, a part takes a faint wash: no line to be cut by a window.
	 */
	:global(.text-size-canvas [data-text-section]) {
		cursor: pointer;
	}
	@media (hover: hover) {
		:global(.text-size-canvas [data-text-section]:hover:not([data-text-size-selected], [data-text-size-selected] *)) {
			border-radius: 4px;
			background-color: color-mix(in srgb, var(--foreground) 5%, transparent);
		}
	}
	:global(.text-size-canvas [data-text-size-selected]) {
		outline: 2px solid var(--primary);
		outline-offset: 2px;
		border-radius: 4px;
	}

	/* Phones: the control floats where the take card's header is, so the takes start under it. */
	@media (max-width: 640px) {
		:global(.text-size-canvas .attempt-stage) {
			padding-top: 3.5rem;
		}
	}
	/*
	 * Desktop: the control floats at the bottom left of the takes, so the card
	 * stops short of it (the stage's own floor, raised), and the last lines of
	 * a take scroll up above the control instead of under it.
	 */
	@media (min-width: 1024px) {
		:global(.text-size-canvas div.attempt-stage) {
			--card-floor: 5rem;
		}
	}

	/*
	 * The control floats over the screen in one row: at the top on phones (the
	 * bar is at the bottom there), under the bar on tablets, at the bottom left
	 * of the takes on desktop (Feedback is on the right). Over the Feedback
	 * sheet too. A sheet of card stock lifted off the page; what is on it is
	 * flat, so there is one level of relief, not three.
	 */
	.size-control {
		position: fixed;
		top: calc(env(safe-area-inset-top) + 0.5rem);
		left: 50%;
		z-index: 80;
		display: flex;
		align-items: center;
		gap: 0.25rem;
		width: max-content;
		max-width: calc(var(--ui-vw) - 1rem);
		padding: 0.25rem;
		border-radius: var(--radius);
		background: var(--card);
		box-shadow: var(--shadow-float);
		transform: translateX(-50%);
	}
	@media (min-width: 641px) {
		.size-control {
			top: 4.25rem;
			gap: 0.5rem;
			padding: 0.25rem 0.375rem;
		}
	}
	@media (min-width: 1024px) {
		.size-control {
			top: auto;
			bottom: 1.25rem;
			left: 1.25rem;
			transform: none;
		}
	}

	.control-part {
		display: flex;
		flex: 1 1 auto;
		align-items: center;
		gap: 0.5rem;
		min-width: 0;
	}
	.control-part :global(.ui-button.part-picker) {
		gap: 0.25rem;
		min-width: 0;
		max-width: 100%;
		height: 2.5rem;
		padding-inline: 0.625rem 0.5rem;
	}
	/* The part's name, and under it the state it is sized for. */
	.part-text {
		display: grid;
		min-width: 0;
		text-align: left;
		line-height: 1rem;
	}
	.part-name {
		overflow: hidden;
		font-size: 0.8125rem;
		font-weight: 500;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.control-scope {
		overflow: hidden;
		color: var(--muted-foreground);
		font-size: 0.75rem;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.control-hint {
		padding-right: 0.25rem;
		color: var(--muted-foreground);
		font-size: 0.75rem;
		white-space: nowrap;
	}

	/* The size and its keys, set off from the part by a hairline. */
	.control-size {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		gap: 0.125rem;
		padding-left: 0.375rem;
		border-left: 1px solid var(--border);
	}
	.control-size :global(.ui-button.size-key) {
		flex-shrink: 0;
		width: var(--touch-target, 36px);
		height: var(--touch-target, 36px);
		padding: 0;
	}
	.control-size :global(.ui-button.size-reset) {
		color: var(--muted-foreground);
	}
	.size-value {
		min-width: 2.75rem;
		color: var(--muted-foreground);
		font-family: var(--font-mono);
		font-size: 0.8125rem;
		font-weight: 500;
		font-variant-numeric: tabular-nums;
		text-align: center;
	}
	.size-value.changed {
		color: var(--foreground);
	}
	.size-control :global(.ui-button.control-done) {
		flex-shrink: 0;
		height: 2.25rem;
		padding-inline: 1rem;
		font-weight: 500;
	}

	/* The parts menu: each part's size in one right-aligned column of figures. */
	.menu-size {
		display: inline-flex;
		align-items: center;
		gap: 0.375rem;
	}
	.menu-figure {
		min-width: 4ch;
		color: var(--muted-foreground);
		font-family: var(--font-mono);
		font-size: 0.75rem;
		font-variant-numeric: tabular-nums;
		text-align: right;
	}
	.menu-figure.changed {
		color: var(--foreground);
		font-weight: 500;
	}
</style>
