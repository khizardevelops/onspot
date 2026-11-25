<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	import { onMount } from 'svelte';
	import Tooltip from '#lib/components/ui/Tooltip.svelte';
	import { noteTooltipClosed, tooltipOpenDelay } from '#lib/stores/tooltipWarmth.svelte.js';

	/*
	 * Every `title` in the app shows as the app's own tooltip.
	 *
	 * The engine draws a `title` itself: in the Linux desktop app, WebKitGTK
	 * shows it as an unthemed black GTK tooltip beside the app's styled ones
	 * (2026-11-21), and browsers draw their own kind. While a mouse is on an
	 * element with a title, the title moves into this tooltip, so the engine
	 * has none to show, and goes back when the pointer leaves (so it still
	 * describes the element to assistive technology). An element that already
	 * has a tooltip of its own only loses the engine's duplicate. Touch has no
	 * hover, so it is left alone.
	 */

	/** Where a title waits while its element is hovered. */
	const HELD_TITLE = 'data-held-title';
	/** The element that triggers one of the app's own tooltips (`ui/Tooltip.svelte`). */
	const TOOLTIP_TRIGGER = '[data-scope="tooltip"][data-part="trigger"]';

	let target = $state<HTMLElement | null>(null);
	let text = $state('');
	let open = $state(false);
	let openTimer: ReturnType<typeof setTimeout> | undefined;

	/** Gives the hovered element its title back and closes the tooltip. */
	function release(): void {
		clearTimeout(openTimer);
		// Its tooltip goes with it at once, so the next title along the row opens without the rest.
		if (open) noteTooltipClosed();
		open = false;
		if (!target) return;

		const title = target.getAttribute(HELD_TITLE);
		if (title !== null) target.setAttribute('title', title);
		target.removeAttribute(HELD_TITLE);
		target = null;
	}

	/** Takes over the title of the element the mouse just entered. */
	function hold(element: HTMLElement, title: string): void {
		release();
		element.setAttribute(HELD_TITLE, title);
		element.removeAttribute('title');
		target = element;
		text = title;

		const hasOwnTooltip = element.closest(TOOLTIP_TRIGGER) !== null;
		if (!hasOwnTooltip) openTimer = setTimeout(() => (open = true), tooltipOpenDelay());
	}

	onMount(() => {
		const onPointerOver = (event: PointerEvent) => {
			if (event.pointerType !== 'mouse') return;

			const element = (event.target as Element | null)?.closest<HTMLElement>('[title]');
			const title = element?.getAttribute('title')?.trim();
			if (!element || !title || element === target) return;
			hold(element, title);
		};
		const onPointerOut = (event: PointerEvent) => {
			const stillInside = target?.contains(event.relatedTarget as Node | null) ?? false;
			if (!stillInside) release();
		};

		document.addEventListener('pointerover', onPointerOver, true);
		document.addEventListener('pointerout', onPointerOut, true);
		// A press acts on the element; its hint is no longer needed.
		document.addEventListener('pointerdown', release, true);
		return () => {
			document.removeEventListener('pointerover', onPointerOver, true);
			document.removeEventListener('pointerout', onPointerOut, true);
			document.removeEventListener('pointerdown', release, true);
			release();
		};
	});
</script>

{#if target}
	<Tooltip label={text} anchor={target} {open} onclose={release} />
{/if}
