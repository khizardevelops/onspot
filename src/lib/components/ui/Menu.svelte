<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script module lang="ts">
	import type { Snippet } from 'svelte';
	import type { HTMLAttributes } from 'svelte/elements';

	/** One row of a menu, or (with `section`) a labelled group of rows. */
	export interface MenuItem {
		/** What `onSelect` is told; unique within its menu. */
		value: string;
		label: string;
		/** A second, quieter line under the label. */
		description?: string;
		/** Drawn before the label (an icon). */
		before?: Snippet<[{ item: MenuItem }]>;
		/** Drawn at the row's end (a check mark, a count). */
		after?: Snippet<[{ item: MenuItem }]>;
		/** `primary` for the current page; `error` for a row that deletes. */
		color?: 'primary' | 'error';
		/** A rule above or below the row (or the whole section), between groups of actions. */
		divider?: { top?: boolean; bottom?: boolean };
		/** A group headed by `label`, whose rows are `items`. */
		section?: boolean;
		items?: MenuItem[];
		/** The row acts without closing the menu (two on/off rows set together, a fold). */
		keepOpenOnSelect?: boolean;
		disabled?: boolean;
		/** `radio`: one choice among the rows beside it; `checkbox`: an on/off row. */
		type?: 'radio' | 'checkbox';
		/** Whether a radio row is the current choice, or a checkbox row is on. */
		checked?: boolean;
		/** A row that shows more rows in place (the take's voices) says whether they show. */
		expanded?: boolean;
	}

	/** The attributes and handlers the menu puts on its trigger; spread them onto the trigger element. */
	export type MenuTriggerProps = HTMLAttributes<HTMLElement>;

	/** A menu's rows as they are drawn: a labelled section, a run of radio rows (one choice), or a plain row. */
	type MenuBlock =
		| { kind: 'section'; item: MenuItem }
		| { kind: 'radios'; rows: MenuItem[] }
		| { kind: 'row'; item: MenuItem };

	/**
	 * Gathers neighbouring radio rows into one choice, so screen readers hear
	 * them as a set (a section whose rows are all radios is a set already).
	 */
	function blocksOf(items: MenuItem[]): MenuBlock[] {
		const blocks: MenuBlock[] = [];

		for (const item of items) {
			const previous = blocks.at(-1);
			const isRadioRow = !item.section && item.type === 'radio';

			if (item.section) blocks.push({ kind: 'section', item });
			else if (isRadioRow && previous?.kind === 'radios') previous.rows.push(item);
			else if (isRadioRow) blocks.push({ kind: 'radios', rows: [item] });
			else blocks.push({ kind: 'row', item });
		}

		return blocks;
	}

	/** The chosen row of a set of radio rows, if any. */
	function chosenValue(rows: MenuItem[]): string | undefined {
		return rows.find((row) => row.checked)?.value;
	}
</script>

