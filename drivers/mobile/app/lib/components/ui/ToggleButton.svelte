<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * A key that latches on or off (Loop, Replay): Ark's Toggle drawn as
	 * onspot's `Button`, with its pilot lamp. Ark gives it `aria-pressed` and
	 * `data-state="on" | "off"`; on, it stays pressed in, has the accent border
	 * (app.css, "Selected state") and its lamp can light.
	 *
	 *   <ToggleButton bind:pressed={() => looping, toggleLoop}>Loop</ToggleButton>
	 *
	 * `pressed` is bindable; bind it with a getter and setter when a store owns
	 * the state, so the key always shows the store's value. Every other prop is
	 * Button's (variant, shape, icon, class, aria-*, handlers).
	 */
	import type { ComponentProps } from 'svelte';
	import { Toggle } from '@ark-ui/svelte/toggle';
	import Button from './Button.svelte';

	interface Props extends Omit<ComponentProps<typeof Button>, 'aria-pressed' | 'lamp' | 'disabled'> {
		/** Whether the key is on. */
		pressed?: boolean;
		/** Whether the key cannot be pressed now. */
		disabled?: boolean;
		/** Called with the new state when the key is pressed. */
		onPressedChange?: (pressed: boolean) => void;
	}

	let { pressed = $bindable(false), onPressedChange, disabled, children, ...buttonProps }: Props = $props();

	/**
	 * Ark marks a toggle that is on with `data-pressed` as well as
	 * `data-state="on"`; on onspot's keys `data-pressed` means held down right
	 * now, so the latched state is read from `data-state` alone.
	 */
	function withoutLatchedPress<Props extends object>(toggleProps: Props): Props {
		const props: Props & { 'data-pressed'?: unknown } = { ...toggleProps };
		delete props['data-pressed'];
		return props;
	}
</script>

<Toggle.Root bind:pressed {disabled} onPressedChange={(next) => onPressedChange?.(next)}>
	{#snippet asChild(toggleProps)}
		<!-- `children` passed as is: a key without a label is an icon key. -->
		<Button {...withoutLatchedPress(toggleProps(buttonProps))} {disabled} {children} lamp />
	{/snippet}
</Toggle.Root>
