<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * The app's short messages ("Transcript exported"), on Ark's Toast. The
	 * toast store (`stores/toast`) stays the app-wide API; each new message is
	 * handed to Ark's toaster, which owns display, stacking, hover-pause and
	 * dismissal.
	 *
	 * Phones have their bar at the bottom, so messages come down from the top;
	 * elsewhere they rise from the bottom, above the overlay dock's cards
	 * (`lift`). Every message in the stack shows in full (a collapsed stack
	 * tucked an older, often longer, message half-hidden behind the newest),
	 * and none has a close key: they go by themselves.
	 */
	import { MediaQuery } from 'svelte/reactivity';
	import { Toast, Toaster, createToaster } from '@ark-ui/svelte/toast';
	import { toasts } from '#lib/stores/toast.js';

	interface Props {
		/** The height of the overlay dock's cards (see the root layout), in px: toasts rise above them. */
		lift?: number;
	}

	let { lift = 0 }: Props = $props();

	/** Space between the dock's top card and the lowest toast. */
	const DOCK_GAP = 8;

	/** Space between two toasts in the stack, in px. */
	const STACK_GAP = 8;

	/** Space between the stack and the window's edge (below a phone's notch). */
	const WINDOW_EDGE = {
		top: 'calc(env(safe-area-inset-top, 0px) + 1rem)',
		bottom: '1rem',
		left: '1rem',
		right: '1rem'
	};

	/** Phones (app.css's breakpoint) have their bar at the bottom, so toasts come down from the top. */
	const phoneLayout = new MediaQuery('max-width: 640px');
	const placement = $derived(phoneLayout.current ? 'top' : 'bottom');
	const liftPx = $derived(lift > 0 ? lift + DOCK_GAP : 0);

	// A toaster places its stack once, so the phone and desktop layouts each have their own.
	const toaster = $derived(createToaster({ placement, overlap: false, gap: STACK_GAP, offsets: WINDOW_EDGE }));

	let lastId = 0;

	$effect(() => {
		for (const item of $toasts) {
			if (item.id <= lastId) continue;
			lastId = item.id;
			toaster.create({ description: item.message, duration: item.durationMs });
		}
	});
</script>

{#key toaster}
	<Toaster {toaster} class="toasts" style="--toast-lift: {liftPx}px">
		{#snippet children(toast)}
			<Toast.Root class="toast">
				<Toast.Description class="toast-text">{toast().description}</Toast.Description>
			</Toast.Root>
		{/snippet}
	</Toaster>
{/key}

<style>
	/* Rising from the bottom, the stack clears the overlay dock. */
	:global(.toasts[data-side='bottom']) {
		translate: 0 calc(-1 * var(--toast-lift, 0px));
	}

	/*
	 * A slip of card lifted off the page, like a menu. Ark's toaster sets each
	 * toast's place in the stack as variables; the toast moves and fades
	 * between them.
	 */
	:global(.toast) {
		translate: var(--x) var(--y);
		scale: var(--scale);
		z-index: var(--z-index);
		height: var(--height);
		opacity: var(--opacity);
		transition:
			translate var(--motion-sheet) var(--motion-ease-out),
			scale var(--motion-sheet) var(--motion-ease-out),
			opacity var(--motion-sheet) var(--motion-ease-out);
		width: max-content;
		max-width: min(24rem, calc(var(--ui-vw) - 2rem));
		padding: 0.5rem 0.75rem;
		border-radius: var(--radius);
		background-color: var(--card);
		box-shadow: var(--shadow-float);
		color: var(--foreground);
		font-size: 0.875rem;
		line-height: 1.25rem;
	}
</style>
