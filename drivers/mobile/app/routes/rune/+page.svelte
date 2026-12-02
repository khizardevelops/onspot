<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * R5 preview: the Rune (Rust) UI beside the Svelte app.
	 *
	 * The page gives the Rune wasm the same SQLite/OPFS host the Svelte core
	 * uses, then loads the Rune shell. The shell boots the core itself; this
	 * route does not start the Svelte core client.
	 */
	import { onMount } from 'svelte';

	let error = $state('');

	onMount(() => {
		let active = true;
		void (async () => {
			try {
				const { createCoreSqlHost } = await import('#lib/core-client/sqlHost.js');
				(globalThis as { onspotSqlHost?: unknown }).onspotSqlHost = await createCoreSqlHost();
				const shellPath = '/rune/app.js';
				const shell = await import(/* @vite-ignore */ shellPath);
				if (!active) return;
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
