// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * A key shows it is pressed the moment a finger, the mouse or a key comes
 * down on it, and lets go the moment it lifts, as native controls do.
 *
 * `:active` cannot carry this. On a touch screen the browser applies it only
 * after its show-press delay (Android's tap timeout, about 100 ms) or once the
 * tap is over: measured on the old buttons, under a finger held for 250 ms the
 * button looked pressed only from 300 to 433 ms, after the finger had lifted.
 * It never shows the Enter key, and it cannot be told apart from a toggle that
 * is latched on.
 *
 * So `data-pressed` goes on at `pointerdown` and comes off when the pointer
 * lifts (anywhere: a key held and slid off stays down until release, as a
 * native one does) or is cancelled, or when a finger moves past the touch
 * slop (the touch has become a scroll or a swipe). Enter and Space press it
 * from the keyboard. A latched toggle is a different state (`data-state="on"`).
 * `showsPressAtOnce` is the attachment that does this; `ui/Button` carries it.
 */
import type { Attachment } from 'svelte/attachments';
import { TOUCH_SLOP_PX } from './touch';

/** The attribute a key is drawn pressed for, while it is held. */
const PRESSED_ATTRIBUTE = 'data-pressed';
/** Keys that press a focused key from the keyboard. */
const PRESS_KEYS = new Set(['Enter', ' ']);
/** The mouse button that presses a key (the main one). */
const MAIN_MOUSE_BUTTON = 0;

/**
 * Marks the key with `data-pressed` from the moment it is pressed until it is
 * let go.
 *
 * @param key The key element.
 * @returns Removes the listeners.
 */
export const showsPressAtOnce: Attachment<HTMLElement> = (key) => {
	let pointerId: number | null = null;
	let isFinger = false;
	let startX = 0;
	let startY = 0;

	const release = () => {
		pointerId = null;
		key.removeAttribute(PRESSED_ATTRIBUTE);
		window.removeEventListener('pointerup', onPointerEnd);
		window.removeEventListener('pointercancel', onPointerEnd);
	};

	const onPointerDown = (event: PointerEvent) => {
		const isMainButton = event.pointerType !== 'mouse' || event.button === MAIN_MOUSE_BUTTON;
		const isPressable = !key.matches(':disabled') && !key.hasAttribute('data-loading');
		if (!event.isPrimary || !isMainButton || !isPressable) return;

		pointerId = event.pointerId;
		isFinger = event.pointerType !== 'mouse';
		startX = event.clientX;
		startY = event.clientY;
		key.setAttribute(PRESSED_ATTRIBUTE, '');
		// The release can happen anywhere on the page, not only over the key.
		window.addEventListener('pointerup', onPointerEnd, { passive: true });
		window.addEventListener('pointercancel', onPointerEnd, { passive: true });
	};

	const onPointerMove = (event: PointerEvent) => {
		if (!isFinger || event.pointerId !== pointerId) return;

		const travelled = Math.hypot(event.clientX - startX, event.clientY - startY);
		if (travelled > TOUCH_SLOP_PX) release();
	};

	function onPointerEnd(event: PointerEvent) {
		if (event.pointerId === pointerId) release();
	}

	const onKeyDown = (event: KeyboardEvent) => {
		if (PRESS_KEYS.has(event.key) && !key.hasAttribute('data-loading')) key.setAttribute(PRESSED_ATTRIBUTE, '');
	};

	const onKeyUp = (event: KeyboardEvent) => {
		if (PRESS_KEYS.has(event.key)) release();
	};

	const listening = { passive: true } as const;
	key.addEventListener('pointerdown', onPointerDown, listening);
	key.addEventListener('pointermove', onPointerMove, listening);
	key.addEventListener('keydown', onKeyDown, listening);
	key.addEventListener('keyup', onKeyUp, listening);
	key.addEventListener('blur', release, listening);

	return () => {
		release();
		key.removeEventListener('pointerdown', onPointerDown);
		key.removeEventListener('pointermove', onPointerMove);
		key.removeEventListener('keydown', onKeyDown);
		key.removeEventListener('keyup', onKeyUp);
		key.removeEventListener('blur', release);
	};
};
