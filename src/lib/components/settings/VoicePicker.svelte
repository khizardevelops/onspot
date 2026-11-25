<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts" module>
	export interface VoiceOption {
		value: string;
		label: string;
		/** Second line in words: character, accent, why it is unavailable, … */
		description?: string;
		/** A figure shown in the picker only, in the meta face: a saved voice's raw id. */
		meta?: string;
	}
</script>

<script lang="ts">
	/**
	 * The cloud voice field and the dialog it opens: the provider's voices as
	 * a list on hairlines (searchable once it is long), the chosen one marked
	 * by an accent rule and a check, with the section's preview in the footer.
	 */
	import type { Snippet } from 'svelte';
	import Dialog from '#lib/components/ui/Dialog.svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import { Toggle } from '@ark-ui/svelte/toggle';
	import TextField from '#lib/components/ui/TextField.svelte';
	import VoiceTrigger from '#lib/components/settings/VoiceTrigger.svelte';
	import { Check, X } from '@lucide/svelte';

	interface Props {
		/** Id of the trigger, so the Settings row's label focuses it. */
		id: string;
		/** Dialog title and accessible name, e.g. "ElevenLabs voice". */
		title: string;
		options: VoiceOption[];
		value: string;
		onchange: (value: string) => void;
		/** Rendered in the dialog footer, e.g. the section's preview button. */
		footer?: Snippet;
		/** Muted note under the footer, e.g. a refresh result. */
		note?: string;
	}

	let { id, title, options, value, onchange, footer, note }: Props = $props();

	let open = $state(false);
	let query = $state('');
	let dialogRoot = $state<HTMLElement | null>(null);
	let listElement = $state<HTMLElement | null>(null);
	const current = $derived(options.find((option) => option.value === value));
	const searchable = $derived(options.length > 6);
	const filtered = $derived.by(() => {
		const needle = query.trim().toLowerCase();
		if (!needle) return options;
		return options.filter(
			(option) =>
				option.label.toLowerCase().includes(needle) ||
				option.description?.toLowerCase().includes(needle)
		);
	});

	function show(): void {
		query = '';
		open = true;
	}

	/**
	 * A long list opens with its search field ready for typing, with a fine
	 * pointer only: focusing the field on a phone pops the keyboard over a list
	 * the learner usually just wants to scan. Otherwise the close key, first.
	 */
	function searchFieldFirst(): HTMLElement | null {
		if (!searchable || !matchMedia('(pointer: fine)').matches) return null;
		return document.getElementById('voice-picker-search');
	}

	/** Arrow keys walk the options, so a long list is not a Tab marathon. */
	function onListKeydown(event: KeyboardEvent): void {
		if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp' && event.key !== 'Home' && event.key !== 'End') {
			return;
		}
		const items = [...(listElement?.querySelectorAll<HTMLButtonElement>('.voice-option') ?? [])];
		if (items.length === 0) return;
		const active = document.activeElement;
		const typing = active instanceof HTMLInputElement;
		// Home/End belong to the text field while someone is typing a search.
		if (typing && (event.key === 'Home' || event.key === 'End')) return;
		event.preventDefault();
		if (event.key === 'Home') return items[0].focus();
		if (event.key === 'End') return items.at(-1)?.focus();
		const index = items.indexOf(active as HTMLButtonElement);
		if (index === -1) return items[0].focus();
		const next = event.key === 'ArrowDown' ? index + 1 : index - 1;
		items[Math.max(0, Math.min(items.length - 1, next))]?.focus();
	}

	function choose(next: string): void {
		if (!next) return;
		onchange(next);
	}

	// Listen on the dialog node rather than a template handler: the keys belong to
	// the picker as a whole (search field included), not to one inner element.
	$effect(() => {
		if (!open || !dialogRoot) return;
		const node = dialogRoot;
		node.addEventListener('keydown', onListKeydown);
		return () => node.removeEventListener('keydown', onListKeydown);
	});
</script>

<VoiceTrigger
	{id}
	label={current?.label ?? 'Choose a voice'}
	detail={current?.description}
	expanded={open}
	opens="dialog"
	onclick={show}
/>

