<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	import { onMount } from 'svelte';
	import { Check, HardDrive, Mic, X } from '@lucide/svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import Dialog from '#lib/components/ui/Dialog.svelte';
	import { isTauri } from '#lib/platform/runtime.js';
	import { toast } from '#lib/stores/toast.js';

	/*
	 * Asks for the browser permissions onspot relies on, up front and in one
	 * place, instead of mid-task:
	 *   storage     persistent storage, so the browser never evicts the database
	 *               and (Firefox) the site is not held to the shared per-site
	 *               allowance that made `.sqlite` restores fail
	 *   microphone  recording takes
	 * Browsers only show these prompts in response to a click, so the dialog's
	 * Allow button requests both. It appears only while something is missing,
	 * and "Not now" hides it until the next launch.
	 *
	 * Storage is only asked where the browser prompts for it (Firefox family);
	 * Chromium decides persistence silently, so asking there cannot help and
	 * would nag. Firefox often grants the microphone for the visit only and
	 * keeps reporting "prompt", so a working grant is remembered here.
	 */
	type State = 'granted' | 'denied' | 'prompt' | 'unsupported';

	const LATER_KEY = 'onspot.permissions.later';
	const MIC_KEY = 'onspot.permissions.microphone';
	const firefox = typeof navigator !== 'undefined' && /firefox/i.test(navigator.userAgent);
	const tauri = isTauri();
	// The desktop and Android apps have no address bar; the OS owns the permission there.
	const howToAllow = tauri
		? 'Allow onspot to use it in your system settings, then restart the app.'
		: 'Allow it from the site permissions (the icon in the address bar), then reload.';

	let open = $state(false);
	let asking = $state(false);
	let allowButton = $state<HTMLElement | null>(null);
	let storage = $state<State>('unsupported');
	let microphone = $state<State>('unsupported');

	/** Rows the dialog shows: storage is skipped where the browser cannot prompt for it. */
	const shown = $derived([storage, microphone].filter((state) => state !== 'unsupported').length);

	/** Something the browser can still prompt for; a blocked permission can only be changed by the user. */
	const promptable = $derived(storage === 'prompt' || microphone === 'prompt');

	const missing = $derived(
		[storage, microphone].some((state) => state === 'prompt' || state === 'denied')
	);

	async function storageState(): Promise<State> {
		if (tauri || !firefox || !navigator.storage?.persist) return 'unsupported';
		try {
			return (await navigator.storage.persisted()) ? 'granted' : 'prompt';
		} catch {
			return 'unsupported';
		}
	}

	async function microphoneState(): Promise<State> {
		if (!navigator.mediaDevices?.getUserMedia) return 'unsupported';
		let state: State = 'prompt';
		try {
			const status = await navigator.permissions.query({ name: 'microphone' as PermissionName });
			state = status.state as State;
		} catch {
			// No Permissions API entry for the microphone: it has to be asked to be known.
		}
		if (state === 'prompt' && remembered(MIC_KEY)) return 'granted';
		return state;
	}

	function remembered(key: string): boolean {
		try {
			return localStorage.getItem(key) === 'granted';
		} catch {
			return false;
		}
	}

	function remember(key: string): void {
		try {
			localStorage.setItem(key, 'granted');
		} catch {
			// Storage may be disabled; the prompt may then reappear next launch.
		}
	}

	async function refresh(): Promise<void> {
		[storage, microphone] = await Promise.all([storageState(), microphoneState()]);
	}

	async function allow(): Promise<void> {
		asking = true;
		// Both requests start inside the click, while it still counts as user activation.
		const persisting =
			storage === 'prompt' ? navigator.storage.persist().catch(() => false) : Promise.resolve(true);
		const recording =
			microphone === 'prompt'
				? navigator.mediaDevices
						.getUserMedia({ audio: true })
						.then((stream) => {
							stream.getTracks().forEach((track) => track.stop());
							return true;
						})
						.catch(() => false)
				: Promise.resolve(true);
		const [persisted, heard] = await Promise.all([persisting, recording]);
		if (storage === 'prompt') storage = persisted ? 'granted' : 'denied';
		if (microphone === 'prompt') microphone = heard ? 'granted' : 'denied';
		if (heard && microphone === 'granted') remember(MIC_KEY);
		asking = false;
		open = false;
		const refused = [
			storage === 'denied' ? 'persistent storage' : null,
			microphone === 'denied' ? 'the microphone' : null
		].filter(Boolean);
		if (refused.length) {
			toast(
				`Not allowed: ${refused.join(' and ')}. ${howToAllow}`,
				10000
			);
		}
	}

	function later(): void {
		try {
			sessionStorage.setItem(LATER_KEY, '1');
		} catch {
			// Storage may be disabled; the dialog simply closes.
		}
		open = false;
	}

	onMount(() => {
		let deferred = false;
		try {
			deferred = sessionStorage.getItem(LATER_KEY) === '1';
		} catch {
			// Treat as not deferred.
		}
		if (deferred) return;
		void refresh().then(() => {
			open = missing;
		});
	});
