<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * onspot's text field, built on Ark UI's Field: a recessed well with the
	 * input inside, and optionally an icon before it, a reading after it, a
	 * clear key, and a hint or an error under it that Ark ties to the input
	 * (`aria-describedby`, `aria-invalid`).
	 *
	 *   <TextField id="baseUrl" bind:value placeholder="https://…" />
	 *   <TextField aria-label="Search sessions" bind:value={query} clearable clearLabel="Clear the search">
	 *     {#snippet before()}<Search class="size-4" />{/snippet}
	 *   </TextField>
	 *   <TextField id="model" bind:value invalid={!!problem}>
	 *     {#snippet error(props)}<p class="field-error" {...props()}>{problem}</p>{/snippet}
	 *   </TextField>
	 *
	 * Every other attribute, handler and attachment lands on the `<input>`.
	 * `control` draws another Ark input part in the input's place, one that
	 * reads this field's ids and state (SecretInput's PasswordInput.Input).
	 * `class` goes on the outer element, which is as wide as the field.
	 */
	import type { Snippet } from 'svelte';
	import type { HTMLInputAttributes } from 'svelte/elements';
	import type { PropsFn } from '@ark-ui/svelte';
	import { Field } from '@ark-ui/svelte/field';
	import { X } from '@lucide/svelte';

	interface Props extends Omit<HTMLInputAttributes, 'value' | 'children'> {
		/** The text, bindable. */
		value?: string;
		/** The input's id, for a `<label for>` elsewhere on the page. */
		id?: string;
		/** Marks the input invalid and shows `error`. */
		invalid?: boolean;
		/** A clear key inside the field while it has text; it empties the field and keeps the focus in it. */
		clearable?: boolean;
		/** The clear key's name for screen readers and its tooltip. */
		clearLabel?: string;
		/** Drawn inside the field before the input (a search glass). */
		before?: Snippet;
		/** Drawn inside the field after the input (a count, a key). */
		after?: Snippet;
		/** Another Ark input part to draw in the input's place. */
		control?: Snippet;
		/** A line under the field that describes it; spread `props()` on its element. */
		hint?: Snippet<[PropsFn<'span'>]>;
		/** What is wrong, shown under the field while `invalid`; spread `props()` on its element. */
		error?: Snippet<[PropsFn<'span'>]>;
	}

	let {
		value = $bindable(''),
		id,
		invalid = false,
		clearable = false,
		clearLabel = 'Clear',
		class: className,
		before,
		after,
		control,
		hint,
		error,
		...inputAttributes
	}: Props = $props();

	let input = $state<HTMLInputElement | null>(null);

	const showsClearKey = $derived(clearable && value !== '');

	function clear(): void {
		value = '';
		input?.focus();
	}
</script>

<Field.Root {invalid} ids={id ? { control: id } : undefined}>
	{#snippet asChild(rootProps)}
		<div {...rootProps()} class={['text-field', className]}>
			<div class="frame">
				{#if before}<span class="beside">{@render before()}</span>{/if}

				{#if control}
					{@render control()}
				{:else}
					<Field.Input bind:ref={input} bind:value {...inputAttributes} />
				{/if}

				{#if showsClearKey}
					<button type="button" class="clear-key" aria-label={clearLabel} title={clearLabel} onclick={clear}>
						<X size={14} aria-hidden="true" />
					</button>
				{/if}

				{#if after}<span class="beside">{@render after()}</span>{/if}
			</div>

			{#if hint}
				<Field.HelperText>
					{#snippet asChild(props)}{@render hint(props)}{/snippet}
				</Field.HelperText>
			{/if}
			{#if error}
				<Field.ErrorText>
					{#snippet asChild(props)}{@render error(props)}{/snippet}
				</Field.ErrorText>
			{/if}
		</div>
	{/snippet}
</Field.Root>

<style>
	/* The field and the lines under it stack with the spacing of the form it sits in. */
	.text-field {
		display: grid;
		gap: inherit;
		min-width: 0;
	}

	/* A recessed well, a fingertip tall, with the keyboard's ring around it while it is typed in. */
	.frame {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		min-width: 0;
		min-height: 2.5rem;
		padding-inline: 0.75rem;
		border: 1px solid var(--key-line);
		border-radius: var(--radius-control);
		background-color: var(--well);
		box-shadow: var(--relief-inset-1);
		cursor: text;
	}
	.frame:focus-within {
		outline: 2px solid var(--ring);
		outline-offset: 2px;
	}

	.frame :global(input) {
		flex: 1 1 auto;
		min-width: 1ch;
		align-self: stretch;
		padding: 0;
		border: none;
		outline: none;
		background: transparent;
		color: inherit;
		font: inherit;
		text-overflow: ellipsis;
	}
	.frame :global(input::placeholder) {
		color: var(--muted-foreground);
	}

	.beside {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		color: var(--muted-foreground);
	}

	/* The clear key is drawn small; a finger gets an invisible ring at the touch floor around it. */
	.clear-key {
		position: relative;
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		width: 1.25rem;
		height: 1.25rem;
		padding: 0;
		border: none;
		border-radius: 50%;
		background-color: var(--key);
		color: var(--muted-foreground);
		cursor: pointer;
	}
	.clear-key:hover {
		color: var(--foreground);
	}
	@media (pointer: coarse) {
		.clear-key::after {
			content: '';
			position: absolute;
			inset: 50% auto auto 50%;
			width: var(--touch-target);
			height: var(--touch-target);
			translate: -50% -50%;
		}
	}
</style>
