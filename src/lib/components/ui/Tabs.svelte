<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script module lang="ts">
	/** One tab: what it selects and what it says. */
	export interface TabItem {
		value: string;
		/** The visible label (a `tab` snippet may draw the face instead). */
		label: string;
		/** The accessible name, when the face does not say it in words (an icon and a count). */
		ariaLabel?: string;
		title?: string;
		/** Any other attributes for the tab's button (`data-*` for its look). */
		attributes?: Record<string, string | undefined>;
	}

	/**
	 * How the tabs are drawn:
	 *   track  a recessed tray, the selected tab a raised key in it (value switches, filters)
	 *   line   labels on a hairline, the selected one underlined (a page's sections)
	 */
	export type TabsVariant = 'track' | 'line';
</script>

<script lang="ts">
	/**
	 * A row of tabs: Ark's Tabs. Arrow keys move between them (Home and End
	 * jump to the ends) and select as they go; the selected tab is the one
	 * Tab reaches. The indicator slides to the selected tab over
	 * `--motion-slide`, decelerating.
	 *
	 *   <Tabs aria-label="Settings sections" variant="line" tabs={TABS} value={tab} onValueChange={selectTab}>
	 *     <ArkTabs.Content value="learning">…</ArkTabs.Content>
	 *   </Tabs>
	 *
	 * `value` may be null: no tab is selected (a filter set elsewhere), and the
	 * first tab is the one Tab reaches. Panels, when there are any, are Ark's
	 * `Tabs.Content` passed as children, inside the tabs' context.
	 *
	 * Each tab holds a lamp (`data-part="lamp"`, hidden unless a skin lights
	 * it) and its label in its own element (`data-part="label"`), so a pressed
	 * face can move without reflowing the row.
	 */
	import type { Snippet } from 'svelte';
	import { Tabs } from '@ark-ui/svelte/tabs';

	interface Props {
		tabs: readonly TabItem[];
		/** The selected tab's value, or null for none. */
		value: string | null;
		onValueChange: (value: string) => void;
		'aria-label': string;
		variant?: TabsVariant;
		/** On the root, around the tab row and the panels. */
		class?: string;
		/** Draws a tab's face; its label by default. */
		tab?: Snippet<[TabItem]>;
		/** The panels: Ark's `Tabs.Content`. */
		children?: Snippet;
	}

	let { tabs, value, onValueChange, 'aria-label': ariaLabel, variant = 'track', class: className, tab, children }: Props = $props();

	const hasSelection = $derived(value !== null);
</script>

<Tabs.Root
	class={['ui-tabs', className]}
	data-variant={variant}
	data-no-selection={hasSelection ? undefined : ''}
	{value}
	onValueChange={(details) => onValueChange(details.value)}
>
	<Tabs.List class="ui-tabs-list" aria-label={ariaLabel}>
		{#each tabs as item, index (item.value)}
			<Tabs.Trigger
				class="ui-tabs-trigger"
				value={item.value}
				aria-label={item.ariaLabel}
				title={item.title}
				tabindex={!hasSelection && index === 0 ? 0 : undefined}
				{...item.attributes}
			>
				<span data-part="lamp" aria-hidden="true"></span>
				<span data-part="label">
					{#if tab}{@render tab(item)}{:else}{item.label}{/if}
				</span>
			</Tabs.Trigger>
		{/each}
		<Tabs.Indicator class="ui-tabs-indicator" />
	</Tabs.List>
	{@render children?.()}
</Tabs.Root>

<style>
	/*
	 * Placeholder look, from the tokens: a recessed tray with the selected tab
	 * a raised key in it (its border the accent unless the caller has its own
	 * selection colours, `.custom-selection`), or labels on a hairline with an
	 * accent underline. Every rule is in `:where()`, so a caller's class wins.
	 * Ark renders these elements, so the rules are global, keyed to the
	 * classes given above.
	 */
	:global(:where(.ui-tabs-list)) {
		position: relative;
		display: flex;
		align-items: stretch;
		gap: 2px;
		padding: 3px;
		border-radius: var(--radius-control);
		background-color: var(--well);
		box-shadow: var(--relief-inset-2);
	}
	:global(:where(.ui-tabs-trigger)) {
		position: relative;
		z-index: 1;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-height: 2rem;
		padding: 0 0.75rem;
		border: 0;
		border-radius: var(--radius-tag);
		background: none;
		color: var(--muted-foreground);
		font: inherit;
		font-weight: 500;
		cursor: pointer;
	}
	:global(:where(.ui-tabs-trigger[data-selected])) {
		color: var(--foreground);
	}
	@media (hover: hover) {
		:global(:where(.ui-tabs-trigger:hover)) {
			color: var(--ink-hover);
		}
	}
	:global(:where(.ui-tabs-trigger [data-part='lamp'])) {
		display: none;
	}
	:global(:where(.ui-tabs-trigger [data-part='label'])) {
		display: inline-flex;
		align-items: center;
	}

	/* Ark sets `--left`, `--top`, `--width` and `--height` from the selected tab, and slides between them. */
	:global(:where(.ui-tabs-indicator)) {
		--transition-duration: var(--motion-slide);
		--transition-timing-function: var(--motion-ease-out);
		top: var(--top);
		width: var(--width);
		height: var(--height);
		box-sizing: border-box;
		border: 1px solid var(--primary);
		border-radius: var(--radius-tag);
		background-color: var(--key);
		box-shadow: var(--relief-raised-2);
	}
	:global(:where(.custom-selection .ui-tabs-indicator)) {
		border-color: var(--key-line);
	}
	:global(:where(.ui-tabs[data-no-selection] .ui-tabs-indicator)) {
		visibility: hidden;
	}

	:global(:where(.ui-tabs[data-variant='line'] .ui-tabs-list)) {
		padding: 0;
		border-bottom: 1px solid var(--border);
		border-radius: 0;
		background: none;
		box-shadow: none;
	}
	:global(:where(.ui-tabs[data-variant='line'] .ui-tabs-trigger)) {
		flex: 1 1 0;
		min-height: 2.5rem;
	}
	:global(:where(.ui-tabs[data-variant='line'] .ui-tabs-indicator)) {
		top: auto;
		bottom: -1px;
		height: 2px;
		border: 0;
		border-radius: 1px;
		background-color: var(--primary);
		box-shadow: none;
	}

	/* A fingertip-sized row; the tabs fill it, so the whole key is the target. */
	@media (pointer: coarse) {
		:global(:where(.ui-tabs-list)) {
			min-height: var(--touch-target);
		}
	}
	@media (prefers-reduced-motion: reduce) {
		:global(:where(.ui-tabs-indicator)) {
			--transition-duration: 0ms;
		}
	}
</style>
