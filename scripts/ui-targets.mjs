#!/usr/bin/env node
// SPDX-License-Identifier: AGPL-3.0-or-later

// Lists the UI and platform combinations onspot can run today, and says plainly
// which one is not built yet. `bun run ui:targets` is the discoverable entry
// point; the commands themselves stay in package.json so this file cannot drift
// from them silently.

const groups = [
	{
		title: 'Svelte UI',
		rows: [
			['web', 'bun run dev:svelte:web', 'Vite at http://localhost:5173'],
			['desktop', 'bun run dev:svelte:desktop', 'Tauri window'],
			['mobile', 'bun run dev:svelte:mobile', 'Android device or emulator']
		]
	},
	{
		title: 'Rune UI',
		rows: [
			['desktop', 'bun run dev:rune:desktop', 'native window (Rust driver, preview)'],
			['web', 'bun run dev:rune:web', 'http://localhost:5173/rune/ (preview; desktop browsers)']
		]
	}
];

const builds = [
	['Svelte web', 'bun run build:svelte:web', 'static build in build/'],
	['Svelte desktop', 'bun run build:svelte:desktop', 'Tauri installer'],
	['Svelte mobile', 'bun run build:svelte:mobile', 'signed arm64 APK'],
	['Rune desktop', 'bun run build:rune:desktop', 'drivers/rune/target/release/onspot-rune'],
	['Rune web', 'bun run rune:web:release', 'static/rune/, served at /rune/ by the web build']
];

function table(heading, rows) {
	console.log(heading);
	const width = Math.max(...rows.map((row) => row[0].length));
	for (const [target, command, note] of rows) {
		console.log(`  ${target.padEnd(width)}  ${command.padEnd(32)}  ${note}`);
	}
	console.log('');
}

console.log('onspot run targets\n');
for (const group of groups) table(group.title, group.rows);
table('Builds', builds);
