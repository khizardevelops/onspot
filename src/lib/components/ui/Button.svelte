<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script module lang="ts">
	/**
	 * What a key is for, which decides how it is drawn:
	 *   key          a raised key (most keys)
	 *   text         flat ink, no surface until it is pointed at (Cancel, Not now, a card's icon keys)
	 *   primary      the one action a screen or dialog is for
	 *   destructive  a primary action that deletes or replaces
	 */
	export type ButtonVariant = 'key' | 'text' | 'primary' | 'destructive';

	/** The key's outline: `rect` for a labelled key, `round` for an icon key (the default when it has no label). */
	export type ButtonShape = 'rect' | 'round';
</script>

<script lang="ts">
	/**
	 * onspot's key: a `<button>`, or an `<a>` when it has an `href`. Ark UI has
	 * no button part (its triggers render a plain `<button>` and it styles
	 * nothing), so this is plain HTML. Its whole look lives in this file.
	 *
	 *   <Button variant="primary" onclick={save}>Save</Button>
	 *   <Button variant="text" aria-label="Close" onclick={close}>
	 *     {#snippet icon()}<X size={16} />{/snippet}
	 *   </Button>
	 *
	 * It is an Ark `asChild` target: every attribute, handler and attachment it
	 * is given lands on the element, and its own click guard (`loading`) runs
	 * before the caller's handler instead of replacing it.
	 *
	 *   <Menu.Trigger>{#snippet asChild(props)}<Button {...props()}>More</Button>{/snippet}</Menu.Trigger>
	 *
	 * Props, besides the element's own attributes:
	 *   variant   what the key is for (ButtonVariant); default `key`
	 *   shape     its outline (ButtonShape); default `round` with no label, else `rect`
	 *   icon      a snippet drawn before the label
	 *   loading   a spinner in place of the icon; clicks are ignored meanwhile
	 *   lamp      draws the pilot lamp of a key that latches (ToggleButton sets it)
	 *   href      makes the key a link
	 *   ref       the element, bindable
	 *
	 * What a skin styles, all on the element unless said:
	 *   data-variant, data-shape   from the props
	 *   data-pressed               while it is held down (finger, mouse, Enter or Space; gestures/pressFeedback.ts)
	 *   data-state="on" | "off"    a latching key (ToggleButton, a ToggleGroup item; aria-pressed / aria-checked
	 *                              say the same), or a key the caller marks as the selected one (the
	 *                              current page's navigation key, with `lamp`)
	 *   data-loading, :disabled
	 *   [data-part="cap"]          the face that carries the icon and label: it can move under a press
	 *                              without moving the key's place in the layout
	 *   [data-part="lamp"]         the latching key's pilot lamp (hidden until a skin draws it)
	 *
	 * Behaviour that stays whatever the skin: hover looks only where a pointer
	 * can hover (a tapped key would keep them); the touch floor, the focus ring
	 * and a selected key's accent border are app.css's. An area can round its
	 * keys with `--key-radius` (the attempt cards' keys are capsules).
	 *
	 * Every rule sits in `:where()`, so it adds no specificity: a class the
	 * caller styles in its own stylesheet (a size, an ink) wins over these
	 * defaults. Tailwind utilities are in a layer and lose to them for the
	 * properties set here (margin, colour, padding).
	 */
	import type { Snippet } from 'svelte';
	import type { HTMLButtonAttributes } from 'svelte/elements';
	import { Loader2 } from '@lucide/svelte';
	import { showsPressAtOnce } from '#lib/gestures/pressFeedback.js';

	interface Props extends HTMLButtonAttributes {
		variant?: ButtonVariant;
		shape?: ButtonShape;
		loading?: boolean;
		lamp?: boolean;
		href?: string;
		icon?: Snippet;
		children?: Snippet;
		ref?: HTMLElement | null;
	}

	let {
		variant = 'key',
		shape,
		loading = false,
		lamp = false,
		href,
		type = 'button',
		icon,
		children,
		onclick,
		ref = $bindable(null),
		...rest
	}: Props = $props();

	const isLink = $derived(href !== undefined);
	const outline = $derived<ButtonShape>(shape ?? (children ? 'rect' : 'round'));

	/** A loading key keeps its focus and its place, but does nothing until the work is done. */
	const onClick: HTMLButtonAttributes['onclick'] = (event) => {
		if (loading) {
			event.preventDefault();
			return;
		}

		onclick?.(event);
	};
</script>

<svelte:element
	this={isLink ? 'a' : 'button'}
	bind:this={ref}
	{href}
	type={isLink ? undefined : type}
	data-variant={variant}
	data-shape={outline}
	data-loading={loading || undefined}
	aria-busy={loading || undefined}
	onclick={onClick}
	{...rest}
	class={['ui-button', rest.class]}
	{@attach showsPressAtOnce}
