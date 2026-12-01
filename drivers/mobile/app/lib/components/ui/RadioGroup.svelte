<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script module lang="ts">
	/** One choice of a radio group; callers add their own fields (a name, a fact) for the snippets. */
	export interface RadioChoice {
		value: string;
		disabled?: boolean;
		/** Id of a line elsewhere (a detail under the row) that describes this choice. */
		describedBy?: string;
	}
</script>

<script lang="ts" generics="Choice extends RadioChoice">
	/**
	 * One choice among a few, as a column of rows, on Ark UI's RadioGroup.
	 * Each row is a native radio (arrow keys move and choose, as the platform's
	 * do) whose whole label is the target.
	 *
	 *   <RadioGroup label="Read-back voice" choices={voices} bind:value={voice}>
	 *     {#snippet choice(item)}<span>{item.name}</span>{/snippet}
	 *     {#snippet detail(item)}{#if item.value === voice}<p id="…">…</p>{/if}{/snippet}
	 *   </RadioGroup>
	 *
	 * `choice` draws a row's label (it names the radio); `detail` draws what
	 * goes under a row, outside its label. Each row carries a pilot lamp
	 * (`data-part="lamp"`, hidden by default) and Ark's `data-state`, for a
	 * skin that draws the rows as latching keys.
	 */
	import type { Snippet } from 'svelte';
	import { RadioGroup } from '@ark-ui/svelte/radio-group';

	interface Props {
		/** The chosen value, bindable. */
		value: Choice['value'];
		choices: Choice[];
		/** The group's name for screen readers. */
		label: string;
		/** Called with the new value when the learner picks a row. */
		onValueChange?: (value: Choice['value']) => void;
		class?: string;
		choice: Snippet<[Choice]>;
		detail?: Snippet<[Choice]>;
	}

	let { value = $bindable(), choices, label, onValueChange, class: className, choice, detail }: Props = $props();

	function pick(next: string | null): void {
		if (next === null) return;
		value = next;
		onValueChange?.(next);
	}
</script>

<RadioGroup.Root {value} onValueChange={(details) => pick(details.value)}>
	{#snippet asChild(rootProps)}
		<div {...rootProps()} class={['radio-group', className]}>
			<RadioGroup.Label class="sr-only">{label}</RadioGroup.Label>
			{#each choices as item (item.value)}
				<div class="radio-row">
					<RadioGroup.Item value={item.value} disabled={item.disabled}>
						<RadioGroup.ItemControl />
						<span data-part="lamp" data-state={item.value === value ? 'checked' : 'unchecked'} aria-hidden="true"></span>
						<RadioGroup.ItemText>{@render choice(item)}</RadioGroup.ItemText>
						<RadioGroup.ItemHiddenInput aria-describedby={item.describedBy} />
					</RadioGroup.Item>
					{@render detail?.(item)}
				</div>
			{/each}
		</div>
	{/snippet}
</RadioGroup.Root>

<style>
	/* Ruled rows: a hairline above the first and under each. */
	.radio-group {
		border-top: 1px solid var(--sheet-line);
	}
	.radio-row {
		padding-block: 10px;
		border-bottom: 1px solid var(--sheet-line);
	}

	/* The circle, the name and its fact share one line; the whole label is the target. */
	.radio-row :global([data-part='item']) {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		min-height: 2rem;
		cursor: pointer;
	}
	.radio-row :global([data-part='item'][data-disabled]) {
		cursor: not-allowed;
	}
	.radio-row :global([data-part='item-text']) {
		flex: 1 1 auto;
		min-width: 0;
	}

	/* A printed circle, filled in the accent once chosen. */
	.radio-row :global([data-part='item-control']) {
		display: grid;
		flex-shrink: 0;
		place-items: center;
		box-sizing: border-box;
		width: 1rem;
		height: 1rem;
		border: 1px solid var(--faint);
		border-radius: 50%;
	}
	.radio-row :global([data-part='item-control'][data-state='checked']) {
		border-color: var(--primary);
	}
	.radio-row :global([data-part='item-control'][data-state='checked'])::after {
		content: '';
		width: 0.5rem;
		height: 0.5rem;
		border-radius: 50%;
		background-color: var(--primary);
	}
	.radio-row :global([data-part='item-control'][data-focus-visible]) {
		outline: 2px solid var(--ring);
		outline-offset: 2px;
	}

	.radio-row [data-part='lamp'] {
		display: none;
	}
</style>
