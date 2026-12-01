// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * The app bar as it is on screen. Each page renders its own bar (AppHeader),
 * which keeps this up to date; what floats over the page and must stay clear
 * of the bar reads it (the root layout's overlay dock, which on phones stands
 * just above the bar at the bottom of the screen).
 */
export const appBar = $state({
	/** The bar's height in CSS px, its two rows and the phone's safe area included. */
	height: 0
});
