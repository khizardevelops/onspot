// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * One way to show a length of time, everywhere a take's time appears (the
 * recording timer, the player, the take card, Session stats, History). Each
 * screen used to have its own formatter: History rounded, the others counted
 * whole seconds, so one 24.5 s take read 0:25 in one place and 0:24 in
 * another.
 */

/** Whole seconds a length of time holds, as a clock counts them (24.9 s is 24). */
export function wholeSeconds(seconds: number): number {
	return Number.isFinite(seconds) && seconds > 0 ? Math.floor(seconds) : 0;
}

const SECONDS_PER_MINUTE = 60;
const SECONDS_PER_HOUR = 3600;

/** A count shown with two digits (`5` → `05`). */
function twoDigits(count: number): string {
	return String(count).padStart(2, '0');
}

/**
 * `m:ss` for a length of time, in whole seconds; `h:mm:ss` from an hour on
 * (Insights' practice totals).
 *
 * @param seconds The length; anything not a positive finite number reads 0:00.
 * @returns For example `0:24`, `1:05`, `12:00`, `1:02:09`.
 */
export function formatClock(seconds: number): string {
	const total = wholeSeconds(seconds);
	const hours = Math.floor(total / SECONDS_PER_HOUR);
	const minutes = Math.floor((total % SECONDS_PER_HOUR) / SECONDS_PER_MINUTE);
	const remainder = total % SECONDS_PER_MINUTE;

	if (hours > 0) return `${hours}:${twoDigits(minutes)}:${twoDigits(remainder)}`;
	return `${minutes}:${twoDigits(remainder)}`;
}
