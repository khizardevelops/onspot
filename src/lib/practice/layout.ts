// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * Where Practice puts Feedback. On a wide screen, and on a phone on its side
 * (wide but short), it is a sidebar beside the takes. Elsewhere it is a sheet:
 * rising under the takes on a tablet, floating over them on a phone. A phone
 * on its side used to get the tablet's sheet, which took half of a 339 px
 * high screen and left one line of the take.
 *
 * CSS cannot read these, so PracticeScreen.svelte and FeedbackPanel.svelte
 * spell the same conditions in their media queries (search for
 * "SIDEBAR_LAYOUT"); change them together.
 */

/** Feedback is a sidebar beside the takes. */
export const SIDEBAR_LAYOUT_QUERY = '(min-width: 1024px) or ((min-width: 700px) and (max-height: 520px))';

/** Feedback is a sheet (under or over the takes): everything else. */
export const SHEET_LAYOUT_QUERY = `not (${SIDEBAR_LAYOUT_QUERY})`;

/** Screens wide enough to open the sidebar by default; on a phone on its side it waits to be opened. */
export const OPEN_SIDEBAR_BY_DEFAULT_QUERY = '(min-width: 1024px)';
