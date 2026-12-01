// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * Where Ark's floating parts sit: beside their trigger, on the side asked
 * for or the other one when there is no room, slid back inside the window,
 * never larger than the room left (they scroll inside instead), and right
 * under the interface scale.
 *
 * Zag's own positioning does not know the scale (CSS `zoom` on <html>, see
 * `utils/floatingZoom.ts`): at 150 % on a phone a list opened 80 px from its
 * field. So each part hands Zag an `updatePosition` that places the element
 * itself with the zoom-aware measurements and writes `--x`/`--y` on the
 * positioner, which Zag's positioner style translates by. Zag still calls it
 * on every scroll, resize and layout shift.
 *
 * The caps go on the positioner as `--available-width`/`--available-height`
 * (in the part's own pixels) for its content's `max-width`/`max-height`, with
 * the trigger's width as `--reference-width` (a select's list is at least as
 * wide as its field).
 */
import {
	computePosition,
	flip,
	offset,
	shift,
	size,
	type ComputePositionReturn,
	type Middleware,
	type Placement,
	type ReferenceElement,
	type VirtualElement
} from '@floating-ui/dom';
import type { SelectPositioningOptions } from '@ark-ui/svelte/select';
import { cssZoomOf, zoomedPlatform } from '#lib/utils/floatingZoom.js';

/** Zag's positioning options (Ark exports their type under the select's name only). */
export type PositioningOptions = SelectPositioningOptions;

/** Space kept between a floating part and the window's edge, in px. */
const VIEWPORT_MARGIN = 12;

/** The smallest a floating part is squeezed to when there is less room, in px; it scrolls inside. */
const MIN_FLOATING_SIZE = 160;

/** How far a tooltip or a select's list sits from its trigger, in px. */
const NEAR_TRIGGER_GAP = 6;

/** How far a menu sits from its trigger, in px. */
const MENU_GAP = 8;

/**
 * The floating-ui steps for a part beside its trigger, built for a zoom:
 * the distances it measures are zoomed pixels, so every gap and margin is
 * scaled by it, and the caps it writes are divided by it back into the
 * part's own pixels.
 */
function besideTrigger(gap: number, zoom: number): Middleware[] {
	const margin = VIEWPORT_MARGIN * zoom;

	return [
		offset(gap * zoom),
		flip({ padding: margin }),
		size({
			padding: margin,
			apply({ availableWidth, availableHeight, elements, rects }) {
				const maxWidth = Math.max(MIN_FLOATING_SIZE, availableWidth / zoom);
				const maxHeight = Math.max(MIN_FLOATING_SIZE, availableHeight / zoom);
				const referenceWidth = rects.reference.width / zoom;
				elements.floating.style.setProperty('--available-width', `${maxWidth}px`);
				elements.floating.style.setProperty('--available-height', `${maxHeight}px`);
				elements.floating.style.setProperty('--reference-width', `${referenceWidth}px`);
			}
		}),
		shift({ padding: margin })
	];
}

/**
 * Places a floating part beside its anchor under the interface scale:
 * measured in zoomed pixels (`floatingZoom.ts`), written as `--x`/`--y`
 * in the part's own.
 *
 * @param anchor What the part belongs to (an element, or a virtual one: a selection's box).
 * @param floating The part's positioner.
 * @param placement The side asked for.
 * @param steps The floating-ui steps for a zoom (distances in zoomed pixels).
 * @returns Where it went: its side, and what the steps found.
 */
export async function placeUnderZoom(
	anchor: ReferenceElement,
	floating: HTMLElement,
	placement: Placement,
	steps: (zoom: number) => Middleware[]
): Promise<ComputePositionReturn> {
	const zoom = cssZoomOf(floating);
	const position = await computePosition(anchor, floating, {
		placement,
		strategy: 'absolute',
		middleware: steps(zoom),
		platform: zoomedPlatform(zoom)
	});

	floating.style.setProperty('--x', `${position.x / zoom}px`);
	floating.style.setProperty('--y', `${position.y / zoom}px`);
	return position;
}