<Dialog bind:open class="voice-picker" initialFocus={searchFieldFirst} aria-labelledby="voice-picker-title">
	<!-- svelte-ignore a11y_no_static_element_interactions -->
	<div bind:this={dialogRoot} class="voice-dialog" data-voice-picker>
		<header class="voice-dialog-header">
			<h2 id="voice-picker-title" class="voice-dialog-title">{title}</h2>
			<button
				type="button"
				class="voice-dialog-close"
				aria-label="Close voice picker"
				onclick={() => (open = false)}
			>
				<X class="size-4" aria-hidden="true" />
			</button>
		</header>

		{#if searchable}
			<div class="voice-dialog-search">
				<TextField
					id="voice-picker-search"
					placeholder="Search by name or accent"
					aria-label="Search voices"
					bind:value={query}
				/>
			</div>
		{/if}

		<!-- The chosen row's mark is its accent rule and check (settings.css), not the app's accent border. -->
		<div
			bind:this={listElement}
			class="voice-dialog-list choice-list custom-selection"
			role="group"
			aria-labelledby="voice-picker-title"
		>
			{#each filtered as option (option.value)}
				{@const selected = option.value === value}
				<!-- Pressing the chosen voice again keeps it: one voice is always chosen. -->
				<Toggle.Root
					class="voice-option choice-row"
					data-selected={selected}
					bind:pressed={() => selected, () => choose(option.value)}
				>
					<span class="choice-name">
						{option.label}
						{#if selected}<Check class="size-4" aria-hidden="true" />{/if}
					</span>
					{#if option.description}
						<span class="voice-option-detail">{option.description}</span>
					{/if}
					{#if option.meta}
						<span class="meta block break-all">{option.meta}</span>
					{/if}
				</Toggle.Root>
			{:else}
				<p class="voice-dialog-empty">No voice matches “{query.trim()}”</p>
			{/each}
		</div>

		<footer class="voice-dialog-footer">
			{#if note}
				<p class="voice-dialog-note">{note}</p>
			{/if}
			<div class="flex flex-wrap items-center justify-end gap-2">
				{#if footer}{@render footer()}{/if}
				<Button variant="primary" onclick={() => (open = false)}>Done</Button>
			</div>
		</footer>
	</div>
</Dialog>

<style>
	/* The list runs edge to edge; the header and footer pad themselves. */
	:global(.dialog.voice-picker) {
		max-width: min(30rem, calc(var(--ui-vw) - 2rem));
		padding: 0;
	}
	.voice-dialog {
		display: flex;
		flex-direction: column;
		max-height: min(38rem, calc(var(--ui-vh) - 4rem));
		padding: 1rem 0 0;
	}
	.voice-dialog-header {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		flex: 0 0 auto;
		padding: 0 1rem 0.75rem 1.25rem;
	}
	.voice-dialog-title {
		flex: 1 1 auto;
		min-width: 0;
		margin: 0;
		font-size: 1rem;
		line-height: 1.5rem;
		font-weight: 500;
	}
	.voice-dialog-close {
		display: grid;
		place-items: center;
		flex-shrink: 0;
		width: 32px;
		height: 32px;
		padding: 0;
		border: 0;
		border-radius: var(--radius-control);
		background: none;
		color: var(--muted-foreground);
		cursor: pointer;
	}
	.voice-dialog-close:hover {
		color: var(--foreground);
		background: var(--surface-2);
	}

	.voice-dialog-search {
		flex: 0 0 auto;
		padding: 0 1.25rem 0.5rem;
	}

	.voice-dialog-list {
		flex: 1 1 auto;
		overflow-y: auto;
		overscroll-behavior: contain;
		min-height: 0;
		padding: 0 1.25rem 0.5rem;
	}
	/* Each voice is an Ark toggle (its own component), so the row is styled through the list. */
	.voice-dialog-list :global(.voice-option) {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 0.125rem;
		width: 100%;
		padding: 0.625rem 0.75rem;
		background: none;
		color: inherit;
		cursor: pointer;
		text-align: left;
	}
	.voice-dialog-list :global(.voice-option:hover) {
		background: color-mix(in srgb, var(--surface-2) 60%, transparent);
	}
	.voice-option-detail {
		font-size: 0.75rem;
		line-height: 1rem;
		color: var(--muted-foreground);
	}
	.voice-dialog-empty {
		padding: 1.5rem 0.75rem;
		font-size: 0.8125rem;
		line-height: 1.25rem;
		color: var(--muted-foreground);
	}

	.voice-dialog-footer {
		display: flex;
		flex: 0 0 auto;
		flex-direction: column;
		gap: 0.5rem;
		padding: 0.75rem 1.25rem 1rem;
		border-top: 1px solid var(--border);
	}
	.voice-dialog-note {
		font-size: 0.75rem;
		line-height: 1rem;
		color: var(--muted-foreground);
	}
	@media (min-width: 640px) {
		.voice-dialog-note {
			text-align: right;
		}
	}
</style>
