// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * Glides an element to where a layout change moved it, instead of letting it
 * jump there.
 *
 * The take stack sits under the bar's notices (setup, errors, reminders),
 * which come and go around every take: the stack jumped up or down by a
 * notice's height in one frame. The move itself is layout and has to happen;
 * this shows it as a short slide on the compositor, starting from where the
 * element was, in the same frame the layout changed.
 */

/** How long the slide takes. */
const GLIDE_MS = 200;
/** The app's settling curve (fast start, soft landing). */
const GLIDE_EASING = 'cubic-bezier(0.22, 1, 0.36, 1)';
/** Smaller moves are rounding, not a notice coming or going. */
const MIN_SHIFT_PX = 2;

/**
 * Watches `node`'s position in its offset parent; when a resize moves it, the
 * node slides from its old position to the new one.
 *
 * @param node The element to glide (the take stack).
 * @returns The action's teardown.
 */
export function glideOnShift(node: HTMLElement): { destroy(): void } {
	const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)');
	// Layout position, which a running glide's transform does not change.
	let lastTop = node.offsetTop;

	// A notice coming or going resizes the node too, and resize callbacks run before paint.
	const observer = new ResizeObserver(() => {
		const top = node.offsetTop;
		const shift = lastTop - top;
		lastTop = top;

		if (Math.abs(shift) < MIN_SHIFT_PX || reducedMotion.matches) return;
		node.animate([{ transform: `translateY(${shift}px)` }, { transform: 'translateY(0)' }], {
			duration: GLIDE_MS,
			easing: GLIDE_EASING
		});
	});
	observer.observe(node);

	return {
		destroy() {
			observer.disconnect();
		}
	};
}