/**
 * Ark `positioning` that places the part with `placeUnderZoom` each time
 * Zag would place it (as it opens, and on every scroll, resize and layout
 * shift around it).
 *
 * @param reference What the part belongs to, read each time it is placed.
 * @param placement The side asked for, read each time it is placed.
 * @param steps The floating-ui steps for a zoom.
 * @param onPlaced Told where the part went, each time.
 * @returns Ark's `positioning` prop.
 */
export function zoomAwarePositioning(
	reference: () => ReferenceElement | null,
	placement: () => Placement,
	steps: (zoom: number) => Middleware[],
	onPlaced?: (placed: ComputePositionReturn, floating: HTMLElement) => void
): PositioningOptions {
	return {
		placement: placement(),
		// Zag's own computation still runs (it is what keeps tracking scrolls and resizes), so it
		// is kept small: no size step of its own, and nothing it writes on the element.
		applyStyles: false,
		sizeMiddleware: false,
		// Zag follows the same element (it may not be a trigger Zag knows: a hovered title, a word).
		getAnchorElement: () => reference() as HTMLElement | VirtualElement | null,
		async updatePosition({ updatePosition: trackAndMeasure, floatingElement }) {
			await trackAndMeasure();

			const anchor = reference();
			if (!floatingElement || !anchor) return;

			const placed = await placeUnderZoom(anchor, floatingElement, placement(), steps);
			onPlaced?.(placed, floatingElement);
		}
	};
}

/**
 * A small part right next to its trigger: a tooltip, a select's list.
 *
 * @param reference The trigger (or any anchor, a virtual one included).
 * @param placement The side asked for, e.g. `bottom-end`.
 * @returns Ark's `positioning` prop.
 */
export function nearTrigger(reference: () => ReferenceElement | null, placement: Placement): PositioningOptions {
	return zoomAwarePositioning(reference, () => placement, (zoom) => besideTrigger(NEAR_TRIGGER_GAP, zoom));
}

/**
 * A menu, a little further from its trigger than a tooltip.
 *
 * @param reference The menu's trigger.
 * @param placement The side asked for, e.g. `bottom-end`.
 * @returns Ark's `positioning` prop.
 */
export function menuPlacement(reference: () => ReferenceElement | null, placement: Placement): PositioningOptions {
	return zoomAwarePositioning(reference, () => placement, (zoom) => besideTrigger(MENU_GAP, zoom));
}

/**
 * Closes a floating part when the page under it scrolls, as a native
 * dropdown does: it lives on top of the whole page, so it would otherwise
 * stay where it opened while its trigger slid away. Scrolling inside the
 * part itself (a long list) is not the page.
 *
 * @param close Closes the part.
 * @returns An attachment for the part's content element.
 */
export function closesOnPageScroll(close: () => void): (content: HTMLElement) => () => void {
	return (content) => {
		const onScroll = (event: Event) => {
			const target = event.target;
			if (target instanceof Node && content.contains(target)) return;
			close();
		};

		document.addEventListener('scroll', onScroll, { capture: true, passive: true });
		return () => document.removeEventListener('scroll', onScroll, { capture: true });
	};
}

/**
 * Closes a floating part as soon as a finger lands outside it. On touch
 * screens Zag waits for the tap's click, and by then a tapped menu or select
 * key has opened its own part, which Zag then dismisses along with this one
 * (it takes the newer part for one nested in this): tapping another menu's
 * key while a menu was open closed both.
 *
 * @param trigger The part's own trigger, which toggles it itself.
 * @param close Closes the part.
 * @returns An attachment for the part's content element.
 */
export function closesOnTouchOutside(trigger: () => Element | null, close: () => void): (content: HTMLElement) => () => void {
	return (content) => {
		const onPointerDown = (event: PointerEvent) => {
			if (event.pointerType === 'mouse') return;

			const target = event.target;
			const isInside = target instanceof Node && (content.contains(target) || trigger()?.contains(target));
			if (!isInside) close();
		};

		document.addEventListener('pointerdown', onPointerDown, { capture: true });
		return () => document.removeEventListener('pointerdown', onPointerDown, { capture: true });
	};
}
