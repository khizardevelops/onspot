<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * How far something has got (a download, a take being checked, a quota
	 * left): Ark's Progress, a track with its range filled to the value. The
	 * track is the `progressbar` (value, minimum and maximum for screen
	 * readers, and the caller's label); Ark puts the value on the root as
	 * `--percent` (0 to 100), for a skin that draws more than a width.
	 *
	 *   <Progress value={download.progress} color="var(--primary)" aria-label="Language data download progress" />
	 */
	import { Progress } from '@ark-ui/svelte/progress';

	interface Props {
		value: number;
		min?: number;
		max?: number;
		/** The fill's colour, any CSS colour; the accent by default. */
		color?: string;
		/** The bar's thickness, any CSS length. */
		height?: string;
		'aria-label'?: string;
		class?: string;
	}

	let { value, min = 0, max = 100, color = 'var(--primary)', height = '6px', 'aria-label': ariaLabel, class: className }: Props = $props();

	/** Ark expects a value inside its range; a store can briefly report one past it. */
	const valueInRange = $derived(Math.min(max, Math.max(min, value)));
</script>

<Progress.Root
	class={['ui-progress', className]}
	value={valueInRange}
	{min}
	{max}
	style="--progress-color: {color}; --progress-height: {height};"
>
	<Progress.Track class="ui-progress-track" aria-label={ariaLabel}>
		<Progress.Range class="ui-progress-range" />
	</Progress.Track>
</Progress.Root>

<style>
	/* Placeholder look, from the tokens: a slim recessed channel, filled in the caller's colour, with round ends. */
	:global(.ui-progress-track) {
		height: var(--progress-height);
		overflow: hidden;
		border-radius: 999px;
		background-color: var(--well);
		box-shadow: var(--relief-inset-1);
	}
	:global(.ui-progress-range) {
		height: 100%;
		border-radius: inherit;
		background-color: var(--progress-color);
	}
</style>
