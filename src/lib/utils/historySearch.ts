// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * The history screen's search: the matcher, and how a match is shown (the
 * title and the excerpt with the match picked out).
 *
 * `compileMatcher` was extracted from the page in P2 so `bun run
 * golden:capture` can pin the Rust port against today's behaviour, and must
 * stay as it is: literal text is escaped, regex mode is used as written, and
 * the expression is case-insensitive unless asked otherwise.
 */

/** The UI's matcher shape: a non-global expression, or a compile error. */
export interface HistoryMatcher {
	re: RegExp | null;
	error: string;
}

/** Escapes the characters JavaScript's `RegExp` treats specially. */
export function escapeRegExp(text: string): string {
	return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

/**
 * Compiles a query. An empty (or whitespace-only) query has no matcher.
 *
 * @param query The learner's search text.
 * @param options `regex` uses the text as an expression; `caseSensitive` drops the `i` flag.
 */
export function compileMatcher(
	query: string,
	options: { regex?: boolean; caseSensitive?: boolean } = {}
): HistoryMatcher {
	const raw = query.trim();
	if (!raw) return { re: null, error: '' };
	const source = options.regex ? raw : escapeRegExp(raw);
	try {
		return { re: new RegExp(source, options.caseSensitive ? '' : 'i'), error: '' };
	} catch (error) {
		return { re: null, error: error instanceof Error ? error.message : 'Invalid regular expression' };
	}
}

/**
 * What a compile error says the learner can act on: "Invalid regular
 * expression: /(proj/i: Unterminated group" becomes "unterminated group".
 * Each browser words the prefix differently; the problem is the part after
 * the last colon.
 *
 * @param message A `compileMatcher` error.
 * @returns The problem alone, in lower case, or the message itself when it has no prefix.
 */
export function regexProblem(message: string): string {
	const problem = message.split(': ').at(-1)?.trim() || message;

	return problem.charAt(0).toLowerCase() + problem.slice(1);
}

/** A text with one search match picked out; `match` is empty when nothing is marked. */
export interface MarkedText {
	before: string;
	match: string;
	after: string;
}

/**
 * Picks out the first match of a search in a text.
 *
 * @param text A session title or a transcript.
 * @param re The search's matcher; null while nothing is searched.
 * @returns The text split around its first non-empty match, or the whole text in `before`.
 */
export function markFirstMatch(text: string, re: RegExp | null): MarkedText {
	const found = re?.exec(text);
	if (!found || found[0].length === 0) return { before: text, match: '', after: '' };

	const matchEnd = found.index + found[0].length;
	return {
		before: text.slice(0, found.index),
		match: found[0],
		after: text.slice(matchEnd)
	};
}

/** The most of a take an excerpt shows; the page clamps it to one line (two on a phone). */
const EXCERPT_LENGTH = 160;

/** A match this close to the start of its take is shown from the start. */
const EXCERPT_LEAD = 24;

/**
 * The excerpt under a session's title. While searching it comes from the
 * latest take that matches, starting a few words before the match, so a hit
 * in an earlier take or deep in a long one is still in view on a phone;
 * otherwise it is the start of the latest take.
 *
 * @param transcripts The session's takes, oldest first.
 * @param re The search's matcher; null while nothing is searched.
 * @returns The excerpt, with "…" where it was cut and the match picked out.
 */
export function sessionExcerpt(transcripts: string[], re: RegExp | null): MarkedText {
	const latestFirst = [...transcripts].reverse();
	const matching = re
		? latestFirst
				.map((text) => ({ text, found: re.exec(text) }))
				.find(({ found }) => found !== null && found[0].length > 0)
		: undefined;

	if (!matching?.found) {
		const text = latestFirst[0] ?? '';
		const isCut = text.length > EXCERPT_LENGTH;
		return { before: isCut ? `${text.slice(0, EXCERPT_LENGTH)}…` : text, match: '', after: '' };
	}

	const { text, found } = matching;
	const matchStart = found.index;
	const matchEnd = matchStart + found[0].length;

	// Start at a word boundary a few words before the match, but no further back than the lead.
	const lastWordsBefore = text.slice(0, matchStart).search(/\S+\s+\S*$/);
	const wordStart = lastWordsBefore === -1 ? matchStart : lastWordsBefore;
	const excerptStart = matchStart <= EXCERPT_LEAD ? 0 : Math.max(wordStart, matchStart - EXCERPT_LEAD);
	const excerptEnd = Math.max(matchEnd, Math.min(text.length, excerptStart + EXCERPT_LENGTH));

	return {
		before: (excerptStart > 0 ? '…' : '') + text.slice(excerptStart, matchStart),
		match: text.slice(matchStart, matchEnd),
		after: text.slice(matchEnd, excerptEnd) + (excerptEnd < text.length ? '…' : '')
	};
}
