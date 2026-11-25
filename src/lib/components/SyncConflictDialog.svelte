<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * Which copy to keep when this device and its cloud backup both have data
	 * the other lacks. Three answers, so it cannot be a ConfirmDialog: each
	 * copy shows what is known about it with its own button under it, and
	 * Cancel leaves both untouched. It reads like ConfirmDialog (same title,
	 * description and actions), and using the cloud copy is the destructive
	 * answer, filled in the error ink.
	 */
	import Button from '#lib/components/ui/Button.svelte';
	import Dialog from '#lib/components/ui/Dialog.svelte';
	import { formatBytes } from '#lib/utils/bytes.js';
	import { formatDateTime, formatLastSync } from '#lib/utils/dateTime.js';
	import type { SyncChoice, SyncComparison } from '#lib/adapters/sync/index.js';

	interface Props {
		open: boolean;
		comparison: SyncComparison | null;
		choosing: boolean;
		/** Runs with the learner's choice; the dialog is already closed. */
		onchoose: (choice: SyncChoice) => void | Promise<void>;
	}

	let { open = $bindable(), comparison, choosing, onchoose }: Props = $props();

	const isFirstSync = $derived(!comparison?.lastSyncedAt);
	const hasLocalChanges = $derived(Boolean(comparison?.hasLocalChanges));
	const title = $derived.by(() => {
		if (isFirstSync) return 'Cloud backup found';
		return hasLocalChanges ? 'Both copies changed' : 'The cloud copy changed';
	});
	const description = $derived.by(() => {
		if (isFirstSync) return 'This device has not synced with this backup before. Choose the copy to keep; the other is overwritten.';
		if (hasLocalChanges) return 'This device and the cloud backup were both changed since the last sync. Choose the copy to keep; the other is overwritten.';
		return 'The cloud backup was changed since the last sync. Keep this device’s copy, or use the cloud copy.';
	});

	const localSize = $derived(comparison?.localSize == null ? 'Size unknown' : formatBytes(comparison.localSize));
	const remoteSize = $derived(comparison?.remote?.size == null ? 'Size unknown' : formatBytes(comparison.remote.size));
	const remoteChanged = $derived.by(() => {
		const modifiedAt = comparison?.remote?.modifiedAt;
		const when = modifiedAt ? formatDateTime(modifiedAt) : null;
		return when ? `Changed ${when}` : 'Change date unknown';
	});

	const dialogId = $props.id();
	const titleId = `${dialogId}-title`;
	const descriptionId = `${dialogId}-description`;

	function choose(choice: SyncChoice): void {
		// Close first: a slow download must never leave a modal trapping the app.
		open = false;
		void onchoose(choice);
	}
</script>

<Dialog bind:open aria-labelledby={titleId} aria-describedby={descriptionId}>
	<div class="sync-conflict">
		<h2 id={titleId} class="conflict-title">{title}</h2>
		<p id={descriptionId} class="conflict-description">{description}</p>

		<div class="copies">
			<section class="copy" aria-label="This device">
				<h3 class="copy-name">This device</h3>
				<p class="meta">{localSize}</p>
				<p class="meta">{formatLastSync(comparison?.lastSyncedAt ?? null)}</p>
				<p class="copy-effect">Uploads it over the cloud backup.</p>
				<Button onclick={() => choose('upload')} disabled={choosing}>Keep this device</Button>
			</section>

			<section class="copy" aria-label="Cloud copy">
				<h3 class="copy-name">Cloud copy</h3>
				<p class="meta">{remoteSize}</p>
				<p class="meta">{remoteChanged}</p>
				<p class="copy-effect">Replaces every session, recording and setting on this device.</p>
				<Button variant="destructive" onclick={() => choose('download')} disabled={choosing}>
					Use cloud copy
				</Button>
			</section>
		</div>

		<div class="conflict-actions">
			<Button onclick={() => (open = false)} disabled={choosing}>Cancel</Button>
		</div>
	</div>
</Dialog>

<style>
	/* Two copies side by side need more room than a yes/no question; on a phone they stack. */
	.sync-conflict {
		width: min(30rem, calc(var(--ui-vw) - 3rem));
		padding: 0.25rem;
	}

	/* The title's own size, as ConfirmDialog's. */
	h2.conflict-title {
		margin: 0;
		font-size: 1rem;
		line-height: 1.5rem;
		font-weight: 500;
	}
	.conflict-description {
		margin-top: 0.25rem;
		color: var(--muted-foreground);
		font-size: 0.875rem;
		line-height: 1.25rem;
		text-wrap: pretty;
	}

	/* No boxes: the two copies are columns split by a hairline, each ending in its own answer. */
	.copies {
		display: grid;
		margin-top: 1rem;
		border-top: 1px solid var(--border);
	}
	.copy {
		display: flex;
		flex-direction: column;
		gap: 0.125rem;
		padding: 0.75rem 0;
	}
	.copy + .copy {
		border-top: 1px solid var(--border);
	}
	@media (min-width: 30rem) {
		.copies {
			grid-template-columns: 1fr 1fr;
		}
		.copy + .copy {
			padding-left: 1rem;
			border-top: 0;
			border-left: 1px solid var(--border);
		}
		.copy:first-child {
			padding-right: 1rem;
		}
	}
	h3.copy-name {
		margin: 0 0 0.125rem;
		font-size: 0.875rem;
		line-height: 1.25rem;
		font-weight: 500;
	}
	.copy-effect {
		margin: 0.375rem 0 0.75rem;
		color: var(--muted-foreground);
		font-size: 0.8125rem;
		line-height: 1.25rem;
		text-wrap: pretty;
	}
	/* Both answers sit on one line at the foot of their columns, full column width. */
	.copy :global(.ui-button) {
		width: 100%;
		margin-top: auto;
	}

	.conflict-actions {
		display: flex;
		justify-content: flex-end;
		margin-top: 0.5rem;
	}
</style>
