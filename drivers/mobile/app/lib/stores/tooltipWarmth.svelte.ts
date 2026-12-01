// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * Whether a tooltip has only just closed. Going along a row of keys, the
 * pointer leaves one and reaches the next within moments: the next key's
 * tooltip then opens at once and replaces the last, instead of waiting for the
 * pointer to rest and popping in again after a blink of nothing.
 *
 * Reactive state rather than a timestamp: a tooltip's rest delay is read
 * inside a `$derived` (its machine's props), which only recomputes when a
 * signal changes.
 */

/** A tooltip opened this soon after another one closed counts as moving along the row. */
const NEIGHBOUR_WINDOW_MS = 300;

/**
 * How long the pointer rests on a key before its tooltip opens. Long enough
 * that a pointer on its way somewhere else sets nothing off (at 60 ms labels
 * popped up all along its path), short of the 400-600 ms libraries wait.
 */
const TOOLTIP_REST_MS = 250;

let justClosed = $state(false);
let cooling: ReturnType<typeof setTimeout> | undefined;

/** True for a moment after a tooltip closes. Reactive. */
export function tooltipJustClosed(): boolean {
	return justClosed;
}

/** How long a tooltip waits before it opens: at once when moving along a row, else the rest. Reactive. */
export function tooltipOpenDelay(): number {
	return justClosed ? 0 : TOOLTIP_REST_MS;
}

/** Records that a tooltip closed. */
export function noteTooltipClosed(): void {
	justClosed = true;
	clearTimeout(cooling);
	cooling = setTimeout(() => (justClosed = false), NEIGHBOUR_WINDOW_MS);
}
