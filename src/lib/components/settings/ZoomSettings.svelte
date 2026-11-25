<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * Settings → Learning → Interface scale: scales the whole app on this
	 * device. The slider moves in 5% steps; the keys and the reset cover
	 * precise changes and returning to 100%. Text size remains separate.
	 */
	import Button from '#lib/components/ui/Button.svelte';
	import Slider from '#lib/components/ui/Slider.svelte';
	import {
		UI_ZOOM_MAX,
		UI_ZOOM_MIN,
		UI_ZOOM_STEP,
		resetUiZoom,
		setUiZoom,
		stepUiZoom,
		uiZoom,
		uiZoomIsDefault
	} from '#lib/stores/zoom.svelte.js';
	import SettingsSection from './SettingsSection.svelte';
	import { RotateCcw, ZoomIn, ZoomOut } from '@lucide/svelte';

	const MIN_PERCENT = Math.round(UI_ZOOM_MIN * 100);
	const MAX_PERCENT = Math.round(UI_ZOOM_MAX * 100);
	const STEP_PERCENT = Math.round(UI_ZOOM_STEP * 100);

	const percent = $derived(Math.round(uiZoom() * 100));

	/*
	 * A drag previews its value and applies it when the finger or button lets
	 * go. Applied on every step, the whole app (this slider included) rescaled
	 * under the finger, and the thumb ran out from under it (on a phone it
	 * jumped from y 372 to 501 during one drag). Arrow keys apply at once:
	 * Ark reports each key press as the end of a change too.
	 */
	/** The value a drag in progress has reached; null when no drag is in progress. */
	let draggedPercent = $state<number | null>(null);
	const shownPercent = $derived(draggedPercent ?? percent);

	function applyPercent(value: number): void {
		draggedPercent = null;
		setUiZoom(value / 100);
	}

	const atMin = $derived(uiZoom() <= UI_ZOOM_MIN + 0.0001);
	const atMax = $derived(uiZoom() >= UI_ZOOM_MAX - 0.0001);
</script>

<SettingsSection id="interface-scale" title="Interface scale">
	<div class="interface-scale">
		<div class="scale-heading">
			<p class="scale-intro">
				Makes everything larger or smaller on this device. Text size has its own setting below.
			</p>
			{#if !uiZoomIsDefault()}
				<Button variant="text" class="small-button scale-reset" onclick={resetUiZoom}>
					{#snippet icon()}<RotateCcw size={14} />{/snippet}
					Reset
				</Button>
			{/if}
		</div>

		<div class="scale-row">
			<Button
				class="scale-key"
				aria-label="Smaller interface"
				title="Smaller"
				disabled={atMin}
				onclick={() => stepUiZoom(-1)}
			>
				{#snippet icon()}<ZoomOut size={16} />{/snippet}
			</Button>

			<Slider
				class="scale-slider"
				label="Interface scale"
				min={MIN_PERCENT}
				max={MAX_PERCENT}
				step={STEP_PERCENT}
				value={shownPercent}
				valueText={(value) => `${value}%`}
				onValueChange={(value) => (draggedPercent = value)}
				onValueChangeEnd={applyPercent}
			/>

			<Button
				class="scale-key"
				aria-label="Larger interface"
				title="Larger"
				disabled={atMax}
				onclick={() => stepUiZoom(1)}
			>
				{#snippet icon()}<ZoomIn size={16} />{/snippet}
			</Button>

			<span class="scale-value" aria-live="polite">{shownPercent}%</span>
		</div>
	</div>
</SettingsSection>

<style>
	.interface-scale {
		display: grid;
		min-width: 0;
		gap: 0.75rem;
		padding-block: 1rem;
	}

	/* What the scale does, and its reset once it is not 100%. */
	.scale-heading {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
		gap: 0.75rem;
	}
	.scale-intro {
		color: var(--muted-foreground);
		font-size: 0.8125rem;
		line-height: 1.25rem;
	}
	/* The 32px button centred on the intro's first 20px line. */
	.scale-heading :global(.ui-button.scale-reset) {
		flex-shrink: 0;
		margin-top: -0.375rem;
		color: var(--muted-foreground);
	}

	/* One row at every width: the track takes what the keys and the reading leave, even on a phone. */
	.scale-row {
		display: flex;
		align-items: center;
		min-width: 0;
		gap: 0.75rem;
	}
	.scale-value {
		flex-shrink: 0;
		min-width: 2.75rem;
		font-family: var(--font-mono);
		font-size: 0.8125rem;
		line-height: 1.25rem;
		font-weight: 500;
		font-variant-numeric: tabular-nums;
		text-align: right;
	}
	.scale-row :global(.ui-button.scale-key) {
		flex: 0 0 auto;
		width: var(--touch-target, 36px);
		height: var(--touch-target, 36px);
		padding: 0;
	}
	.scale-row :global(.scale-slider) {
		flex: 1 1 0;
	}
</style>
