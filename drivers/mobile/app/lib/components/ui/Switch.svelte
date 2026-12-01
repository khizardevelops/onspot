<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * An on/off switch on Ark UI's Switch. Every on/off setting uses it, so
	 * they look and answer alike.
	 *
	 *   <Switch id="showWordPos" checked={on} label="Show part of speech" ontoggle={() => (on = !on)} />
	 *
	 * The caller decides the new value (reminders ask for notification
	 * permission first), so the switch never flips itself: it reports the
	 * press and shows whatever `checked` the caller settles on. `id` goes on
	 * the focusable input, so a `<label for>` elsewhere (a settings row's)
	 * reaches it; `label` is its name for screen readers, which announce it as
	 * a switch.
	 */
	import { tick } from 'svelte';
	import { Switch } from '@ark-ui/svelte/switch';

	interface Props {
		/** Whether the setting is on. */
		checked: boolean;
		/** What the switch turns on and off, for screen readers (the row's own label). */
		label: string;
		/** Called on a press; the caller flips the setting (and may ask permission first). */
		ontoggle: () => void;
		id?: string;
	}

	let { checked, label, ontoggle, id }: Props = $props();

	let input = $state<HTMLInputElement | null>(null);

	/**
	 * The press has already ticked the native checkbox Ark focuses. Once the
	 * caller has had its say, the box shows the value it settled on, so a
	 * refused press is not read out as on. (A value the caller settles later,
	 * after a permission prompt, reaches the box through Ark.)
	 */
	async function reportPress(): Promise<void> {
		ontoggle();
		await tick();
		if (input && input.checked !== checked) input.checked = checked;
	}
</script>

<Switch.Root {checked} onCheckedChange={reportPress} ids={id ? { hiddenInput: id } : undefined}>
	{#snippet asChild(rootProps)}
		<label {...rootProps()} class="switch">
			<Switch.Control>
				<Switch.Thumb />
			</Switch.Control>
			<!-- A pilot lamp, for a skin that draws the switch as hardware; it follows the root's `data-state`. -->
			<span data-part="lamp" data-state={checked ? 'checked' : 'unchecked'} aria-hidden="true"></span>
			<Switch.Label class="sr-only">{label}</Switch.Label>
			<Switch.HiddenInput bind:ref={input} role="switch" />
		</label>
	{/snippet}
</Switch.Root>

<style>
	/* The whole label is the target, a fingertip tall. */
	.switch {
		display: inline-flex;
		align-items: center;
		min-height: 2.25rem;
		cursor: pointer;
	}

	.switch [data-part='lamp'] {
		display: none;
	}

	/* Off: an ink knob in a recessed track. On: the track fills with the accent and the knob turns light. */
	.switch :global([data-part='control']) {
		display: inline-flex;
		align-items: center;
		box-sizing: border-box;
		width: 2.75rem;
		height: 1.5rem;
		padding: 2px;
		border: 1px solid var(--key-line);
		border-radius: var(--radius-control);
		background-color: var(--well);
		box-shadow: var(--relief-inset-1);
	}
	.switch :global([data-part='control'][data-state='checked']) {
		border-color: var(--primary);
		background-color: var(--primary);
	}
	.switch :global([data-part='control'][data-focus-visible]) {
		outline: 2px solid var(--ring);
		outline-offset: 2px;
	}

	.switch :global([data-part='thumb']) {
		width: 1.125rem;
		height: 1.125rem;
		border-radius: 50%;
		background-color: var(--muted-foreground);
		transition: translate var(--motion-press) var(--motion-ease-out);
	}
	.switch :global([data-part='thumb'][data-state='checked']) {
		background-color: var(--primary-foreground);
		translate: 1.25rem 0;
	}
</style>