</script>

{#snippet row(Icon: typeof Mic, title: string, detail: string, state: State)}
	{#if state !== 'unsupported'}
		<li class="permission-row">
			<Icon size={16} class="permission-icon" aria-hidden="true" />
			<div class="min-w-0 flex-1">
				<p class="text-sm font-medium">{title}</p>
				<p class="permission-detail">{detail}</p>
				{#if state === 'denied'}
					<p class="permission-blocked">Blocked. {howToAllow}</p>
				{/if}
			</div>
			{#if state === 'granted'}
				<Check size={16} class="permission-state text-[var(--good)]" aria-label="Allowed" />
			{:else if state === 'denied'}
				<X size={16} class="permission-state text-[var(--error)]" aria-label="Blocked" />
			{/if}
		</li>
	{/if}
{/snippet}

<!-- Only its own answers close it. The answer it asks for, not "Not now", takes the first focus. -->
<Dialog bind:open dismissible={false} initialFocus={() => allowButton ?? null} aria-labelledby="permissions-title">
	<div class="permissions-dialog">
		<h2 id="permissions-title" class="permissions-title">
			{shown === 1 ? 'One permission' : 'Two permissions'} before you start
		</h2>
		<p class="permissions-description">
			{#if promptable}
				{shown === 1 ? 'You will be asked to confirm.' : 'You will be asked for each.'} Nothing leaves this device.
			{:else}
				Only your browser can unblock these. Nothing leaves this device.
			{/if}
		</p>
		<ul class="permissions-list">
			{@render row(
				HardDrive,
				'Keep your data on this device',
				'Persistent storage stops the browser clearing your sessions and gives backups room to restore',
				storage
			)}
			{@render row(Mic, 'Use the microphone', 'Needed to record your spoken answers', microphone)}
		</ul>
		<div class="permissions-actions">
			{#if promptable}<Button variant="text" onclick={later}>Not now</Button>{/if}
			<Button
				bind:ref={allowButton}
				variant="primary"
				loading={asking}
				onclick={() => (promptable ? void allow() : later())}
			>
				{promptable ? 'Allow' : 'OK'}
			</Button>
		</div>
	</div>
</Dialog>

<style>
	/* The same frame as ConfirmDialog, so every dialog in onspot reads alike. */
	.permissions-dialog {
		width: min(26rem, calc(var(--ui-vw) - 3rem));
		padding: 0.25rem;
	}

	h2.permissions-title {
		margin: 0;
		font-size: 1rem;
		line-height: 1.5rem;
		font-weight: 500;
	}

	.permissions-description {
		margin-top: 0.25rem;
		color: var(--muted-foreground);
		font-size: 0.875rem;
		line-height: 1.25rem;
		text-wrap: pretty;
	}

	.permissions-list {
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
		margin-top: 1rem;
	}

	.permission-row {
		display: flex;
		align-items: flex-start;
		gap: 0.75rem;
	}

	/* Lined up with the row's title (20px line). */
	.permission-row :global(.permission-icon),
	.permission-row :global(.permission-state) {
		flex-shrink: 0;
		margin-top: 0.125rem;
	}
	.permission-row :global(.permission-icon) {
		color: var(--muted-foreground);
	}

	.permission-detail {
		color: var(--muted-foreground);
		font-size: 0.75rem;
		line-height: 1.125rem;
	}

	.permission-blocked {
		margin-top: 0.25rem;
		color: var(--error);
		font-size: 0.75rem;
		line-height: 1.125rem;
	}

	.permissions-actions {
		display: flex;
		flex-wrap: wrap;
		justify-content: flex-end;
		gap: 0.5rem;
		margin-top: 1.25rem;
	}
</style>
