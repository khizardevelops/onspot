// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * floating-ui under the interface scale. The scale is CSS `zoom` on the page
 * (`stores/zoom.svelte.ts`), which floating-ui 1.8 does not know: it measures
 * the trigger and the window in zoomed pixels but the floating element's own
 * size from its CSS, in unzoomed ones, and the position it returns is applied
 * in the element's own pixels, which the zoom scales again. At 125 % a take
 * card's menu opened 71 px below its button, partly off the window, and a
 * select's list 215 px to the side of its field, over the field itself.
 *
 * The fix measures everything in zoomed pixels (the element's size times the
 * zoom), and divides the result by the zoom where it is applied: see
 * `components/ui/positioning.ts`, which places every floating part this way.
 */
import { platform, type Platform } from '@floating-ui/dom';

/**
 * The zoom an element is drawn at.
 *
 * Safari reports `currentCSSZoom` only from 26.4; before that the interface
 * scale is read from the root element, the only place onspot sets a zoom.
 *
 * @param element Any element on the page.
 * @returns The zoom factor (1.25 at 125 %); 1 where none can be read.
 */
export function cssZoomOf(element: Element): number {
	const reported = (element as Element & { currentCSSZoom?: number }).currentCSSZoom;
	if (reported !== undefined) return reported;

	const rootZoom = Number.parseFloat(getComputedStyle(element.ownerDocument.documentElement).zoom);
	return Number.isFinite(rootZoom) && rootZoom > 0 ? rootZoom : 1;
}

/** floating-ui's measurements with the floating element's size in zoomed pixels, like the rest. */
export function zoomedPlatform(zoom: number): Platform {
	if (zoom === 1) return platform;
	return {
		...platform,
		async getDimensions(element) {
			const { width, height } = await platform.getDimensions(element);
			return { width: width * zoom, height: height * zoom };
		}
	};
}
