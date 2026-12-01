<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script module lang="ts">
	/** One choice in a select. */
	export interface SelectOption {
		value: string;
		label: string;
		/** A caption under the label in the open list only; the closed field shows just the label. */
		description?: string;
		/** Shown greyed out and not choosable (an option this build does not offer yet). */
		disabled?: boolean;
		/** Optional section heading in the open list. */
		group?: string;
	}
</script>

<script lang="ts">
	/**
	 * A dropdown of choices, on Ark's Select: a field showing the current
	 * choice's label, and a list that opens beside it.
	 *
	 *   <Select id="level" label="Your level" options={levels} value={level} onchange={setLevel} />
	 *
	 * It behaves like a native picker: the list opens at the current choice
	 * (centred, however long the list), keeps its order whichever side it opens
	 * on, closes on a pick and gives focus back to the field, and closes when
	 * the page under it scrolls or Android's Back is pressed. A `<label for={id}>`
	 * elsewhere names and opens it. Arrow keys, Home/End, typeahead, Enter and
	 * Escape work as in a native picker.
	 *
	 * `searchable` adds a filter above the options, for long lists. With a
	 * fine pointer, typing goes straight into it; on a touch screen it waits to
	 * be tapped, so the keyboard does not cover a list that is usually scrolled.
	 */
	import { ChevronsUpDown } from '@lucide/svelte';
	import { Portal } from '@ark-ui/svelte/portal';
	import { Select, createListCollection, useSelect, type SelectScrollToIndexDetails } from '@ark-ui/svelte/select';
	import TextField from './TextField.svelte';
	import { closeOnBack } from '#lib/platform/backButton.svelte.js';
	import { cssZoomOf } from '#lib/utils/floatingZoom.js';
	import { closesOnPageScroll, closesOnTouchOutside, nearTrigger } from './positioning.js';

	interface Props {
		/** The field's id, so a `<label for>` elsewhere focuses and opens it. */
		id: string;
		/** Accessible name of the field and its list. */
		label: string;
		options: SelectOption[];
		value: string;
		onchange: (value: string) => void;
		/** Classes for the select's outer element (its width). */
		class?: string;
		/** Greys the whole field out (what it tunes is switched off). */
		disabled?: boolean;
		/** A filter field above the options, for long lists (36 languages). */
		searchable?: boolean;
		/** Section headings, in display order, when options carry `group`. */
		groupOrder?: readonly string[];
		/** What the closed field says while nothing is chosen. */
		placeholder?: string;
	}

	let {
		id,
		label,
		options,
		value,
		onchange,
		class: className = '',
		disabled = false,
		searchable = false,
		groupOrder,
		placeholder
	}: Props = $props();

	let open = $state(false);
	let query = $state('');

	/** What the filter matches: an option's label or its caption. */
	function matchesQuery(option: SelectOption, search: string): boolean {
		const label = option.label.toLowerCase();
		const description = option.description?.toLowerCase() ?? '';
		return label.includes(search) || description.includes(search);
	}

	const search = $derived(query.trim().toLowerCase());
	const shownOptions = $derived(search ? options.filter((option) => matchesQuery(option, search)) : options);
	const grouped = $derived(options.some((option) => option.group));
	const collection = $derived(
		createListCollection({
			items: shownOptions,
			groupBy: grouped ? (option) => option.group ?? '' : undefined,
			groupSort: groupOrder ? [...groupOrder] : undefined
		})
	);

	/** The typing-friendly pointer that gets the filter focused as the list opens. */
	const finePointer = typeof matchMedia === 'function' && matchMedia('(pointer: fine)').matches;

	// A list opens unfiltered.
	$effect(() => {
		if (!open) query = '';
	});

	/** Filtering highlights the first match, so Enter picks it; an empty filter goes back to the current choice. */
	function filterTo(next: string): void {
		query = next;
		const firstMatch = shownOptions.find((option) => !option.disabled);
		const highlighted = search ? firstMatch?.value : value;
		if (highlighted !== undefined) select().setHighlightValue(highlighted);
	}

	/** Space, Home and End edit the filter's text; the list would take them as "pick" and "jump". */
	function keepEditingKeys(event: KeyboardEvent): void {
		if (event.key === ' ' || event.key === 'Home' || event.key === 'End') event.stopPropagation();
	}

	function pick({ value: picked }: { value: string[] }): void {
		const next = picked[0];
		if (next !== undefined && next !== value) onchange(next);
	}

	/**
	 * Scrolls the options to the highlighted one: into the middle as the list
	 * opens (at the current choice), and just into view while the keyboard
	 * moves along it. Only the options scroll: scrolling the page would close
	 * the list.
	 */
	function scrollToHighlighted({ immediate, getElement }: SelectScrollToIndexDetails): void {
		const option = getElement();
		const list = option?.closest<HTMLElement>('.select-options');
		if (!option || !list) return;

		const listBox = list.getBoundingClientRect();
		const optionBox = option.getBoundingClientRect();
		const zoom = cssZoomOf(list);

		if (immediate) {
			const offCentre = optionBox.top + optionBox.height / 2 - (listBox.top + listBox.height / 2);
			list.scrollTop += offCentre / zoom;
			return;
		}

		if (optionBox.top < listBox.top) list.scrollTop -= (listBox.top - optionBox.top) / zoom;
		else if (optionBox.bottom > listBox.bottom) list.scrollTop += (optionBox.bottom - listBox.bottom) / zoom;
	}

	/*
	 * The select keeps its own open state, which `open` here mirrors. Held
	 * from outside, a list closed by a tap on another field gave the focus back
	 * to its own field after the other list had opened, which closed that one.
	 */
	const select = useSelect(() => ({
		id: `${id}-select`,
		ids: { trigger: id },
		collection,
		value: [value],
		onValueChange: pick,
		onOpenChange: ({ open: next }: { open: boolean }) => (open = next),
		disabled,
		// A filter sits beside the options, so the list is a dialog holding a listbox rather than a listbox itself.
		composite: !searchable,
		// A list wider than its field lines up with the field's right edge, the column it belongs to.
		positioning: nearTrigger(() => document.getElementById(id), 'bottom-end'),
		scrollToIndexFn: scrollToHighlighted
	}));

	function closeList(): void {
		select().setOpen(false);
	}

	// Android Back closes an open list, as it does a native picker, instead of leaving the page.
	closeOnBack(() => open, closeList);
