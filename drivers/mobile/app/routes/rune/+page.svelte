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
	import {
		readLlmKey,
		readSecret,
		writeSecret,
		type SecretName
	} from '#lib/core-client/secrets.js';
	import { playStoredAudio, speakText } from '#lib/stores/practice.js';
	import { stopAudio } from '#lib/stores/audio.js';

	let error = $state('');

	type KeySlot = 'groq' | 'deepseek' | 'custom' | 'local' | 'elevenlabs' | 'openai-tts';

	/** The Rune Settings key rows and the browser's secret names they write. */
	const KEY_SECRETS: Record<KeySlot, SecretName> = {
		groq: 'llm.groq',
		deepseek: 'llm.deepseek',
		custom: 'llm.custom',
		local: 'llm.local',
		elevenlabs: 'tts.elevenlabs',
		'openai-tts': 'llm.openai'
	};

	function keyStatus(): Record<KeySlot, boolean> {
		return {
			groq: Boolean(readLlmKey('groq')),
			deepseek: Boolean(readLlmKey('deepseek')),
			custom: Boolean(readLlmKey('custom')),
			// A local server usually has no key; the request works either way.
			local: true,
			elevenlabs: Boolean(readSecret('tts.elevenlabs')),
			'openai-tts': Boolean(readSecret('llm.openai'))
		};
	}

	function saveKey(slot: string, key: string): Record<KeySlot, boolean> {
		const name = KEY_SECRETS[slot as KeySlot];
		if (!name) throw new Error(`unknown key slot ${slot}`);
		writeSecret(name, key);
		return keyStatus();
	}

	onMount(() => {
		let active = true;
		void (async () => {
			try {
				const { createCoreSqlHost } = await import('#lib/core-client/sqlHost.js');
				const { createCoreHost } = await import('#lib/core-client/coreHost.js');
				(globalThis as { onspotSqlHost?: unknown }).onspotSqlHost = await createCoreSqlHost();

				const shellPath = '/rune/app.js';
				const shell = await import(/* @vite-ignore */ shellPath);
				if (!active) return;

				// The Rune core asks the page for speech, HTTP, files and device values
				// through the same handler the Svelte core uses. Its own commands go back
				// into the same wasm dispatcher.
				const client = {
					command: (name: string, payload: unknown) =>
						(shell as { rune_dispatch: (command: string, payload: unknown) => Promise<unknown> })
							.rune_dispatch(name, payload)
				};
				const host = createCoreHost(client as Parameters<typeof createCoreHost>[0]);
				(globalThis as { onspotHostHandle?: unknown }).onspotHostHandle = (
					method: string,
					payload: unknown
				) => host.handle(method, payload);
				(globalThis as { onspotKeyStatus?: unknown }).onspotKeyStatus = keyStatus;
				(globalThis as { onspotSaveKey?: unknown }).onspotSaveKey = saveKey;
				(globalThis as { onspotSpeakText?: unknown }).onspotSpeakText = (text: string) =>
					speakText(text);
				(globalThis as { onspotPlayRecording?: unknown }).onspotPlayRecording = (id: string) =>
					playStoredAudio(id);
				(globalThis as { onspotStopAudio?: unknown }).onspotStopAudio = () => stopAudio();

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