<script lang="ts">
	/**
	 * A menu of actions on Ark's Menu, opened by its trigger:
	 *
	 *   <Menu items={actions} placement="bottom-end" onSelect={act}>
	 *     {#snippet trigger(props)}<Button {...props} aria-label="More">…</Button>{/snippet}
	 *   </Menu>
	 *
	 * It opens on a click or a tap only (never on hover or focus), exists only
	 * while open (a take card carries three, a Practice page dozens), keeps its
	 * order whichever side it opens on (a phone's bar is at the bottom), and
	 * closes on a pick, outside, on Escape, Android's Back, or when the page
	 * under it scrolls, giving focus back to its trigger. Arrow keys, Home/End
	 * and typeahead move along it; Enter picks.
	 *
	 * Rows are `MenuItem`s; a `radio` or `checkbox` row tells screen readers
	 * whether it is checked, and the caller draws its mark (`after`). Every row
	 * goes to `onSelect`, which does what the row says.
	 */
	import { Menu, useMenu } from '@ark-ui/svelte/menu';
	import { Portal } from '@ark-ui/svelte/portal';
	import type { Placement } from '@floating-ui/dom';
	import { closeOnBack } from '#lib/platform/backButton.svelte.js';
	import { closesOnPageScroll, closesOnTouchOutside, menuPlacement } from './positioning.js';

	interface Props {
		items: MenuItem[];
		/** Runs for every row picked, checkable rows included. */
		onSelect?: (item: MenuItem) => void;
		/** Where the menu opens against its trigger (it moves to the other side when there is no room). */
		placement?: Placement;
		/** Whether the menu is open: bind it to follow it (it only reports; the menu opens and closes itself). */
		open?: boolean;
		/** The trigger element, given the menu's attributes and handlers to spread. */
		trigger: Snippet<[MenuTriggerProps]>;
	}

	let { items, onSelect, placement = 'bottom-start', open = $bindable(false), trigger }: Props = $props();

	const menuId = $props.id();
	const triggerId = `${menuId}-trigger`;
	/*
	 * The menu keeps its own open state, which `open` mirrors. Held by the
	 * caller instead, a menu closed by a tap on another menu's trigger gave
	 * focus back to its own trigger after the other one had opened, which
	 * closed that one too.
	 */
	const menu = useMenu(() => ({
		id: menuId,
		ids: { trigger: triggerId },
		positioning: menuPlacement(() => document.getElementById(triggerId), placement),
		onSelect: select,
		onOpenChange: ({ open: next }: { open: boolean }) => (open = next)
	}));

	function closeMenu(): void {
		menu().api.setOpen(false);
	}

	// Android Back closes an open menu instead of leaving the page.
	closeOnBack(() => open, closeMenu);

	/** The row a value belongs to, sections searched too. */
	function itemFor(value: string, among: MenuItem[] = items): MenuItem | undefined {
		for (const item of among) {
			if (item.value === value) return item;
			const inside = item.items ? itemFor(value, item.items) : undefined;
			if (inside) return inside;
		}
		return undefined;
	}

	function select({ value }: { value: string }): void {
		const item = itemFor(value);
		if (item) onSelect?.(item);
	}
</script>

