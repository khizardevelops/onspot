<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * R5 preview: the Rune (Rust) UI beside the Svelte app.
	 *
	 * The page gives the Rune wasm the same SQLite/OPFS host the Svelte core
	 * uses, installs the browser pieces it reuses (`installRuneBindings`), then
	 * starts the shell. The shell boots the core itself; this route never starts
	 * the Svelte core client.
	 */
	import { onMount } from 'svelte';
	import { installRuneBindings, type RuneShell } from '#lib/rune/bindings.js';

	/** Where `bun run rune:web` puts the wasm shell. */
	const SHELL_PATH = '/rune/app.js';

	let error = $state('');

	onMount(() => {
		let active = true;
		void (async () => {
			try {
				const { createCoreSqlHost } = await import('#lib/core-client/sqlHost.js');
				(globalThis as { onspotSqlHost?: unknown }).onspotSqlHost = await createCoreSqlHost();

				const shell = (await import(/* @vite-ignore */ SHELL_PATH)) as RuneShell;
				if (!active) return;
				await installRuneBindings(shell);
				await shell.default();
			} catch (cause) {
				error = cause instanceof Error ? cause.message : String(cause);
			}
		})();
		return () => {
			active = false;
		};
	});
</script>

<svelte:head>
	<title>onspot — Rune preview</title>
</svelte:head>

<div class="rune-preview">
	{#if error}
		<p>
			The Rune shell could not start: {error}. Build it with <code>bun run rune:web</code>.
		</p>
	{/if}
</div>

<style>
	/*
	 * Rune applies the interface scale itself, from the same stored value
	 * (`drivers/rune/driver/src/device.rs`); the root layout's CSS zoom would
	 * scale its canvas a second time.
	 */
	:global(:root:has(.rune-preview)) {
		zoom: 1;
	}

	.rune-preview {
		min-height: 100dvh;
	}

	.rune-preview p {
		margin: 2rem auto;
		max-width: 36rem;
		padding: 1rem;
		color: var(--foreground);
	}
</style>