>
	<span class="button-cap" data-part="cap">
		{#if loading || icon}
			<span class="button-icon" data-part="icon">
				{#if loading}
					<Loader2 size="1em" class="animate-spin" />
				{:else}
					{@render icon?.()}
				{/if}
			</span>
		{/if}
		{@render children?.()}
	</span>
	{#if lamp}
		<span class="button-lamp" data-part="lamp" aria-hidden="true"></span>
	{/if}
</svelte:element>

<style>
	/*
	 * Placeholder look from the app's tokens, until the hardware skin lands.
	 * The relief is a variable, so hover and press change one value.
	 */
	:where(.ui-button) {
		--button-relief: var(--relief-flat);
		--button-relief-hover: var(--relief-flat);
		display: inline-flex;
		align-items: center;
		justify-content: center;
		box-sizing: border-box;
		margin: 0;
		padding: 0.25rem 0.75rem;
		border: 1px solid transparent;
		border-radius: var(--key-radius, var(--radius-control));
		background-color: transparent;
		background-clip: padding-box;
		box-shadow: var(--button-relief);
		color: inherit;
		font: inherit;
		text-decoration: none;
		cursor: pointer;
		appearance: none;
	}
	:where(.ui-button[data-shape='round']) {
		padding: 0.5rem;
	}

	:where(.ui-button:is([data-variant='key'], [data-variant='primary'], [data-variant='destructive'])) {
		--button-relief: var(--relief-raised-3);
		--button-relief-hover: var(--relief-raised-2);
	}
	:where(.ui-button[data-variant='key']) {
		border-color: var(--key-line);
		background-color: var(--key);
		background-image: var(--paper-key, none);
		background-size: var(--paper-key-size);
		background-blend-mode: var(--key-blend);
	}
	:where(.ui-button[data-variant='primary']) {
		background-color: var(--primary);
		color: var(--primary-foreground);
	}
	:where(.ui-button[data-variant='destructive']) {
		background-color: var(--error);
		color: var(--destructive-foreground);
	}
	/* Under the pointer a text key is the page a shade darker. */
	:where(.ui-button[data-variant='text']) {
		--button-relief-hover: var(--relief-inset-1);
		--text-key-hover: oklch(from var(--background) calc(l - 0.01) c h);
	}
	:global([data-theme='dark']) :where(.ui-button[data-variant='text']) {
		--text-key-hover: oklch(from var(--background) calc(l - 0.005) c h);
	}

	/* Pointed at, or reached by the keyboard: the key sinks a step and its ink gets stronger. */
	@media (hover: hover) {
		:where(.ui-button:is(:hover, :focus-visible)) {
			--button-relief: var(--button-relief-hover);
		}
		:where(.ui-button[data-variant='key']:hover) {
			background-color: var(--key-hover);
		}
		:where(.ui-button[data-variant='primary']:hover) {
			background-color: color-mix(in srgb, var(--primary) 88%, var(--foreground));
		}
		:where(.ui-button[data-variant='destructive']:hover) {
			background-color: color-mix(in srgb, var(--error) 88%, var(--foreground));
		}
		:where(.ui-button[data-variant='text']:is(:hover, :focus-visible, [data-pressed])) {
			background-color: var(--text-key-hover);
		}
		:where(.ui-button:is(:hover, :focus-visible) .button-cap) {
			color: var(--ink-hover);
		}
		/* A filled key's ink is already as strong as it gets on its fill. */
		:where(.ui-button:is([data-variant='primary'], [data-variant='destructive']):is(:hover, :focus-visible) .button-cap) {
			color: inherit;
		}
	}

	/* Held down: a well, and the face a touch smaller. A latched key stays down. */
	:where(.ui-button[data-pressed]),
	:where(.ui-button[data-state='on']:not([data-variant='text'])) {
		--button-relief: var(--relief-inset-2);
	}
	:where(.ui-button[data-pressed] .button-cap),
	:where(.ui-button[data-state='on']:not([data-variant='text']) .button-cap) {
		color: var(--ink-active);
		scale: 0.98;
	}
	:where(.ui-button[data-shape='round']:is([data-pressed], [data-state='on']:not([data-variant='text'])) .button-cap) {
		scale: 0.9;
	}

	:where(.ui-button:disabled) {
		--button-relief: var(--relief-flat);
		cursor: not-allowed;
	}
	:where(.ui-button[data-variant='key']:disabled) {
		border-color: oklch(from currentcolor l c h / 10%);
	}
	:where(.ui-button:disabled .button-cap) {
		color: color-mix(in srgb, currentcolor 70%, transparent);
	}
	:where(.ui-button[data-loading]) {
		cursor: wait;
	}

	/* The face: icon and label centred; it shrinks under a press, not the key's edge. */
	:where(.button-cap) {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 100%;
		height: 100%;
		vertical-align: middle;
		/* At rest too, so a press only changes the value: the face is drawn the same before and during it. */
		scale: 1;
		backface-visibility: hidden;
		transition: scale var(--motion-press) var(--motion-ease-out);
	}
	:where(.button-icon) {
		display: inline-flex;
		align-items: center;
		justify-content: center;
	}
	/* Beside a label the icon pulls into the padding and keeps a small gap to the text. */
	:where(.ui-button[data-shape='rect'] .button-icon) {
		margin-right: 0.3125rem;
		margin-left: -0.3125rem;
	}
	:where(.button-lamp) {
		display: none;
	}

	@media (prefers-reduced-motion: reduce) {
		:where(.button-cap) {
			transition: none;
		}
	}
</style>
