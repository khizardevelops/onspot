<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script module lang="ts">
	export interface SegmentOption {
		value: string;
		label: string;
		/** The selected option's label colour; neutral ink by default. */
		tone?: 'brand' | 'error' | 'neutral';
	}
</script>

<script lang="ts">
	/**
	 * A choice of one value from a few, side by side (Exam / Casual / Free
	 * Flow, Local / Cloud): Ark's SegmentGroup, a radio group underneath. Tab
	 * reaches the chosen option, arrow keys choose the next one, and the
	 * indicator slides to it over `--motion-slide`, decelerating.
	 *
	 * A disabled control is locked rather than greyed out: its choice stays
	 * legible and the other options fade a little. The control has its own
	 * selection colour per option (`tone`), so it opts out of the app's accent
	 * border (`.custom-selection`).
	 *
	 * Each option holds a lamp (`data-part="lamp"`, hidden unless a skin
	 * lights it) and its label in its own element (`data-part="item-text"`).
	 */
	import { SegmentGroup } from '@ark-ui/svelte/segment-group';

	interface Props {
		value: string;
		options: readonly SegmentOption[];
		ariaLabel: string;
		disabled?: boolean;
		size?: 'sm' | 'md' | 'lg';
		class?: string;
		onValueChange?: (value: string) => void;
	}

	let { value, options, ariaLabel, disabled = false, size = 'md', class: className, onValueChange }: Props = $props();
</script>

<SegmentGroup.Root
	class={['ui-segmented', 'custom-selection', className]}
	data-size={size}
	orientation="horizontal"
	{value}
	{disabled}
	onValueChange={(details) => {
		if (details.value !== null && details.value !== value) onValueChange?.(details.value);
	}}
>
	<SegmentGroup.Label class="sr-only">{ariaLabel}</SegmentGroup.Label>
	{#each options as option (option.value)}
		<SegmentGroup.Item class="ui-segmented-item" value={option.value} data-tone={option.tone ?? 'neutral'}>
			<span data-part="lamp" aria-hidden="true"></span>
			<SegmentGroup.ItemText>{option.label}</SegmentGroup.ItemText>
			<SegmentGroup.ItemHiddenInput />
		</SegmentGroup.Item>
	{/each}
	<SegmentGroup.Indicator class="ui-segmented-indicator" />
</SegmentGroup.Root>

<style>
	/*
	 * Placeholder look, from the tokens: a recessed tray with the chosen
	 * option a raised key in it, its label in the option's tone. Ark renders
	 * these elements, so the rules are global, keyed to the classes above.
	 */
	:global(.ui-segmented) {
		--segment-height: 40px;
		display: inline-flex;
		align-items: stretch;
		gap: 2px;
		box-sizing: border-box;
		height: var(--segment-height);
		padding: 3px;
		border-radius: var(--radius-control);
		background-color: var(--well);
		box-shadow: var(--relief-inset-2);
	}
	:global(.ui-segmented[data-size='sm']) {
		--segment-height: 32px;
	}
	:global(.ui-segmented[data-size='lg']) {
		--segment-height: 48px;
	}

	:global(.ui-segmented-item) {
		position: relative;
		z-index: 1;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		padding: 0 12px;
		border-radius: var(--radius-tag);
		color: var(--muted-foreground);
		font-size: 0.8125rem;
		font-weight: 500;
		cursor: pointer;
		user-select: none;
	}
	:global(.ui-segmented-item[data-state='checked']) {
		color: var(--foreground);
	}
	:global(.ui-segmented-item[data-state='checked'][data-tone='brand']) {
		color: var(--primary);
	}
	:global(.ui-segmented-item[data-state='checked'][data-tone='error']) {
		color: var(--error);
	}
	@media (hover: hover) {
		:global(.ui-segmented-item[data-hover]:not([data-state='checked'], [data-disabled])) {
			color: var(--ink-hover);
		}
	}
	/* The radio underneath has the keyboard; its option shows the ring. */
	:global(.ui-segmented-item[data-focus-visible]) {
		outline: 2px solid var(--ring);
		outline-offset: 2px;
	}
	:global(.ui-segmented-item [data-part='lamp']) {
		display: none;
	}

	/* Locked: the choice stays legible, the others fade a little. */
	:global(.ui-segmented-item[data-disabled]) {
		cursor: not-allowed;
	}
	:global(.ui-segmented-item[data-disabled]:not([data-state='checked'])) {
		opacity: 0.7;
	}

	/* Ark sets `--left`, `--top`, `--width` and `--height` from the chosen option, and slides between them. */
	:global(.ui-segmented-indicator) {
		--transition-duration: var(--motion-slide);
		--transition-timing-function: var(--motion-ease-out);
		top: var(--top);
		width: var(--width);
		height: var(--height);
		box-sizing: border-box;
		border: 1px solid var(--key-line);
		border-radius: var(--radius-tag);
		background-color: var(--key);
		box-shadow: var(--relief-raised-2);
	}

	@media (max-width: 640px) {
		:global(.ui-segmented) {
			--segment-height: 36px;
		}
		:global(.ui-segmented-item) {
			padding-inline: 9px;
		}
	}
	/* A fingertip-sized key inside the tray, whatever its size (the app's touch floor). */
	@media (pointer: coarse) {
		:global(.ui-segmented) {
			min-height: var(--touch-target, 36px);
		}
	}
	@media (prefers-reduced-motion: reduce) {
		:global(.ui-segmented-indicator) {
			--transition-duration: 0ms;
		}
	}
</style>