{#snippet rowContent(item: MenuItem)}
	{#if item.before}<span class="menu-row-icon">{@render item.before({ item })}</span>{/if}
	<span class="menu-row-text">
		<Menu.ItemText class="menu-row-label">{item.label}</Menu.ItemText>
		{#if item.description}<span class="menu-row-description">{item.description}</span>{/if}
	</span>
	{#if item.after}<span class="menu-row-end">{@render item.after({ item })}</span>{/if}
{/snippet}

{#snippet row(item: MenuItem)}
	{#if item.divider?.top}<Menu.Separator class="menu-separator" />{/if}
	{#if item.type === 'radio'}
		<Menu.RadioItem class="menu-row" value={item.value} disabled={item.disabled} closeOnSelect={!item.keepOpenOnSelect}>
			{@render rowContent(item)}
		</Menu.RadioItem>
	{:else if item.type === 'checkbox'}
		<Menu.CheckboxItem
			class="menu-row"
			value={item.value}
			checked={item.checked ?? false}
			disabled={item.disabled}
			closeOnSelect={!item.keepOpenOnSelect}
		>
			{@render rowContent(item)}
		</Menu.CheckboxItem>
	{:else}
		<Menu.Item
			class="menu-row"
			value={item.value}
			disabled={item.disabled}
			closeOnSelect={!item.keepOpenOnSelect}
			data-color={item.color}
			aria-expanded={item.expanded}
		>
			{@render rowContent(item)}
		</Menu.Item>
	{/if}
	{#if item.divider?.bottom}<Menu.Separator class="menu-separator" />{/if}
{/snippet}

{#snippet section(item: MenuItem)}
	{@const rows = item.items ?? []}
	{#if item.divider?.top}<Menu.Separator class="menu-separator" />{/if}
	{#if rows.length > 0 && rows.every((candidate) => candidate.type === 'radio')}
		<!-- A section of choices is one set, named by its label. -->
		<Menu.RadioItemGroup class="menu-group" value={chosenValue(rows)}>
			<Menu.ItemGroupLabel class="menu-group-label">{item.label}</Menu.ItemGroupLabel>
			{#each rows as candidate (candidate.value)}{@render row(candidate)}{/each}
		</Menu.RadioItemGroup>
	{:else}
		<Menu.ItemGroup class="menu-group">
			<Menu.ItemGroupLabel class="menu-group-label">{item.label}</Menu.ItemGroupLabel>
			{@render rowsOf(rows)}
		</Menu.ItemGroup>
	{/if}
	{#if item.divider?.bottom}<Menu.Separator class="menu-separator" />{/if}
{/snippet}

{#snippet rowsOf(rowItems: MenuItem[])}
	{#each blocksOf(rowItems) as block, index (index)}
		{#if block.kind === 'section'}
			{@render section(block.item)}
		{:else if block.kind === 'radios'}
			<!-- Choices outside a section of their own are the menu's choice, named by its trigger. -->
			<Menu.RadioItemGroup class="menu-group" value={chosenValue(block.rows)} aria-labelledby={triggerId}>
				{#each block.rows as candidate (candidate.value)}{@render row(candidate)}{/each}
			</Menu.RadioItemGroup>
		{:else}
			{@render row(block.item)}
		{/if}
	{/each}
{/snippet}

<Menu.RootProvider value={menu} lazyMount unmountOnExit>
	<Menu.Trigger>
		{#snippet asChild(props)}{@render trigger(props())}{/snippet}
	</Menu.Trigger>

	<Portal>
		<Menu.Positioner class="menu-positioner">
			<Menu.Content class="menu" {@attach closesOnPageScroll(closeMenu)}
				{@attach closesOnTouchOutside(() => document.getElementById(triggerId), closeMenu)}
			>
				{@render rowsOf(items)}
			</Menu.Content>
		</Menu.Positioner>
	</Portal>
</Menu.RootProvider>

<style>
	/*
	 * A slip of card lifted off the page: as wide as its longest row, never
	 * larger than the room left in the window (it scrolls inside then).
	 */
	/* Above the page's own layers (the take deck, the bar); Zag lifts the positioner to its content's layer. */
	:global(.menu) {
		z-index: 1000;
		max-width: var(--available-width);
		max-height: var(--available-height);
		padding: 0.25rem;
		overflow-y: auto;
		overscroll-behavior: contain;
		border-radius: var(--radius);
		background-color: var(--card);
		box-shadow: var(--shadow-float);
		color: var(--foreground);
		font-size: 0.875rem;
		outline: none;
	}
	:global(.menu[data-state='open']) {
		animation: menu-in var(--motion-pop-in) var(--motion-ease-sine-out);
	}
	:global(.menu[data-state='closed']) {
		animation: menu-out var(--motion-pop-out) var(--motion-ease-sine-out) forwards;
	}
	@keyframes -global-menu-in {
		from {
			opacity: 0;
		}
	}
	@keyframes -global-menu-out {
		to {
			opacity: 0;
		}
	}

	:global(.menu-row) {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		min-height: var(--menu-row-height);
		padding: 0.375rem 0.5rem;
		border-radius: var(--radius-tag);
		cursor: pointer;
		user-select: none;
	}
	:global(.menu-row[data-highlighted]) {
		background-color: var(--control);
	}
	:global(.menu-row[data-disabled]) {
		opacity: 0.5;
		cursor: not-allowed;
	}
	:global(.menu-row[data-color='primary']) {
		color: var(--primary);
	}
	:global(.menu-row[data-color='error']) {
		color: var(--error);
	}
	:global(.menu-row-icon) {
		display: grid;
		flex: none;
		place-items: center;
		width: 1.25rem;
	}
	:global(.menu-row-text) {
		flex: 1 1 auto;
		min-width: 0;
	}
	:global(.menu-row-label) {
		display: block;
		line-height: 1.25rem;
	}
	:global(.menu-row-description) {
		display: block;
		color: var(--muted-foreground);
		font-size: 0.8125rem;
		line-height: 1.125rem;
	}
	:global(.menu-row-end) {
		display: flex;
		flex: none;
		align-items: center;
		margin-inline-start: 0.5rem;
	}
	:global(.menu-group-label) {
		padding: 0.375rem 0.5rem 0.25rem;
		color: var(--muted-foreground);
		font-size: 0.75rem;
		font-weight: 500;
	}
	:global(.menu-separator) {
		height: 1px;
		margin: 0.25rem 0;
		border: 0;
		background-color: var(--border);
	}
</style>
