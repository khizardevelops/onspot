<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * A checkbox with its label, on Ark UI's Checkbox: a native checkbox Ark
	 * keeps focusable and in step, drawn as a small well that fills with the
	 * accent and a tick once checked. The whole label is the target.
	 *
	 *   <Checkbox bind:checked={applyProfile}>Apply each voice's profile</Checkbox>
	 */
	import type { Snippet } from 'svelte';
	import { Checkbox } from '@ark-ui/svelte/checkbox';
	import { Check } from '@lucide/svelte';

	interface Props {
		/** Whether it is checked, bindable. */
		checked: boolean;
		disabled?: boolean;
		/** The label beside the box. */
		children: Snippet;
	}

	let { checked = $bindable(), disabled = false, children }: Props = $props();
</script>

<Checkbox.Root bind:checked={() => checked, (next) => (checked = next === true)} {disabled}>
	{#snippet asChild(rootProps)}
		<label {...rootProps()} class="checkbox">
			<Checkbox.Control>
				<Checkbox.Indicator><Check size={12} strokeWidth={3} aria-hidden="true" /></Checkbox.Indicator>
			</Checkbox.Control>
			<Checkbox.Label>{@render children()}</Checkbox.Label>
			<Checkbox.HiddenInput />
		</label>
	{/snippet}
</Checkbox.Root>

<style>
	.checkbox {
		display: inline-flex;
		align-items: center;
		gap: 0.5rem;
		cursor: pointer;
	}
	.checkbox :global([data-part='control']) {
		display: grid;
		flex-shrink: 0;
		place-items: center;
		box-sizing: border-box;
		width: 1rem;
		height: 1rem;
		border: 1px solid var(--key-line);
		border-radius: var(--radius-tag);
		background-color: var(--well);
		box-shadow: var(--relief-inset-1);
		color: var(--primary-foreground);
	}
	.checkbox :global([data-part='control'][data-state='checked']) {
		border-color: var(--primary);
		background-color: var(--primary);
	}
	.checkbox :global([data-part='control'][data-focus-visible]) {
		outline: 2px solid var(--ring);
		outline-offset: 2px;
	}
	.checkbox :global([data-part='control'][data-disabled]) {
		opacity: 0.5;
	}
</style>
