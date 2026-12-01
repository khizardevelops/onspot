// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * Counts with their noun ("1 session", "3 takes"). One rule for the whole app,
 * so a count never reads "1 occurrences" because one page compared against a
 * bigint and another against a number.
 */

const ENGLISH_PLURALS = new Intl.PluralRules('en');

/**
 * A count followed by its noun, singular or plural as English needs.
 * @param count How many; the core hands some counts over as `bigint`.
 * @param singular The noun for one ("session").
 * @param plural The noun for any other count; defaults to the singular plus "s".
 * @returns e.g. `countLabel(1, 'take')` → "1 take", `countLabel(3n, 'match', 'matches')` → "3 matches".
 */
export function countLabel(count: number | bigint, singular: string, plural = `${singular}s`): string {
	const amount = Number(count);
	const noun = ENGLISH_PLURALS.select(amount) === 'one' ? singular : plural;

	return `${amount.toLocaleString('en')} ${noun}`;
}
