<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * A modal dialog, on Ark's Dialog: a sheet over a dimmed page that holds
	 * the focus until it closes, then gives it back where it was.
	 *
	 *   <Dialog bind:open aria-labelledby="rename-title" onclose={cancel}>
	 *     <h2 id="rename-title">Rename session</h2> …
	 *   </Dialog>
	 *
	 * Escape, a press on the dimmed page and Android's Back close it (unless it
	 * is not `dismissible`: a question that must be answered with its own
	 * buttons), and `onclose` hears about it. It rises a little as it fades in,
	 * and leaves faster, fading only. The page under it does not scroll.
	 */
	import type { Snippet } from 'svelte';
	import { Dialog } from '@ark-ui/svelte/dialog';
	import { Portal } from '@ark-ui/svelte/portal';
	import { closeOnBack } from '#lib/platform/backButton.svelte.js';

	interface Props {
		/** Whether the dialog shows; it sets this false when it closes itself. */
		open: boolean;
		/** Runs after the dialog closed itself (Escape, the dimmed page, Back). */
		onclose?: () => void;
		/** Escape, the dimmed page and Back close it; false for a question only its buttons answer. */
		dismissible?: boolean;
		/** What takes the focus as it opens (by default its first control). */
		initialFocus?: () => HTMLElement | null;
		/** The id of its title. */
		'aria-labelledby'?: string;
		/** The id of the text that says what it is about. */
		'aria-describedby'?: string;
		/** Classes for the sheet (its width, its padding). */
		class?: string;
		children: Snippet;
	}

	let {
		open = $bindable(),
		onclose,
		dismissible = true,
		initialFocus,
		'aria-labelledby': labelledBy,
		'aria-describedby': describedBy,
		class: className,
		children
	}: Props = $props();

	function closeItself(): void {
		open = false;
		onclose?.();
	}

	closeOnBack(() => open && dismissible, closeItself);
</script>

<Dialog.Root
	{open}
	onOpenChange={({ open: next }) => {
		if (!next) closeItself();
	}}
	closeOnEscape={dismissible}
	closeOnInteractOutside={dismissible}
	initialFocusEl={initialFocus}
	lazyMount
	unmountOnExit
>
	<Portal>
		<Dialog.Backdrop class="dialog-backdrop" />
		<Dialog.Positioner class="dialog-positioner">
			<Dialog.Content class={['dialog', className]} aria-labelledby={labelledBy} aria-describedby={describedBy}>
				{@render children()}
			</Dialog.Content>
		</Dialog.Positioner>
	</Portal>
</Dialog.Root>

<style>
	:global(.dialog-backdrop) {
		position: fixed;
		inset: 0;
		z-index: 1100;
		background-color: var(--dialog-backdrop);
	}
	:global(.dialog-positioner) {
		position: fixed;
		inset: 0;
		z-index: 1100;
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 1rem;
	}

	/* A sheet of card on the desk, never larger than the window (it scrolls inside then). */
	:global(.dialog) {
		max-width: 100%;
		max-height: 100%;
		padding: 0.625rem 1rem;
		overflow-y: auto;
		border-radius: var(--radius-dialog);
		background-color: var(--card);
		box-shadow: var(--shadow-float);
		color: var(--foreground);
		outline: none;
	}

	:global(.dialog[data-state='open']) {
		animation: dialog-in var(--motion-dialog-in) var(--motion-ease-quart-out);
	}
	:global(.dialog[data-state='closed']) {
		animation: dialog-fade-out var(--motion-dialog-out) var(--motion-ease-in) forwards;
	}
	:global(.dialog-backdrop[data-state='open']) {
		animation: dialog-fade-in var(--motion-dialog-in) var(--motion-ease-quart-out);
	}
	:global(.dialog-backdrop[data-state='closed']) {
		animation: dialog-fade-out var(--motion-dialog-out) var(--motion-ease-in) forwards;
	}
	@keyframes -global-dialog-in {
		from {
			opacity: 0;
			scale: var(--dialog-start-scale);
		}
	}
	@keyframes -global-dialog-fade-in {
		from {
			opacity: 0;
		}
	}
	@keyframes -global-dialog-fade-out {
		to {
			opacity: 0;
		}
	}
</style>
