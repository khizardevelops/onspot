<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * Settings → Data → Cloud sync: where the whole-database backup goes, the
	 * account or server it goes to, and Sync now. Progress and errors show
	 * under the action that caused them.
	 */
	import { AlertTriangle, Check, Cloud, Loader2, LogOut, RefreshCw } from '@lucide/svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import TextField from '#lib/components/ui/TextField.svelte';
	import { syncMetadata } from '#lib/core-client/records.js';
	import {
		createSyncProvider,
		SyncError,
		syncNow,
		type SyncChoice,
		type SyncComparison
	} from '#lib/adapters/sync/index.js';
	import { currentRuntime } from '#lib/platform/runtime.js';
	import { webdavPassword, webdavUsername } from '#lib/stores/secrets.js';
	import { appSettings, setSetting } from '#lib/stores/settings.js';
	import { toast } from '#lib/stores/toast.js';
	import { formatLastSync } from '#lib/utils/dateTime.js';
	import SettingsSection from '#lib/components/settings/SettingsSection.svelte';
	import SettingRow from '#lib/components/settings/SettingRow.svelte';
	import SettingSelect from '#lib/components/settings/SettingSelect.svelte';
	import SecretInput from '#lib/components/settings/SecretInput.svelte';
	import SyncConflictDialog from '#lib/components/SyncConflictDialog.svelte';

	type ProviderChoice = 'off' | 'google-drive' | 'webdav';
	/** What is running; one action at a time, and only its own button shows a spinner. */
	type SyncAction = 'connect' | 'disconnect' | 'sync';
	/** The row a progress line or an error belongs under. */
	type FeedbackPlace = 'account' | 'sync';
	/**
	 * What the last attempt said about the connection: `failed` when a sync
	 * failed for a reason that may pass (the network), `rejected` when the
	 * server or account turned this device away (a failed test, an expired
	 * sign-in). Either way the saved account is no longer shown as connected;
	 * a rejection also holds Sync now until a connection succeeds again.
	 */
	type ConnectionProblem = 'failed' | 'rejected' | null;

	/** Shown on the web build after a failed test: the usual cause there that the apps never meet. */
	const CORS_HINT =
		'If the address and password are right, the server may be refusing requests from a browser (CORS). The desktop and phone apps are not affected.';

	const providerId = $derived($appSettings.syncProvider);
	const runtime = $derived(currentRuntime());
	const isMobileApp = $derived(runtime === 'android' || runtime === 'ios');
	const providerOptions = $derived([
		{ value: 'off', label: 'Off', description: 'Export and restore .sqlite files by hand' },
		{
			value: 'google-drive',
			label: 'Google Drive',
			description: isMobileApp
				? 'Not in the phone app yet: use WebDAV here for now'
				: 'An app-private folder, hidden from your normal Drive listing',
			disabled: isMobileApp
		},
		{ value: 'webdav', label: 'WebDAV', description: 'Nextcloud, ownCloud, pCloud and other WebDAV servers' }
	]);

	let runningAction = $state<SyncAction | null>(null);
	const busy = $derived(runningAction !== null);
	let accountLabel = $state<string | null>(null);
	let connectionProblem = $state<ConnectionProblem>(null);
	const showsConnected = $derived(accountLabel !== null && connectionProblem === null);
	const canSync = $derived(accountLabel !== null && connectionProblem !== 'rejected');
	let lastSyncedAt = $state<string | null>(null);
	let status = $state('');
	let errorMessage = $state('');
	let feedbackPlace = $state<FeedbackPlace>('sync');
	let conflictOpen = $state(false);
	let comparison = $state<SyncComparison | null>(null);

	/** Beside a held Sync now: what has to happen first. */
	const syncBlocker = $derived.by(() => {
		if (canSync) return null;
		if (providerId === 'webdav') return 'Test the connection first';
		return accountLabel ? 'Connect again first' : 'Connect first';
	});
	const showCorsHint = $derived(runtime === 'web' && providerId === 'webdav' && feedbackPlace === 'account');

	$effect(() => {
		// Re-read the device-local authorization and bookkeeping when the destination changes.
		providerId;
		void refreshAccount();
	});

	async function refreshAccount(): Promise<void> {
		const provider = createSyncProvider(providerId);

		accountLabel = provider?.getAccount()?.label ?? null;

		if (!provider) {
			lastSyncedAt = null;
			return;
		}

		try {
			const metadata = await syncMetadata(provider.id);
			lastSyncedAt = metadata?.lastSyncedAt ?? null;
		} catch {
			lastSyncedAt = null;
		}
	}

	function messageOf(error: unknown): string {
		return error instanceof Error ? error.message : String(error);
	}

	function startAction(action: SyncAction, place: FeedbackPlace, progress = ''): void {
		runningAction = action;
		feedbackPlace = place;
		status = progress;
		errorMessage = '';
	}

	function changeProvider(value: string): void {
		setSetting('syncProvider', value as ProviderChoice);
		status = '';
		errorMessage = '';
		accountLabel = null;
		connectionProblem = null;
		lastSyncedAt = null;
	}

	async function connect(): Promise<void> {
		const provider = createSyncProvider($appSettings.syncProvider);
		if (!provider) return;

		startAction('connect', 'account', 'Connecting…');

		try {
			const account = await provider.connect();
			accountLabel = account.label;
			connectionProblem = null;
			toast(`Connected to ${account.label}`);
		} catch (error) {
			connectionProblem = 'rejected';
			errorMessage = messageOf(error);
		} finally {
			status = '';
			runningAction = null;
			await refreshAccount().catch(() => undefined);
		}
	}

	async function disconnect(): Promise<void> {
		const provider = createSyncProvider($appSettings.syncProvider);
		if (!provider) return;

		startAction('disconnect', 'account');

		try {
			await provider.disconnect();
			accountLabel = null;
			connectionProblem = null;
			lastSyncedAt = null;
			toast('Disconnected; the cloud backup is unchanged');
		} catch (error) {
			errorMessage = messageOf(error);
		} finally {
			runningAction = null;
			await refreshAccount().catch(() => undefined);
		}
	}

	async function runSync(choice?: SyncChoice): Promise<void> {
		const provider = createSyncProvider($appSettings.syncProvider);
		if (!provider) return;

		startAction('sync', 'sync', 'Preparing…');

		try {
			const result = await syncNow(provider, choice, (message) => (status = message));
			connectionProblem = null;

			if (result.decision === 'needs-choice') {
				comparison = result.comparison;
				conflictOpen = true;
				return;
			}

			if (result.decision === 'upload') toast('Backup uploaded to the cloud');
			else if (result.decision === 'download') toast('Cloud backup restored');
			else toast('This device and the cloud backup are already in sync');
		} catch (error) {
			// An expired sign-in or a refused password needs a new connection; anything else may pass.
			connectionProblem = error instanceof SyncError && error.needsReconnect ? 'rejected' : 'failed';
			errorMessage = messageOf(error);
		} finally {
			status = '';
			runningAction = null;
			// A failed token or a replaced database can change what is connected.
			await refreshAccount().catch(() => undefined);
		}
	}

	function updateSetting(key: 'webdavUrl' | 'webdavPath', event: Event): void {
		setSetting(key, (event.target as HTMLInputElement).value);
	}
