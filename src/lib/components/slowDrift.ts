// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * Moves an element's CSS animations on a few times a second instead of every
 * frame.
 *
 * The Practice glare drifts over 38–52 s cycles, well under a pixel per frame.
 * Running as ordinary CSS animations it had WebKitGTK composite the whole
 * window 60 times a second: about half a core with nothing happening
 * (2026-11-21), and every other animation on the page competed with it. Its
 * CSS keeps the keyframes but holds the animations paused; this action moves
 * their clocks on in steps too small to see, and nothing is redrawn between
 * steps.
 */

/**
 * Steps per second. The glare moves about two pixels a second (measured on the
 * Practice page), so a step moves a soft, 24rem-wide blob by about one pixel.
 * Each step costs one composite of the window: four a second still used 14% CPU.
 */
const STEPS_PER_SECOND = 2;

/**
 * Advances every animation on `node` (paused by its CSS) by the time that has
 * passed, `STEPS_PER_SECOND` times a second, while the page is visible.
 *
 * @param node The animated element.
 * @returns The action's teardown.
 */
export function slowDrift(node: HTMLElement): { destroy(): void } {
	const startedAt = performance.now();

	/*
	 * Asking an element for its animations, or for one's play state, brings its
	 * style up to date first, so asking at every step restyled whatever was
	 * pending (the whole page after a theme switch) inside this timer. They are
	 * asked for once, and again after the element's class or style changes,
	 * which is what can swap its CSS animations for others.
	 */
	let animations: Animation[] | null = null;
	const currentAnimations = (): Animation[] => {
		animations ??= node.getAnimations();
		return animations;
	};
	const animationsMayHaveChanged = new MutationObserver(() => (animations = null));
	animationsMayHaveChanged.observe(node, { attributes: true, attributeFilter: ['class', 'style'] });

	const step = () => {
		if (document.hidden) return;

		const elapsedMs = performance.now() - startedAt;
		for (const animation of currentAnimations()) {
			animation.currentTime = elapsedMs;
		}
	};

	// No step while the element mounts: its animations wait, paused at their start, for the
	// first tick, so the new page's first style pass is not forced in the middle of mounting.
	const timer = setInterval(step, 1000 / STEPS_PER_SECOND);

	return {
		destroy() {
			clearInterval(timer);
			animationsMayHaveChanged.disconnect();
		}
	};
}
