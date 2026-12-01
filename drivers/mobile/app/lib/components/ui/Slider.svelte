<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script module lang="ts">
	/**
	 * What the slider is for, which decides how it is drawn:
	 *   fader  a setting moved by hand (interface scale, an equalizer band)
	 *   seek   a reading of where playback is, a thin pencil line that can be dragged
	 */
	export type SliderVariant = 'fader' | 'seek';
</script>

<script lang="ts">
	/**
	 * A slider with one thumb, on Ark UI's Slider: Ark maps the value to the
	 * thumb's place, steps it with the arrow keys (Page Up/Down for ten steps,
	 * Home/End for the ends) and names it for screen readers (`role="slider"`).
	 *
	 *   <Slider label="Interface scale" min={80} max={150} step={5} value={percent}
	 *           valueText={(value) => `${value}%`} onValueChangeEnd={apply} />
	 *
	 * `onValueChange` reports every step of a drag and every key press;
	 * `onValueChangeEnd` the value a drag let go at, and every key press.
	 * `origin="center"` fills the track from its middle to the thumb (a ±dB
	 * band), and `markers` draws a tick at each of those values (a detent).
	 * Geometry stays in here; the root exposes Ark's `data-orientation` and
	 * `data-dragging`, and `data-variant`, for the skin.
	 */
	import { Slider } from '@ark-ui/svelte/slider';

	interface Props {
		value: number;
		min: number;
		max: number;
		step?: number;
		/** The thumb's name for screen readers. */
		label: string;
		/** What a screen reader says for a value (`105%`, `+3 dB`); the number itself by default. */
		valueText?: (value: number) => string;
		origin?: 'start' | 'center';
		/** Values marked with a tick on the track. */
		markers?: number[];
		orientation?: 'horizontal' | 'vertical';
		variant?: SliderVariant;
		disabled?: boolean;
		onValueChange?: (value: number) => void;
		onValueChangeEnd?: (value: number) => void;
		class?: string;
	}

	let {
		value,
		min,
		max,
		step = 1,
		label,
		valueText,
		origin = 'start',
		markers = [],
		orientation = 'horizontal',
		variant = 'fader',
		disabled = false,
		onValueChange,
		onValueChangeEnd,
		class: className
	}: Props = $props();
</script>

<Slider.Root
	value={[value]}
	{min}
	{max}
	{step}
	{origin}
	{orientation}
	{disabled}
	aria-label={[label]}
	getAriaValueText={valueText ? (details) => valueText(details.value) : undefined}
	onValueChange={(details) => onValueChange?.(details.value[0])}
	onValueChangeEnd={(details) => onValueChangeEnd?.(details.value[0])}
>
	{#snippet asChild(rootProps)}
		<div {...rootProps()} class={['slider', className]} data-variant={variant}>
			<Slider.Control>
				<Slider.Track>
					<Slider.Range />
				</Slider.Track>
				{#if markers.length > 0}
					<Slider.MarkerGroup>
						{#each markers as marker (marker)}<Slider.Marker value={marker} />{/each}
					</Slider.MarkerGroup>
				{/if}
				<Slider.Thumb index={0}>
					<Slider.HiddenInput />
				</Slider.Thumb>
			</Slider.Control>
		</div>
	{/snippet}
</Slider.Root>

<style>
	.slider {
		--slider-thickness: 0.5rem;
		--slider-thumb-size: 1.125rem;
		min-width: 0;
	}
	.slider[data-variant='seek'] {
		--slider-thickness: 0.25rem;
		--slider-thumb-size: 0.875rem;
		--slider-height: 1rem;
	}

	/* The track, its fill and the ticks share one cell, so a tick sits on the track whatever its height. */
	.slider :global([data-part='control']) {
		display: grid;
		align-items: center;
		min-height: var(--slider-height, 2.25rem);
		cursor: pointer;
	}
	.slider :global([data-part='track']),
	.slider :global([data-part='marker-group']) {
		grid-area: 1 / 1;
	}
	.slider :global([data-part='track']) {
		position: relative;
		height: var(--slider-thickness);
		border-radius: var(--slider-thickness);
		background-color: var(--well);
		box-shadow: var(--relief-inset-1);
	}
	.slider :global([data-part='range']) {
		top: 0;
		bottom: 0;
		border-radius: inherit;
		background-color: var(--primary);
	}
	.slider[data-variant='seek'] :global([data-part='range']) {
		background-color: var(--muted-foreground);
	}

	.slider :global([data-part='marker']) {
		top: -0.3125rem;
		width: 2px;
		height: 0.625rem;
		border-radius: 1px;
		background-color: var(--border-strong);
	}

	/* The thumb: a small disc of key stock, with the keyboard's ring and an invisible ring a fingertip can find. */
	.slider :global([data-part='thumb']) {
		top: calc(50% - var(--slider-thumb-size) / 2);
		width: var(--slider-thumb-size);
		height: var(--slider-thumb-size);
		border: 1px solid var(--key-line);
		border-radius: 50%;
		background-color: var(--key);
		box-shadow: var(--relief-raised-1);
		cursor: grab;
	}
	.slider[data-variant='seek'] :global([data-part='thumb']) {
		border-color: var(--muted-foreground);
		background-color: var(--muted-foreground);
	}
	.slider :global([data-part='thumb'][data-dragging]) {
		cursor: grabbing;
	}
	.slider :global([data-part='thumb']:focus-visible) {
		outline: 2px solid var(--ring);
		outline-offset: 2px;
	}
	.slider :global([data-part='control'][data-disabled]) {
		cursor: default;
		opacity: 0.5;
	}
	@media (pointer: coarse) {
		.slider :global([data-part='thumb'])::after {
			content: '';
			position: absolute;
			inset: 50% auto auto 50%;
			width: var(--touch-target);
			height: var(--touch-target);
			translate: -50% -50%;
		}
	}

	/* Upright: the same parts turned a quarter, the track standing in its cell. */
	.slider[data-orientation='vertical'] :global([data-part='control']) {
		justify-items: center;
		min-height: 0;
		height: 100%;
	}
	.slider[data-orientation='vertical'] :global([data-part='track']) {
		width: var(--slider-thickness);
		height: 100%;
	}
	.slider[data-orientation='vertical'] :global([data-part='range']) {
		left: 0;
		right: 0;
	}
	.slider[data-orientation='vertical'] :global([data-part='thumb']) {
		top: auto;
		left: calc(50% - var(--slider-thumb-size) / 2);
	}
</style>
