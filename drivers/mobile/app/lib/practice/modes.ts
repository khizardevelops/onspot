// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * The practice modes and the one name each goes by. The mode switch, the
 * session line, the phone's mode menu and History all say the same words, so
 * a learner never meets "Conversation" in one place and "Casual" in another.
 */
import type { RunMode } from '#lib/adapters/db/index.js';

/** Each mode's name, as the learner reads it everywhere. */
export const PRACTICE_MODE_LABEL: Readonly<Record<RunMode, string>> = {
	exam: 'Exam',
	casual: 'Casual',
	freeflow: 'Free Flow'
};

/** The modes in the order the mode switch shows them. */
export const PRACTICE_MODE_ORDER: readonly RunMode[] = ['exam', 'casual', 'freeflow'];

/**
 * Narrows a menu or tab value to a mode.
 * @param value A value read back from a control.
 * @returns The mode, or null when the value is not one.
 */
export function asPracticeMode(value: string): RunMode | null {
	return (PRACTICE_MODE_ORDER as readonly string[]).includes(value) ? (value as RunMode) : null;
}
