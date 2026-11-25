// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * What every hardware design on the specimen page draws: the same keys,
 * channels, switches and readings, so the designs differ only in their look.
 * Development tool; nothing in the product imports it.
 */
import { BarChart3, History, Info, Mic, Moon, Plus, Settings2 } from '@lucide/svelte';

/** The navigation keys, as the app bar has them. */
export const NAV_KEYS = [
	{ id: 'new', label: 'New session', icon: Plus },
	{ id: 'practice', label: 'Practice', icon: Mic },
	{ id: 'history', label: 'History', icon: History },
	{ id: 'insights', label: 'Insights', icon: BarChart3 },
	{ id: 'settings', label: 'Settings', icon: Settings2 },
	{ id: 'about', label: 'About', icon: Info },
	{ id: 'theme', label: 'Dark appearance', icon: Moon }
];

/** Settings' sections: the channel selector's keys. */
export const CHANNELS = [
	{ id: 'learning', label: 'Learning' },
	{ id: 'usage', label: 'Usage' },
	{ id: 'data', label: 'Data' }
];

/** The voice equaliser's bands. */
export const EQ_BANDS = ['bass', 'mid', 'treble'] as const;
export type EqBand = (typeof EQ_BANDS)[number];

/** A knob turns through 270°, from 7 o'clock to 5 o'clock, as an amp's does. */
export const KNOB_SWEEP_DEG = 270;
/** Its scale is printed 0 to 10 around it. */
export const KNOB_NUMBERS = Array.from({ length: 11 }, (_, index) => index);

/** The pointer's angle for a value from 0 to 100, 0° being twelve o'clock. */
export function knobAngle(value: number): number {
	return -KNOB_SWEEP_DEG / 2 + (value / 100) * KNOB_SWEEP_DEG;
}

/**
 * Where a scale number sits around a knob, as percentages of its area.
 *
 * @param number The printed number, 0 to 10.
 * @param radius How far from the centre, in % of the area's width.
 */
export function scalePosition(number: number, radius = 46): { left: string; top: string } {
	const angle = ((-KNOB_SWEEP_DEG / 2 + number * (KNOB_SWEEP_DEG / 10)) * Math.PI) / 180;
	return { left: `${50 + radius * Math.sin(angle)}%`, top: `${50 - radius * Math.cos(angle)}%` };
}

/** How far a value moves per pixel of vertical drag on a knob. */
const KNOB_DRAG_RATE = 0.6;
/** How far the arrow keys step a knob. */
const KNOB_KEY_STEP = 5;

const clampValue = (value: number) => Math.max(0, Math.min(100, Math.round(value)));

/**
 * Turns a knob by dragging up or down (as amp-sim plugins do).
 *
 * @param read The knob's current value.
 * @param write Sets it.
 */
export function dragKnob(event: PointerEvent, read: () => number, write: (value: number) => void): void {
	const target = event.currentTarget as HTMLElement;
	target.setPointerCapture(event.pointerId);
	const startY = event.clientY;
	const startValue = read();
	const move = (moveEvent: PointerEvent) => write(clampValue(startValue + (startY - moveEvent.clientY) * KNOB_DRAG_RATE));
	const stop = () => {
		target.removeEventListener('pointermove', move);
		target.removeEventListener('pointerup', stop);
	};
	target.addEventListener('pointermove', move);
	target.addEventListener('pointerup', stop);
}

/** Steps a knob with the arrow keys. */
export function stepKnob(event: KeyboardEvent, read: () => number, write: (value: number) => void): void {
	const direction = { ArrowUp: 1, ArrowRight: 1, ArrowDown: -1, ArrowLeft: -1 }[event.key];
	if (!direction) return;
	event.preventDefault();
	write(clampValue(read() + direction * KNOB_KEY_STEP));
}

/** LED meters: how many segments, and which ones warm to amber and red. */
export const METER_SEGMENTS = 20;
export function ledZone(segment: number): 'green' | 'amber' | 'red' {
	if (segment >= 17) return 'red';
	if (segment >= 14) return 'amber';
	return 'green';
}
export function ledLit(segment: number, percent: number): boolean {
	return (segment + 0.5) / METER_SEGMENTS <= percent / 100;
}

/** The readings the meters show. */
export const DOWNLOAD_PERCENT = 46;
export const USAGE_PERCENT = 72;