</script>

{#snippet feedback(place: FeedbackPlace)}
	{#if feedbackPlace === place && (status || errorMessage)}
		<div class="sync-feedback" role="status">
			{#if status}
				<p class="feedback-line text-muted-foreground"><Loader2 size={14} class="animate-spin" />{status}</p>
			{/if}
			{#if errorMessage}
				<p class="feedback-line text-[var(--error)]">
					<AlertTriangle size={14} class="mt-0.5" />
					<span class="feedback-message">{errorMessage}</span>
				</p>
				{#if showCorsHint}<p class="feedback-hint">{CORS_HINT}</p>{/if}
			{/if}
		</div>
	{/if}
{/snippet}

{#snippet connectedTo(text: string)}
	<p class="connection-status"><Check size={14} class="connection-check" aria-hidden="true" />{text}</p>
{/snippet}

<SettingsSection id="cloud-sync" title="Cloud sync">
	<SettingRow
		label="Destination"
		for="syncProvider"
		hint="A whole-database backup in your own cloud account. Nothing passes through an onspot server."
	>
		<SettingSelect
			id="syncProvider"
			label="Cloud sync destination"
			options={providerOptions}
			value={$appSettings.syncProvider}
			onchange={changeProvider}
		/>
	</SettingRow>

	{#if providerId === 'google-drive'}
		<SettingRow
			label="Google account"
			hint={isMobileApp
				? 'Google Drive sync is not available in the phone app yet.'
				: 'Only the app-private folder is requested. The backup never appears in your normal Drive listing.'}
		>
			{#if canSync && accountLabel}
				{#if showsConnected}{@render connectedTo(`Connected as ${accountLabel}`)}{/if}
				<Button variant="text" class="small-button" onclick={disconnect} disabled={busy} loading={runningAction === 'disconnect'}>
					{#snippet icon()}<LogOut size={14} />{/snippet}
					Disconnect
				</Button>
			{:else}
				<Button onclick={connect} loading={runningAction === 'connect'} disabled={isMobileApp || busy}>
					{#snippet icon()}<Cloud size={16} />{/snippet}
					{accountLabel ? 'Connect again' : 'Connect'}
				</Button>
			{/if}
			{#snippet below()}{@render feedback('account')}{/snippet}
		</SettingRow>
	{:else if providerId === 'webdav'}
		<!-- A small form, not rows: every field on one left edge, the address as wide as the sheet. -->
		<div class="webdav-form">
			<div class="webdav-field is-wide">
				<label for="webdavUrl">Server URL</label>
				<TextField
					id="webdavUrl"
					inputmode="url"
					autocomplete="url"
					spellcheck={false}
					placeholder="https://cloud.example.com/remote.php/dav/files/you"
					value={$appSettings.webdavUrl}
					oninput={(event: Event) => updateSetting('webdavUrl', event)}
				>
					{#snippet hint(props)}<p class="field-hint" {...props()}>Your WebDAV folder's address</p>{/snippet}
				</TextField>
			</div>
			<div class="webdav-field is-wide">
				<label for="webdavPath">Backup path</label>
				<TextField
					id="webdavPath"
					spellcheck={false}
					placeholder="/onspot/onspot.sqlite"
					value={$appSettings.webdavPath}
					oninput={(event: Event) => updateSetting('webdavPath', event)}
				>
					{#snippet hint(props)}<p class="field-hint" {...props()}>Where the backup is kept inside that folder</p>{/snippet}
				</TextField>
			</div>
			<div class="webdav-field">
				<label for="webdavUsername">Username</label>
				<TextField id="webdavUsername" autocomplete="username" spellcheck={false} bind:value={$webdavUsername} />
			</div>
			<div class="webdav-field">
				<label for="webdavPassword">Password</label>
				<SecretInput id="webdavPassword" label="WebDAV password" placeholder="App password" bind:value={$webdavPassword} />
			</div>

			<div class="webdav-actions is-wide">
				<Button onclick={connect} loading={runningAction === 'connect'} disabled={busy}>
					{#snippet icon()}<Cloud size={16} />{/snippet}
					Test connection
				</Button>
				{#if showsConnected && accountLabel}{@render connectedTo(`Connected to ${accountLabel}`)}{/if}
				{#if accountLabel}
					<Button variant="text" class="small-button" onclick={disconnect} disabled={busy} loading={runningAction === 'disconnect'}>
						{#snippet icon()}<LogOut size={14} />{/snippet}
						Forget
					</Button>
				{/if}
			</div>
			<div class="is-wide">{@render feedback('account')}</div>
		</div>
	{/if}

	{#if providerId !== 'off'}
		<SettingRow
			label="Sync now"
			hint="Compares this device with the cloud copy. Uploading is safe; using the cloud copy replaces local data and always asks first."
		>
			{#if syncBlocker}
				<span class="sync-blocker">{syncBlocker}</span>
			{:else}
				<span class="meta">{formatLastSync(lastSyncedAt)}</span>
			{/if}
			<Button onclick={() => void runSync()} loading={runningAction === 'sync'} disabled={!canSync || busy}>
				{#snippet icon()}<RefreshCw size={16} />{/snippet}
				Sync now
			</Button>
			{#snippet below()}{@render feedback('sync')}{/snippet}
		</SettingRow>
	{/if}
</SettingsSection>

<SyncConflictDialog bind:open={conflictOpen} {comparison} choosing={busy} onchoose={runSync} />

<style>
	/*
	 * The WebDAV details: labels above full-width fields, one left edge. On a
	 * wide sheet the username and password share a line; the address and the
	 * path keep the whole width they need.
	 */
	.webdav-form {
		display: grid;
		gap: 1rem;
		padding-block: 1rem;
		border-bottom: 1px solid var(--border);
	}
	@container field-group (min-width: 28rem) {
		.webdav-form {
			grid-template-columns: 1fr 1fr;
			column-gap: 1rem;
		}
		.is-wide {
			grid-column: 1 / -1;
		}
	}

	.webdav-field {
		display: grid;
		gap: 0.375rem;
		min-width: 0;
	}
	.webdav-field label {
		font-size: 0.875rem;
		line-height: 1.25rem;
		font-weight: 500;
	}
	.field-hint {
		color: var(--muted-foreground);
		font-size: 0.75rem;
		line-height: 1rem;
	}

	/* Addresses and paths are read character by character: the figures face. */
	.webdav-field :global(#webdavUrl),
	.webdav-field :global(#webdavPath) {
		font-family: var(--font-mono);
		font-size: 0.8125rem;
	}
	.webdav-field :global(#webdavUrl::placeholder),
	.webdav-field :global(#webdavPath::placeholder) {
		font-family: var(--font-sans);
	}
	/* The password field fills its column here, not a row's 18rem. */
	.webdav-field :global(.secret-input) {
		width: 100%;
	}

	/* Test connection, then what it found, then Forget: left-aligned under the fields at every width. */
	.webdav-actions {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.5rem 0.75rem;
	}

	.connection-status {
		display: inline-flex;
		align-items: center;
		gap: 0.375rem;
		min-width: 0;
		color: var(--muted-foreground);
		font-size: 0.8125rem;
		line-height: 1.25rem;
		overflow-wrap: anywhere;
	}
	.connection-status :global(.connection-check) {
		flex-shrink: 0;
		color: var(--good);
	}

	.sync-blocker {
		color: var(--muted-foreground);
		font-size: 0.75rem;
		line-height: 1rem;
	}

	.sync-feedback {
		display: grid;
		gap: 0.25rem;
		padding-block: 0.5rem 0.25rem;
	}
	.feedback-line {
		display: flex;
		align-items: flex-start;
		gap: 0.375rem;
		font-size: 0.8125rem;
		line-height: 1.25rem;
	}
	.feedback-line :global(svg) {
		flex-shrink: 0;
	}
	.feedback-message {
		max-height: 10rem;
		overflow-y: auto;
		overflow-wrap: anywhere;
		white-space: pre-wrap;
	}
	.feedback-hint {
		padding-left: 1.25rem;
		color: var(--muted-foreground);
		font-size: 0.75rem;
		line-height: 1rem;
	}
</style>
