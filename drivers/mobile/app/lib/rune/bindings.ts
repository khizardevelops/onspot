// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * What the /rune/ page gives the Rune web shell (R5).
 *
 * The shell runs the core in its own wasm and draws the UI; everything that
 * already works in the browser stays in TypeScript and is reused here: the
 * secret store, the speech engines and read-back, the core host's capture,
 * HTTP and downloads, and the account probes. The shell reaches them through
 * `globalThis.onspot*` functions, and the page's Svelte helpers reach the
 * shell's core through an adopted `CoreClient`, so one core serves the page.
 *
 * Keys stay on this side: the shell only learns whether a slot holds a key and
 * the key's hash (`keyIdOf`, identical to the core's `key_id`).
 */

import { adoptCoreClient } from '#lib/core-client/client.js';
import { readSecret, writeSecret, type SecretName } from '#lib/core-client/secrets.js';
import type { CoreClient } from '#lib/core-client/transport.js';
import type { PingRequest, PingResponse, UiEvent } from '#lib/core-client/types.gen.js';
import { keyIdOf } from '#lib/core-client/usage.js';
import { fetchDeepSeekBalance } from '#lib/adapters/llm/deepseekBalance.js';
import { fetchElevenLabsSubscription } from '#lib/speech/tts/cloud/elevenLabsAccount.js';

/** The exports of the shell's wasm-bindgen module the page uses. */
export interface RuneShell {
	default(): Promise<unknown>;
	rune_dispatch(command: string, payload: unknown): Promise<unknown>;
}

/** The Rune Settings credential rows: the API keys, then the WebDAV login. */
type KeySlot =
	| 'groq'
	| 'deepseek'
	| 'custom'
	| 'local'
	| 'elevenlabs'
	| 'openai-tts'
	| 'webdav-username'
	| 'webdav-password';

/** The browser secret each credential row reads and writes. */
const KEY_SECRETS: Record<KeySlot, SecretName> = {
	groq: 'llm.groq',
	deepseek: 'llm.deepseek',
	custom: 'llm.custom',
	local: 'llm.local',
	elevenlabs: 'tts.elevenlabs',
	'openai-tts': 'llm.openai',
	'webdav-username': 'webdav.username',
	'webdav-password': 'webdav.password'
};

const KEY_SLOTS = Object.keys(KEY_SECRETS) as KeySlot[];

/** The accounts whose usage the monitor reads. */
type AccountProvider = 'elevenlabs' | 'deepseek';

/** One account reading in the core's `AccountReading` shape. */
interface AccountReading {
	keyId: string;
	data: unknown;
	error: string | null;
	loading: false;
	fetchedAt: number;
}

function storedKey(slot: KeySlot): string {
	return readSecret(KEY_SECRETS[slot]).trim();
}

/** Which slots hold a value. A local server usually has no key and works either way. */
function keyStatus(): Record<KeySlot, boolean> {
	const status = Object.fromEntries(KEY_SLOTS.map((slot) => [slot, Boolean(storedKey(slot))]));
	return { ...status, local: true } as Record<KeySlot, boolean>;
}

/** Each slot's key hash, `no-key` when empty. */
function keyIds(): Record<KeySlot, string> {
	return Object.fromEntries(KEY_SLOTS.map((slot) => [slot, keyIdOf(storedKey(slot))])) as Record<KeySlot, string>;
}

/** The stored WebDAV login, which the shell adds to its sync requests. */
function syncLogin(): { username: string; password: string } {
	return { username: storedKey('webdav-username'), password: readSecret(KEY_SECRETS['webdav-password']) };
}

function saveKey(slot: string, key: string): Record<KeySlot, boolean> {
	const secret = KEY_SECRETS[slot as KeySlot];
	if (!secret) throw new Error(`unknown key slot ${slot}`);
	writeSecret(secret, key);
	return keyStatus();
}

