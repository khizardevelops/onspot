<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * Puts an onspot .sqlite backup back on this device: pick the file, confirm
	 * the replacement, then reload settings and the newest session. Used by
	 * Settings → Data and by History's empty state.
	 */
	import { Loader2, Upload } from '@lucide/svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import ConfirmDialog from '#lib/components/ConfirmDialog.svelte';
	import { toast } from '#lib/stores/toast.js';
	import type { SqliteRestoreResult } from '#lib/utils/export.js';
	import { countLabel } from '#lib/utils/plural.js';
	import { initSettings } from '#lib/stores/settings.js';
	import { hydrateLatestSession } from '#lib/stores/practice.js';
	import {
		restoreCancelCore,
		restoreConfirmCore,
		restorePickCore
	} from '#lib/core-client/export.js';

	interface Props {
		/** Button text. */
		label?: string;
		/** Runs after a confirmed backup has replaced the database. */
		onrestored?: (result: SqliteRestoreResult) => void | Promise<void>;
	}

	let { label = 'Restore .sqlite', onrestored }: Props = $props();

	/** A failed restore carries advice (storage full, what to free): long enough to read it. */
	const FAILURE_TOAST_MS = 15_000;

	let pendingName = $state<string | null>(null);
	let corePending = $state(false);
	let confirmOpen = $state(false);
	let restoring = $state(false);

	function failureMessage(error: unknown): string {
		return error instanceof Error ? error.message : 'Restore failed';
	}

	async function beginRestore(): Promise<void> {
		try {
			const { fileName } = await restorePickCore();
			if (!fileName) return;

			pendingName = fileName;
			corePending = true;
			confirmOpen = true;
		} catch (error) {
			toast(failureMessage(error), FAILURE_TOAST_MS);
		}
	}

	/** Every way out of the question (Keep current data, Escape, Back) lands here, after the dialog has closed. */
	function cancelRestore(): void {
		if (corePending) void restoreCancelCore().catch(() => undefined);
		pendingName = null;
		corePending = false;
	}

	async function restore(): Promise<void> {
		if (!corePending) return;

		// Close the confirm up front so a slow or failed import never leaves
		// the modal trapping the learner.
		confirmOpen = false;
		restoring = true;

		try {
			const result = await restoreConfirmCore();
			// The restored settings and newest session must replace the in-memory
			// copies; the core command deliberately stops before the driver reload.
			await initSettings();
			await hydrateLatestSession();
			toast(`Restored ${countLabel(result.sessions, 'session')} and ${countLabel(result.attempts, 'take')}`);
			await onrestored?.(result);
		} catch (error) {
			toast(failureMessage(error), FAILURE_TOAST_MS);
		} finally {
			restoring = false;
			pendingName = null;
			corePending = false;
		}
	}
</script>

<Button class="restore-db-button" onclick={() => void beginRestore()} disabled={restoring}>
	{#snippet icon()}
		{#if restoring}<Loader2 size={16} class="animate-spin" />{:else}<Upload size={16} />{/if}
	{/snippet}
	{restoring ? 'Restoring…' : label}
</Button>

<ConfirmDialog
	bind:open={confirmOpen}
	title="Replace this device's database?"
	description="Every session, recording and setting on this device is replaced by the backup. Export a copy first if you need the current data. API keys and downloaded models stay as they are."
	cancelLabel="Keep current data"
	confirmLabel="Replace database"
	tone="destructive"
	onconfirm={restore}
	oncancel={cancelRestore}
>
	{#if pendingName}<p class="meta backup-name">{pendingName}</p>{/if}
</ConfirmDialog>

<style>
	/* The file name is data, not prose: on its own line, in the figures face, never cut. */
	.backup-name {
		color: var(--foreground);
		overflow-wrap: anywhere;
	}
</style>
