<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	import { onMount } from 'svelte';
	import { pageHref } from '#lib/pages.js';
	import { goto } from '$app/navigation';
	import { hydrateLatestSession } from '#lib/stores/practice.js';
	import { appSettings, setSetting } from '#lib/stores/settings.js';
	import {
		flushPromptSubmissions,
		pendingPromptSubmissions,
		promptSubmissionsAvailable,
		refreshPendingPromptSubmissions
	} from '#lib/practice/promptSubmissions.js';
	import { toast } from '#lib/stores/toast.js';
	import { importLegacyJsonBackup } from '#lib/utils/export.js';
	import { exportDatabaseCore } from '#lib/core-client/export.js';
	import SettingsSection from '#lib/components/settings/SettingsSection.svelte';
	import SettingRow from '#lib/components/settings/SettingRow.svelte';
	import RestoreDatabaseButton from '#lib/components/RestoreDatabaseButton.svelte';
	import SyncSection from '#lib/components/SyncSection.svelte';
	import Switch from '#lib/components/ui/Switch.svelte';
	import FileButton from '#lib/components/ui/FileButton.svelte';
	import { countLabel } from '#lib/utils/plural.js';
	import Button from '#lib/components/ui/Button.svelte';
	import { Download, Upload } from '@lucide/svelte';

	/*
	 * Sharing is on by default, and Settings must say so plainly (a privacy
	 * rule of the project). The hint says what is true in the state the switch
	 * is in now: what goes out while it is on, and that new prompts stay on the
	 * device while it is off.
	 */
	const SHARING_ON_HINT =
		'On by default: each prompt you generate goes to the shared prompt database with its languages, level and mode. Never recordings, transcripts, corrections, keys or a device id.';
	const SHARING_OFF_HINT =
		'Prompts you generate stay on this device. When sharing is on (the default), only the prompt, its languages, level and mode are sent.';

	const contributionsEnabled = $derived($appSettings.promptContributions);
	const contributionsHint = $derived(contributionsEnabled ? SHARING_ON_HINT : SHARING_OFF_HINT);
	const waitingToSend = $derived(
		contributionsEnabled && $pendingPromptSubmissions > 0
			? `${countLabel($pendingPromptSubmissions, 'prompt')} waiting to send`
			: null
	);

	let exporting = $state(false);
	let restoring = $state(false);

	onMount(() => {
		// Read the queue when Settings opens, so the row shows how many prompts wait to be sent.
		void refreshPendingPromptSubmissions();
	});

	function toggleContributions(): void {
		const next = !$appSettings.promptContributions;
		setSetting('promptContributions', next);
		// Re-enabling drains the outbox, but does not backfill prompts generated
		// while sharing was off: those were deliberately kept local.
		if (next) void flushPromptSubmissions();
	}

	async function exportData(): Promise<void> {
		exporting = true;
		try {
			const result = await exportDatabaseCore();
			if (result.saved) toast('Database exported');
		} catch (error) {
			toast(error instanceof Error ? error.message : 'Export failed');
		} finally {
			exporting = false;
		}
	}

	async function restoreLegacyBackup(file: File): Promise<void> {
		if (restoring) return;

		restoring = true;
		try {
			const restored = await importLegacyJsonBackup(file);
			await hydrateLatestSession();
			toast(`Restored ${countLabel(restored.sessions, 'session')} and ${countLabel(restored.attempts, 'take')}`);
			await goto(pageHref('/history'));
		} catch (error) {
			toast(error instanceof Error ? error.message : 'Restore failed');
		} finally {
			restoring = false;
		}
	}
</script>

<SettingsSection id="storage" title="Storage">
	<SettingRow label="Database" hint="Sessions, takes, corrections, recordings and cached voice audio">
		<p class="text-sm text-muted-foreground">On this device (SQLite)</p>
	</SettingRow>
	{#if promptSubmissionsAvailable}
		<SettingRow label="Share generated prompts" hint={contributionsHint}>
			<Switch checked={contributionsEnabled} label="Share generated prompts" ontoggle={toggleContributions} />
			{#snippet below()}
				{#if waitingToSend}<p class="meta mt-1.5">{waitingToSend}</p>{/if}
			{/snippet}
		</SettingRow>
	{/if}
	<SettingRow
		label="Export database"
		hint="Everything in one .sqlite file: sessions, recordings, settings and cached voices. API keys and downloaded models stay out."
	>
		<Button onclick={exportData} loading={exporting}>
			{#snippet icon()}<Download size={16} />{/snippet}
			{exporting ? 'Exporting…' : 'Export .sqlite'}
		</Button>
	</SettingRow>
	<SettingRow
		label="Restore database"
		hint="Replaces everything on this device with an onspot .sqlite backup. You confirm first."
	>
		<RestoreDatabaseButton onrestored={() => goto(pageHref('/history'))} />
	</SettingRow>
	<SettingRow
		label="Restore legacy backup"
		hint="Merges an older onspot .json export into this device. Your other sessions stay."
	>
		<FileButton accept="application/json,.json" onpick={restoreLegacyBackup} loading={restoring}>
			{#snippet icon()}<Upload size={16} />{/snippet}
			{restoring ? 'Restoring…' : 'Restore .json'}
		</FileButton>
	</SettingRow>
	<SettingRow
		label="UI sandbox"
		hint="A copy of the interface with sample data. Nothing you do there touches your sessions or settings."
	>
		<Button href="/ui-sandbox/">Open sandbox</Button>
	</SettingRow>
</SettingsSection>

<SyncSection />
