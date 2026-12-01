<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script module lang="ts">
	import type { HTMLButtonAttributes } from 'svelte/elements';

	/** The attributes and handlers the tooltip puts on its trigger; spread them onto the trigger element. */
	export type TooltipTriggerProps = HTMLButtonAttributes;
</script>

<script lang="ts">
	/**
	 * A short label beside a control, on Ark's Tooltip.
	 *
	 *   <Tooltip label="History" placement="bottom">
	 *     {#snippet trigger(props)}<Button {...props} aria-label="History">…</Button>{/snippet}
	 *   </Tooltip>
	 *
	 * It opens when the pointer rests on its trigger, at once when the pointer
	 * moves along a row of them (`stores/tooltipWarmth`), never on keyboard
	 * focus alone, and not at all on a touch screen, where a tap would leave it
	 * stuck. A press, Escape, or the page scrolling closes it. It lives on top
	 * of the whole page, so a take card does not clip it.
	 *
	 * Given an `anchor` instead of a `trigger`, the caller decides when it shows
	 * (`open`) and which element it labels: TitleTooltips uses this for every
	 * `title` in the app.
	 */
	import { untrack, type Snippet } from 'svelte';
	import { Portal } from '@ark-ui/svelte/portal';
	import { Tooltip, useTooltip } from '@ark-ui/svelte/tooltip';
	import type { Placement } from '@floating-ui/dom';
	import { noteTooltipClosed, tooltipJustClosed, tooltipOpenDelay } from '#lib/stores/tooltipWarmth.svelte.js';
	import { closesOnPageScroll, nearTrigger } from './positioning.js';

	interface Props {
		/** What the label says. */
		label: string;
		/** The side of its control it opens on (the other side when there is no room). */
		placement?: Placement;
		/** The control it labels, given the tooltip's attributes and handlers to spread. */
		trigger?: Snippet<[TooltipTriggerProps]>;
		/** Instead of a trigger: the element it labels, shown while `open`. */
		anchor?: Element | null;
		/** With an `anchor`: whether it shows. */
		open?: boolean;
		/** With an `anchor`: asks the caller to close it (Escape, the page scrolling under it). */
		onclose?: () => void;
	}

	let { label, placement = 'bottom', trigger, anchor = null, open = false, onclose }: Props = $props();

	const tooltipId = $props.id();
	const triggerId = `${tooltipId}-trigger`;
	const isAnchored = $derived(anchor !== null);

	const tooltip = useTooltip(() => ({
		id: tooltipId,
		ids: { trigger: triggerId },
		open: isAnchored ? open : undefined,
		openDelay: tooltipOpenDelay(),
		closeDelay: 0,
		positioning: nearTrigger(() => anchor ?? document.getElementById(triggerId), placement),
		onOpenChange({ open: next }: { open: boolean }) {
			if (!next) onclose?.();
		}
	}));

	/** The trigger's props, less the one that opens the label on keyboard focus: a label is for the pointer. */
	const triggerProps = $derived.by(() => {
		const props: TooltipTriggerProps = { ...tooltip().getTriggerProps() };
		delete props.onfocusin;
		return props;
	});

	// Closing starts the moment in which the next label along the row opens at once.
	let wasOpen = false;
	$effect(() => {
		const isOpen = tooltip().open;
		if (wasOpen && !isOpen) noteTooltipClosed();
		wasOpen = isOpen;
	});

	/** A label taking over from its neighbour's, which is still fading out, comes in faster. */
	function marksTakeOver(content: HTMLElement): void {
		if (untrack(tooltipJustClosed)) content.dataset.takeOver = 'true';
	}
</script>

<Tooltip.RootProvider value={tooltip} lazyMount unmountOnExit>
	{@render trigger?.(triggerProps)}
	<Portal>
		<Tooltip.Positioner class="tooltip-positioner">
			<Tooltip.Content class="tooltip" {@attach marksTakeOver} {@attach closesOnPageScroll(() => onclose?.())}>
				{label}
			</Tooltip.Content>
		</Tooltip.Positioner>
	</Portal>
</Tooltip.RootProvider>

<style>
	/* Above the page's own layers (Zag's positioner takes its layer from this variable). */
	:global(.tooltip-positioner) {
		--z-index: 1000;
		pointer-events: none;
	}
	/* A small slip of card, wrapped rather than one long line across the window. */
	:global(.tooltip) {
		max-width: min(18rem, var(--available-width));
		padding: 0.25rem 0.5rem;
		border-radius: var(--radius-tag);
		background-color: var(--card);
		box-shadow: var(--shadow-float);
		color: var(--foreground);
		font-size: 0.75rem;
		line-height: 1rem;
		text-wrap: pretty;
	}
	:global(.tooltip[data-state='open']) {
		animation: tooltip-in var(--motion-tooltip-in) var(--motion-ease-sine-out);
	}
	:global(.tooltip[data-state='open'][data-take-over]) {
		animation-duration: var(--motion-tooltip-hop);
	}
	:global(.tooltip[data-state='closed']) {
		animation: tooltip-out var(--motion-tooltip-out) var(--motion-ease-sine-out) forwards;
	}
	@keyframes -global-tooltip-in {
		from {
			opacity: 0;
		}
	}
	@keyframes -global-tooltip-out {
		to {
			opacity: 0;
		}
	}
</style>
