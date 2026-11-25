// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * A correction shown where the learner made it: the sentence of the take it
 * came from, with the slip in place. Insights shows each occurrence of a
 * recurring mistake this way, so it reads as the learner's own words, marked
 * as the attempt card marks them, rather than as two loose phrases.
 */

import { clauseSpans, sentenceSpans, type TextSpan } from './segments';

/** A sentence longer than this (in characters) is cut down to the clauses around the slip. */
const LONG_CONTEXT_CHARS = 220;

/** Characters kept on each side of the slip when even its clauses are too long. */
const WINDOW_SIDE_CHARS = 70;

/** The words a correction is about, and where it says they are in the take. */
export interface SlipSource {
	/** The words as said; empty when the fix adds a missing word. */
	original: string;
	/** Offsets of `original` in the take, when the core kept them. */
	start: number | null;
	end: number | null;
}

/** A slip inside its sentence; `before` and `after` carry a "…" where the sentence was cut. */
export interface SlipInContext {
	before: string;
	said: string;
	after: string;
}

/**
 * Where a correction's words are in its take: at the stored offsets while
 * they still point at those words, otherwise where the words first occur.
 * Restored and older takes have no offsets, and an offset counted in another
 * unit (the core counts characters, JavaScript UTF-16 units) can drift.
 */
function locateSlip(transcript: string, slip: SlipSource): TextSpan | null {
	const { original, start, end } = slip;
	const hasOffsets = start !== null && end !== null && start >= 0 && start <= end && end <= transcript.length;
	if (hasOffsets && transcript.slice(start, end) === original) return { start, end };

	if (!original.trim()) return null;

	const exactAt = transcript.indexOf(original);
	if (exactAt !== -1) return { start: exactAt, end: exactAt + original.length };

	// The recogniser and the corrector may capitalise the first word differently.
	const caselessAt = transcript.toLocaleLowerCase().indexOf(original.toLocaleLowerCase());
	if (caselessAt !== -1) return { start: caselessAt, end: caselessAt + original.length };

	return null;
}

/** The smallest span that covers every span in `spans` touching `slip`, or null when none does. */
function spansAround(spans: TextSpan[], slip: TextSpan): TextSpan | null {
	const touching = spans.filter((span) => span.start <= slip.end && span.end >= slip.start);
	if (touching.length === 0) return null;

	return { start: touching[0].start, end: touching.at(-1)!.end };
}

/** Up to `WINDOW_SIDE_CHARS` on each side of the slip, inside `limit`, cut at spaces so no word is split. */
function windowAround(transcript: string, slip: TextSpan, limit: TextSpan): TextSpan {
	let start = Math.max(limit.start, slip.start - WINDOW_SIDE_CHARS);
	let end = Math.min(limit.end, slip.end + WINDOW_SIDE_CHARS);

	if (start > limit.start) {
		const nextSpace = transcript.indexOf(' ', start);
		if (nextSpace !== -1 && nextSpace < slip.start) start = nextSpace + 1;
	}
	if (end < limit.end) {
		const previousSpace = transcript.lastIndexOf(' ', end);
		if (previousSpace > slip.end) end = previousSpace;
	}

	return { start, end };
}

/**
 * The sentence a correction's words were said in, cut down around them when
 * it is long.
 *
 * @param transcript The take, as recognised.
 * @param slip The correction's words and their stored offsets.
 * @returns The context split around the slip, or null when the words are not in the take.
 */
export function slipInContext(transcript: string, slip: SlipSource): SlipInContext | null {
	const slipSpan = locateSlip(transcript, slip);
	if (!slipSpan) return null;

	const sentence = spansAround(sentenceSpans(transcript), slipSpan) ?? slipSpan;
	let context = sentence;

	if (context.end - context.start > LONG_CONTEXT_CHARS) {
		context = spansAround(clauseSpans(transcript, sentence), slipSpan) ?? context;
	}
	if (context.end - context.start > LONG_CONTEXT_CHARS) {
		context = windowAround(transcript, slipSpan, sentence);
	}

	const isCutBefore = context.start > sentence.start;
	const isCutAfter = context.end < sentence.end;

	return {
		before: (isCutBefore ? '…' : '') + transcript.slice(context.start, slipSpan.start),
		said: transcript.slice(slipSpan.start, slipSpan.end),
		after: transcript.slice(slipSpan.end, context.end) + (isCutAfter ? '…' : '')
	};
}