</script>

{#snippet optionRow(option: SelectOption)}
	<Select.Item item={option} class="select-option">
		<span class="select-option-text">
			<Select.ItemText class="select-option-label">{option.label}</Select.ItemText>
			{#if option.description}
				<span class="select-option-description">{option.description}</span>
			{/if}
		</span>
		<Select.ItemIndicator class="select-option-check">
			<svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true"><path d="M8 12l3 3l5 -5" /></svg>
		</Select.ItemIndicator>
	</Select.Item>
{/snippet}

<Select.RootProvider class="ui-select {className}" value={select} lazyMount unmountOnExit>
	<Select.Label class="sr-only">{label}</Select.Label>
	<Select.Trigger class="select-field">
		<Select.ValueText class="select-value" {placeholder} />
		<Select.Indicator class="select-indicator">
			<ChevronsUpDown size={14} aria-hidden="true" />
		</Select.Indicator>
	</Select.Trigger>

	<Portal>
		<Select.Positioner class="select-positioner">
			<Select.Content class="select-list" {@attach closesOnPageScroll(closeList)}
				{@attach closesOnTouchOutside(() => document.getElementById(id), closeList)}
			>
				{#if searchable}
					<TextField
						type="search"
						class="select-filter"
						placeholder="Type to filter"
						aria-label={`Filter: ${label}`}
						autocomplete="off"
						data-autofocus={finePointer || undefined}
						data-no-autofocus={!finePointer || undefined}
						bind:value={() => query, filterTo}
						onkeydown={keepEditingKeys}
					/>
				{/if}
				<Select.List class="select-options">
					{#if shownOptions.length === 0}
						<p class="select-empty">No items</p>
					{:else if grouped}
						{#each collection.group() as [group, items] (group)}
							<Select.ItemGroup class="select-group">
								{#if group}<Select.ItemGroupLabel class="select-group-label">{group}</Select.ItemGroupLabel>{/if}
								{#each items as option (option.value)}
									{@render optionRow(option)}
								{/each}
							</Select.ItemGroup>
						{/each}
					{:else}
						{#each shownOptions as option (option.value)}
							{@render optionRow(option)}
						{/each}
					{/if}
				</Select.List>
			</Select.Content>
		</Select.Positioner>
	</Portal>
</Select.RootProvider>

<style>
	/* The closed field: a raised key showing the current choice. */
	:global(.ui-select) {
		min-width: 0;
	}
	:global(.ui-select .select-field) {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		width: 100%;
		min-width: 0;
		height: 2.5rem;
		padding: 0 0.625rem 0 0.75rem;
		border: 1px solid var(--key-line);
		border-radius: var(--radius-control);
		background-color: var(--key);
		box-shadow: var(--relief-raised-1);
		color: var(--foreground);
		font: inherit;
		font-size: 0.875rem;
		text-align: start;
		cursor: pointer;
	}
	@media (hover: hover) {
		:global(.ui-select .select-field:hover) {
			background-color: var(--key-hover);
		}
	}
	:global(.ui-select .select-field[data-disabled]) {
		opacity: 0.5;
		cursor: not-allowed;
	}
	:global(.ui-select .select-value) {
		flex: 1 1 auto;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	:global(.ui-select .select-indicator) {
		display: grid;
		flex: none;
		color: var(--muted-foreground);
	}

	/*
	 * The open list: a slip of card lifted off the page, at least as wide as
	 * its field, never wider than the window, and at most about eight options
	 * or half the screen tall (the options scroll inside).
	 */
	/* Above the page's own layers (the take deck, the bar); Zag lifts the positioner to its content's layer. */
	:global(.select-list) {
		z-index: 1000;
		display: flex;
		flex-direction: column;
		min-width: var(--reference-width);
		max-width: var(--available-width);
		max-height: min(20rem, calc(var(--ui-vh) / 2), var(--available-height));
		overflow: hidden;
		border-radius: var(--radius);
		background-color: var(--card);
		box-shadow: var(--shadow-float);
		color: var(--foreground);
		font-size: 0.875rem;
		outline: none;
	}
	:global(.select-list[data-state='open']) {
		animation: select-list-in var(--motion-pop-in) var(--motion-ease-sine-out);
	}
	:global(.select-list[data-state='closed']) {
		animation: select-list-out var(--motion-pop-out) var(--motion-ease-sine-out) forwards;
	}
	@keyframes -global-select-list-in {
		from {
			opacity: 0;
		}
	}
	@keyframes -global-select-list-out {
		to {
			opacity: 0;
		}
	}

	:global(.select-filter) {
		flex: none;
		margin: 0.25rem 0.25rem 0;
	}

	:global(.select-options) {
		min-height: 0;
		padding: 0.25rem;
		overflow-y: auto;
		overscroll-behavior: contain;
		outline: none;
	}
	:global(.select-group) {
		padding-block: 0.25rem;
	}
	:global(.select-group + .select-group) {
		border-top: 1px solid var(--border);
	}
	:global(.select-group-label) {
		padding: 0.25rem 0.625rem 0.125rem;
		color: var(--muted-foreground);
		font-size: 0.6875rem;
		font-weight: 600;
		letter-spacing: 0.055em;
		text-transform: uppercase;
	}
	/* An option is at most 22rem wide; a long caption wraps under its label instead of stretching the list. */
	:global(.select-option) {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		min-height: var(--menu-row-height);
		padding: 0.375rem 0.5rem 0.375rem 0.625rem;
		border-radius: var(--radius-tag);
		cursor: pointer;
	}
	:global(.select-option[data-highlighted]) {
		background-color: var(--control);
	}
	:global(.select-option[data-disabled]) {
		opacity: 0.5;
		cursor: not-allowed;
	}
	:global(.select-option-text) {
		flex: 1 1 auto;
		min-width: 0;
		max-width: 22rem;
	}
	:global(.select-option-label) {
		display: block;
		line-height: 1.25rem;
	}
	:global(.select-option-description) {
		display: block;
		color: var(--muted-foreground);
		font-size: 0.75rem;
		line-height: 1rem;
	}
	/* The check keeps its room on every row, so the labels line up whether or not they are chosen. */
	:global(.select-option-check) {
		display: grid;
		flex: none;
		place-items: center;
		width: 1rem;
		color: var(--primary);
	}
	:global(.select-option-check[hidden]) {
		display: grid;
		visibility: hidden;
	}
	:global(.select-option-check path) {
		fill: none;
		stroke: currentColor;
		stroke-width: 2;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	:global(.select-empty) {
		padding: 0.5rem 0.625rem;
		color: var(--muted-foreground);
	}
</style>
