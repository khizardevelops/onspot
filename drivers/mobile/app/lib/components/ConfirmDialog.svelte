<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * A question that must be answered before something happens: a title, what
	 * will happen, and two buttons. Every confirm in onspot uses it (delete a
	 * session, throw a take away, replace the database, rename), so they read
	 * and answer alike. It is the app's dialog (`ui/Dialog.svelte`) with a
	 * title, a description and the two answers.
	 *
	 * It is a form: Enter confirms, as it does in a native dialog, which is what
	 * a rename field needs. Android Back and Escape cancel.
	 */
	import type { Snippet } from 'svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import Dialog from '#lib/components/ui/Dialog.svelte';

	interface Props {
		/** Whether the dialog is showing; the dialog closes itself on cancel. */
		open: boolean;
		/** The question, e.g. "Delete this session?" */
		title: string;
		/** What answering yes will do, in a sentence or two. */
		description?: string;
		/** Anything under the description: a field to fill in, a list of what changes. */
		children?: Snippet;
		/** The safe answer, e.g. "Keep session". */
		cancelLabel?: string;
		/** The answer that acts, e.g. "Delete session". */
		confirmLabel: string;
		/** `destructive` when the action removes or replaces something the learner made. */
		tone?: 'primary' | 'destructive';
		/** Shows the action as running and stops a second press. */
		busy?: boolean;
		/** The action cannot run yet (an empty name, say). */
		confirmDisabled?: boolean;
		/** Runs on confirm; the caller closes the dialog when the work is done. */
		onconfirm: () => void | Promise<void>;
		/** Runs on any cancel (button, Escape, Back, the backdrop) after the dialog closes. */
		oncancel?: () => void;
	}

	let {
		open = $bindable(),
		title,
		description,
		children,
		cancelLabel = 'Cancel',
		confirmLabel,
		tone = 'primary',
		busy = false,
		confirmDisabled = false,
		onconfirm,
		oncancel
	}: Props = $props();

	const dialogId = $props.id();
	const titleId = `${dialogId}-title`;
	const descriptionId = `${dialogId}-description`;

	function cancel(): void {
		open = false;
		oncancel?.();
	}

	function submit(event: SubmitEvent): void {
		event.preventDefault();
		if (busy || confirmDisabled) return;
		void onconfirm();
	}
</script>

<!-- Escape, Back and the dimmed page cancel, as the Cancel button does. -->
<Dialog bind:open onclose={oncancel} aria-labelledby={titleId} aria-describedby={description ? descriptionId : undefined}>
	<form class="confirm-dialog" onsubmit={submit}>
		<h2 id={titleId} class="confirm-title">{title}</h2>
		{#if description}
			<p id={descriptionId} class="confirm-description">{description}</p>
		{/if}
		{#if children}
			<div class="confirm-body">{@render children()}</div>
		{/if}

		<div class="confirm-actions">
			<Button type="button" onclick={cancel}>{cancelLabel}</Button>
			<Button
				type="submit"
				variant={tone === 'destructive' ? 'destructive' : 'primary'}
				loading={busy}
				disabled={confirmDisabled}
			>
				{confirmLabel}
			</Button>
		</div>
	</form>
</Dialog>

<style>
	/* Wide enough that a two-line question does not wrap word by word; it still fits a phone. */
	.confirm-dialog {
		width: min(24rem, calc(var(--ui-vw) - 3rem));
		padding: 0.25rem;
	}

	h2.confirm-title {
		margin: 0;
		font-size: 1rem;
		line-height: 1.5rem;
		font-weight: 500;
	}

	.confirm-description {
		margin-top: 0.25rem;
		color: var(--muted-foreground);
		font-size: 0.875rem;
		line-height: 1.25rem;
		text-wrap: pretty;
	}

	.confirm-body {
		margin-top: 0.75rem;
	}

	.confirm-actions {
		display: flex;
		flex-wrap: wrap;
		justify-content: flex-end;
		gap: 0.5rem;
		margin-top: 1.25rem;
	}
</style>
