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

	/** The steps of starting the shell, so a failure says where it happened. */
	const OPENING_DATABASE = 'opening the local database';
	const LOADING_SHELL = 'loading the Rune shell';
	const CONNECTING_SHELL = 'connecting the shell to the page';
	const STARTING_SHELL = 'starting the shell';

	/** Why the shell did not start, and during which step. */
	let failure = $state<{ step: string; reason: string } | null>(null);

	/** An error as "Name: message", the name being the useful part of a browser's bare messages. */
	function describe(cause: unknown): string {
		if (!(cause instanceof Error)) return String(cause);
		const named = cause.name && cause.name !== 'Error';
		return named ? `${cause.name}: ${cause.message}` : cause.message;
	}

	onMount(() => {
		let active = true;
		let step = OPENING_DATABASE;
		void (async () => {
			try {
				const { createCoreSqlHost } = await import('#lib/core-client/sqlHost.js');
				(globalThis as { onspotSqlHost?: unknown }).onspotSqlHost = await createCoreSqlHost();

				step = LOADING_SHELL;
				const shell = (await import(/* @vite-ignore */ SHELL_PATH)) as RuneShell;
				if (!active) return;

				step = CONNECTING_SHELL;
				await installRuneBindings(shell);

				step = STARTING_SHELL;
				await shell.default();
			} catch (cause) {
				failure = { step, reason: describe(cause) };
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
	{#if failure}
		<div class="start-failure" role="alert">
			<p>The Rune shell could not start while {failure.step}.</p>
			<p>{failure.reason}</p>
			{#if failure.step === LOADING_SHELL}
				<p>Build it with <code>bun run rune:web</code>.</p>
			{/if}
		</div>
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

	.start-failure {
		margin: 2rem auto;
		max-width: 36rem;
		padding: 1rem;
		color: var(--foreground);
	}

	.start-failure p + p {
		margin-top: 0.75rem;
	}
</style>
