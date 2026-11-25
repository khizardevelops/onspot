// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * The Android app's status and navigation bars, kept in the app's theme.
 *
 * The bars are drawn over the window background, which Android colours by its
 * own night mode; with the app in light mode on a phone in dark mode, the
 * cream page sat between two black bars. The Android activity exposes a small
 * bridge (`SystemBars` in `MainActivity.kt`) that this tells about every
 * theme change. Elsewhere (web, desktop, iOS) there is no bridge and nothing
 * happens.
 */

/** The page's paper, as `--background` in app.css (and `onspot_paper` in the Android colours). */
const PAPER = { light: '#efeae0', dark: '#12110f' } as const;

interface SystemBarsBridge {
	follow(dark: boolean, paper: string): void;
}

/**
 * Colours the Android bars' background with the theme's paper and gives them
 * icons that read on it.
 *
 * @param dark Whether the app now shows its dark theme.
 */
export function matchSystemBars(dark: boolean): void {
	const bridge = (window as Window & { onspotSystemBars?: SystemBarsBridge }).onspotSystemBars;
	bridge?.follow(dark, dark ? PAPER.dark : PAPER.light);
}
