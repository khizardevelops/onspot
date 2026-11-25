<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * A section that opens and closes in place: Ark's Collapsible. Its content
	 * grows from nothing (height, padding and margins together) over
	 * `--motion-collapse`, decelerating, and fades in a little behind it, so
	 * the text is there at once and settles; it closes the same way. Closed
	 * content leaves the page unless `keepMounted`. Under reduced motion the
	 * token is 0ms and it opens and closes at once.
	 *
	 * The trigger is usually the caller's own button, wherever it sits: give it
	 * `aria-expanded={open}` and `aria-controls={id}`. When it sits right above
	 * the content, `trigger` draws it with Ark's trigger props instead, and a
	 * press asks `onOpenChange`:
	 *
	 *   <Collapsible open={expanded} onOpenChange={(next) => (expanded = next)}>
	 *     {#snippet trigger(triggerProps)}<button {...triggerProps({ class: 'summary' })}>Details</button>{/snippet}
	 *     <p>…</p>
	 *   </Collapsible>
	 *
	 * Every other prop (class, style, handlers) lands on the content element.
	 */
	import type { Snippet } from 'svelte';
	import type { HTMLAttributes } from 'svelte/elements';
	import type { PropsFn } from '@ark-ui/svelte';
	import { Collapsible } from '@ark-ui/svelte/collapsible';

	interface Props extends HTMLAttributes<HTMLDivElement> {
		/** Whether the content shows. The caller owns it. */
		open: boolean;
		/** Called when `trigger` is pressed, with the state it asks for. */
		onOpenChange?: (open: boolean) => void;
		/** The content's id, for a trigger's `aria-controls`. */
		id?: string;
		/** Keeps the content in the page while closed (hidden), so it reopens at once; built the first time it opens. */
		keepMounted?: boolean;
		/** Whether the content fades in behind its height; a text that slides open whole turns it off. */
		fade?: boolean;
		/** A trigger right above the content, drawn with Ark's trigger props. */
		trigger?: Snippet<[PropsFn<'button'>]>;
		children: Snippet;
	}

	let { open, onOpenChange, id, keepMounted = false, fade = true, trigger, children, class: className, ...contentProps }: Props = $props();
</script>

<Collapsible.Root
	class="ui-collapsible"
	{open}
	onOpenChange={(details) => onOpenChange?.(details.open)}
	ids={id ? { content: id } : undefined}
	lazyMount
	unmountOnExit={!keepMounted}
>
	{#if trigger}
		<Collapsible.Trigger>
			{#snippet asChild(triggerProps)}{@render trigger(triggerProps)}{/snippet}
		</Collapsible.Trigger>
	{/if}
	<Collapsible.Content class={['ui-collapsible-content', className]} data-fade={fade || undefined} {...contentProps}>
		{@render children()}
	</Collapsible.Content>
</Collapsible.Root>

<style>
	/*
	 * Ark marks the content `data-state` only while it opens or closes; at
	 * rest it has none, and its natural height. `--height` is its height
	 * measured just before (Ark measures in zoomed pixels, the interface
	 * scale's `--ui-zoom`; the animation runs in the content's own).
	 */
	:global(.ui-collapsible-content[data-state='open']) {
		animation: collapsible-open var(--motion-collapse) var(--motion-ease-quart-out);
	}
	:global(.ui-collapsible-content[data-state='closed']) {
		animation: collapsible-close var(--motion-collapse) var(--motion-ease-quart-out);
	}
	:global(.ui-collapsible-content[data-fade][data-state='open']) {
		animation:
			collapsible-open var(--motion-collapse) var(--motion-ease-quart-out),
			collapsible-fade-in var(--motion-collapse) var(--collapsible-fade-in-ease);
	}
	:global(.ui-collapsible-content[data-fade][data-state='closed']) {
		animation:
			collapsible-close var(--motion-collapse) var(--motion-ease-quart-out),
			collapsible-fade-out var(--motion-collapse) var(--collapsible-fade-out-ease);
	}

	/*
	 * The fade lags the height: its opacity is the height's progress cubed
	 * ((1 - (1 - t)⁴)³ opening, (1 - t)¹² closing), so the text is barely
	 * there while it is cut off, and gone first when it closes. Sampled,
	 * since no cubic-bezier draws it.
	 */
	:global(.ui-collapsible-content) {
		--collapsible-fade-in-ease: linear(0, 0.0064 5%, 0.0407 10%, 0.1092 15%, 0.2058 20%, 0.3195 25%, 0.4388 30%, 0.6594 40%, 0.824 50%, 0.9252 60%, 0.9759 70%, 0.9952 80%, 1);
		--collapsible-fade-out-ease: linear(0, 0.4596 5%, 0.7176 10%, 0.8578 15%, 0.9313 20%, 0.9862 30%, 0.9978 40%, 1 50%, 1);
	}

	@keyframes -global-collapsible-open {
		from {
			box-sizing: border-box;
			height: 0;
			padding-block: 0;
			margin-block: 0;
			overflow: hidden;
		}
		to {
			box-sizing: border-box;
			height: calc(var(--height) / var(--ui-zoom, 1));
			overflow: hidden;
		}
	}
	@keyframes -global-collapsible-close {
		from {
			box-sizing: border-box;
			height: calc(var(--height) / var(--ui-zoom, 1));
			overflow: hidden;
		}
		to {
			box-sizing: border-box;
			height: 0;
			padding-block: 0;
			margin-block: 0;
			overflow: hidden;
		}
	}
	@keyframes -global-collapsible-fade-in {
		from {
			opacity: 0;
		}
	}
	@keyframes -global-collapsible-fade-out {
		to {
			opacity: 0;
		}
	}
</style>
