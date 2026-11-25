// SPDX-License-Identifier: AGPL-3.0-or-later

/** Dates and times as the learner's locale writes them, through `Intl`. */

const dateAndTime = new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'short' });

/**
 * A moment with its date and time, e.g. "19 Nov 2026, 23:42".
 *
 * @param value An ISO 8601 string, a timestamp in ms, or a Date.
 * @returns The formatted moment, or null when the value is not a valid date.
 */
export function formatDateTime(value: string | number | Date): string | null {
	const moment = new Date(value);
	if (Number.isNaN(moment.getTime())) return null;

	return dateAndTime.format(moment);
}

/**
 * When this device last synced with its cloud backup, said the same way in
 * Settings and in the sync dialog.
 *
 * @param lastSyncedAt The last sync as ISO 8601, or null when it never synced.
 * @returns e.g. "Last synced 19 Nov 2026, 23:42", or "Not synced yet".
 */
export function formatLastSync(lastSyncedAt: string | null): string {
	const when = lastSyncedAt ? formatDateTime(lastSyncedAt) : null;

	return when ? `Last synced ${when}` : 'Not synced yet';
}
