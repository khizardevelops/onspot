// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * Calendar days the way a dated list names them: History's index and the
 * Insights notes write "Today", "Yesterday", a weekday within the last week,
 * then the date. One formatter, so both pages date the same session alike.
 */

const MS_PER_DAY = 86_400_000;

/** A day this many days back or more reads as a date; closer ones read as their weekday. */
const WEEKDAY_RANGE_DAYS = 7;

const weekdayName = new Intl.DateTimeFormat('en-GB', { weekday: 'long' });
const dateThisYear = new Intl.DateTimeFormat('en-GB', { weekday: 'short', day: 'numeric', month: 'short' });
const dateOtherYear = new Intl.DateTimeFormat('en-GB', { day: 'numeric', month: 'short', year: 'numeric' });
const clockTime = new Intl.DateTimeFormat('en-GB', { hour: '2-digit', minute: '2-digit' });

/**
 * Local midnight of the day a moment falls on: the key a day's entries share.
 *
 * @param moment A date, or an ISO timestamp as the core stores them.
 * @returns Epoch milliseconds of that day's start, in the device's time zone.
 */
export function startOfDay(moment: Date | string): number {
	const date = new Date(moment);

	return new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime();
}

/**
 * The name of the day a moment falls on, relative to today.
 *
 * @param moment A date, or an ISO timestamp.
 * @param now Today, for the relative names (tests pass a fixed one).
 * @returns "Today", "Yesterday", "Friday", "Thu 15 Oct", or "18 Oct 2025" for another year.
 */
export function dayLabel(moment: Date | string, now: Date = new Date()): string {
	const day = startOfDay(moment);
	// Rounded, so a day that is 23 or 25 hours long (a clock change) still counts as one.
	const daysAgo = Math.round((startOfDay(now) - day) / MS_PER_DAY);

	if (daysAgo === 0) return 'Today';
	if (daysAgo === 1) return 'Yesterday';

	const date = new Date(day);
	if (daysAgo > 1 && daysAgo < WEEKDAY_RANGE_DAYS) return weekdayName.format(date);

	const isThisYear = date.getFullYear() === now.getFullYear();
	return isThisYear ? dateThisYear.format(date) : dateOtherYear.format(date);
}

/**
 * The clock time of a moment, on the 24-hour clock.
 *
 * @param moment A date, or an ISO timestamp.
 * @returns For example "09:05" or "18:42".
 */
export function timeOfDay(moment: Date | string): string {
	return clockTime.format(new Date(moment));
}
