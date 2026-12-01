// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * The app's light or dark appearance. It is resolved when this module loads,
 * before the first render, so the first frame is already in the right theme,
 * and is remembered in this browser only.
 */

import { matchSystemBars } from '#lib/platform/systemBars.js';

export type Theme = 'light' | 'dark';

const STORAGE_KEY = 'onspot.theme';

function storedTheme(): Theme {
	let stored: string | null = null;
	try {
		stored = localStorage.getItem(STORAGE_KEY);
	} catch {
		// Storage may be disabled.
	}
	if (stored === 'dark' || stored === 'light') return stored;
	return matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
}

const initialTheme = storedTheme();
let current = $state<Theme>(initialTheme);
document.documentElement.setAttribute('data-theme', initialTheme);

/**
 * The installed iOS app's status bar has dark text on a light page and light
 * text on a dark one. The meta tag is set before the first paint in app.html;
 * this keeps it right after a theme switch. The Android app's bars follow too.
 */
function syncStatusBar(next: Theme): void {
	const meta = document.querySelector<HTMLMetaElement>(
		'meta[name="apple-mobile-web-app-status-bar-style"]'
	);
	if (meta) meta.content = next === 'dark' ? 'black-translucent' : 'default';
	matchSystemBars(next === 'dark');
}

syncStatusBar(initialTheme);

/** The current appearance, readable reactively as `theme.current`. */
export const theme = {
	get current(): Theme {
		return current;
	}
};

/*
 * A switch restyles the whole page once, for the new colour tokens, and
 * nothing transitions: words no longer fade their colours (one switch once
 * started 7,316 transitions, WebKitGTK 2026-11-21), and the controls in
 * `components/ui/` only ever transition transforms. A class that turned
 * transitions off during the switch cost a second full restyle when it came
 * off, about 0.6 s on a phone with two long takes; it is gone.
 */

/** Switches to a theme and remembers it. */
export function applyTheme(next: Theme): void {
	current = next;
	document.documentElement.setAttribute('data-theme', next);
	syncStatusBar(next);
	try {
		localStorage.setItem(STORAGE_KEY, next);
	} catch {
		// Storage may be disabled.
	}
}

/**
 * Flips between light and dark, cross-fading the page where the browser can,
 * except on touch screens. A view transition snapshots the whole screen twice
 * and blends them: on a phone (Galaxy S24 FE, WebView 158) the switch waited
 * about half a second with the menu still open, then dropped frames of 150 to
 * 333 ms. There the colours change at once, in one frame.
 */
export function toggleTheme(): void {
	const next = current === 'dark' ? 'light' : 'dark';
	const reduced = matchMedia('(prefers-reduced-motion: reduce)').matches;
	const touchScreen = matchMedia('(pointer: coarse)').matches;
	const doc = document as Document & {
		startViewTransition?: (update: () => void) => { finished: Promise<void> };
	};
	const crossFade = !reduced && !touchScreen && Boolean(doc.startViewTransition);
	if (crossFade) doc.startViewTransition!(() => applyTheme(next));
	else applyTheme(next);
}