/**
 * Reads one account's usage with its stored key (the Svelte monitor's
 * `readAccount`). A refused or failed read is a reading with an error, never a
 * thrown error, so the rest of the monitor still renders.
 */
async function readAccount(provider: AccountProvider): Promise<AccountReading> {
	const key = storedKey(provider);
	const keyId = keyIdOf(key);
	try {
		const data = provider === 'elevenlabs' ? await fetchElevenLabsSubscription(key) : await fetchDeepSeekBalance(key);
		return { keyId, data, error: null, loading: false, fetchedAt: Date.now() };
	} catch (error) {
		return {
			keyId,
			data: null,
			error: error instanceof Error ? error.message : String(error),
			loading: false,
			fetchedAt: Date.now()
		};
	}
}

/** A `CoreClient` over the shell's core, for the Svelte helpers on the page. */
interface ShellClient {
	client: CoreClient;
	/** Hands a core event to the helpers that subscribed. */
	publish(event: UiEvent): void;
	/** The shell's core is up; held commands go through. */
	markReady(): void;
}

/**
 * Commands wait until the shell's core has booted, because helpers start
 * asking while the page loads. If the core never boots, the shell shows its
 * boot failure and these commands stay pending.
 */
function shellClient(shell: RuneShell): ShellClient {
	const listeners = new Set<(event: UiEvent) => void>();
	let markReady = () => {};
	const ready = new Promise<void>((resolve) => (markReady = resolve));
	const dispatch = async (command: string, payload: unknown) => {
		await ready;
		return shell.rune_dispatch(command, payload);
	};

	const client: CoreClient = {
		transport: 'wasm',
		init: () => Promise.reject(new Error('The Rune shell boots its own core.')),
		ping: (request: PingRequest = { note: null }) => dispatch('core.ping', request) as Promise<PingResponse>,
		command: <T>(command: string, payload: unknown = null) => dispatch(command, payload) as Promise<T>,
		subscribe: (listener) => {
			listeners.add(listener);
			return () => listeners.delete(listener);
		}
	};
	const publish = (event: UiEvent) => {
		for (const listener of listeners) listener(event);
	};
	return { client, publish, markReady };
}

/**
 * Installs everything the shell asks the page for; start the shell after it.
 *
 * The Rune client is adopted first, and only then do the Svelte stores load
 * (dynamically), because some of them query the core as they load.
 *
 * @param shell The loaded `/rune/app.js` module (not yet started).
 */
export async function installRuneBindings(shell: RuneShell): Promise<void> {
	const { client, publish, markReady } = shellClient(shell);
	const coreHost = import('#lib/core-client/coreHost.js').then(({ createCoreHost }) => createCoreHost(client));
	adoptCoreClient(client, coreHost);

	const [host, { playStoredAudio, speakText }, { stopAudio }, { initSettings }] = await Promise.all([
		coreHost,
		import('#lib/stores/practice.js'),
		import('#lib/stores/audio.js'),
		import('#lib/stores/settings.js')
	]);

	/** Loads the Svelte settings store from the shell's core, for read-back and capture. */
	const followSettings = () => {
		initSettings().catch((error: unknown) => console.error('[rune] settings could not be read', error));
	};

	Object.assign(globalThis, {
		onspotHostHandle: (method: string, payload: unknown) => host.handle(method, payload),
		onspotKeyStatus: keyStatus,
		onspotKeyIds: keyIds,
		onspotSaveKey: saveKey,
		onspotSyncLogin: syncLogin,
		onspotReadAccount: readAccount,
		onspotSpeakText: (text: string) => speakText(text),
		onspotPlayRecording: (attemptId: string) => playStoredAudio(attemptId),
		onspotStopAudio: () => stopAudio(),
		onspotCoreReady: () => {
			markReady();
			followSettings();
		},
		onspotCoreEvent: (event: UiEvent) => {
			publish(event);
			if (event.event === 'settings_changed') followSettings();
		}
	});
}
