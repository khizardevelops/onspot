<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * The field that shows the chosen voice and opens where it is chosen. It
	 * is drawn as the settings selects are (a raised key on the same card
	 * stock, the same 40px and the same up/down mark when it opens a picker),
	 * so the voice row reads as one more field in the column.
	 */
	import { ChevronRight, ChevronsUpDown } from '@lucide/svelte';
	import { CONTROL_WIDTH_CLASS } from './SettingRow.svelte';

	interface Props {
		/** Id of the trigger, so the Settings row's label focuses it. */
		id: string;
		/** The chosen voice's name, or a call to choose one. */
		label: string;
		/** Second line in words: the voice's character, or what to do next. */
		detail?: string;
		/** Second line as figures, in the meta face: download size and sample rate. Wins over `detail`. */
		meta?: string;
		/** Whether what it opens is showing. */
		expanded: boolean;
		/** `dialog` for a pop-up picker; `panel` for the voice library beside the settings. */
		opens: 'dialog' | 'panel';
		/** Id of the element it opens, when that element is in the page. */
		controls?: string;
		onclick: () => void;
	}

	let { id, label, detail, meta, expanded, opens, controls, onclick }: Props = $props();
</script>

<button
	type="button"
	{id}
	class="voice-trigger {CONTROL_WIDTH_CLASS}"
	aria-haspopup={opens === 'dialog' ? 'dialog' : undefined}
	aria-expanded={expanded}
	aria-controls={controls}
	{onclick}
>
	<span class="min-w-0 flex-1 text-left">
		<span class="block truncate text-sm leading-5 font-medium">{label}</span>
		{#if meta}
			<span class="voice-trigger-detail meta">{meta}</span>
		{:else if detail}
			<span class="voice-trigger-detail text-xs leading-4 text-muted-foreground">{detail}</span>
		{/if}
	</span>
	{#if opens === 'panel'}
		<ChevronRight class="size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
	{:else}
		<ChevronsUpDown class="size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
	{/if}
</button>

<style>
	/* The raised key surface of the settings selects (app.css), with their 1px lip; the width is the column's (the class). */
	.voice-trigger {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		min-height: 2.5rem;
		padding: 0.25rem 0.75rem;
		border: 1px solid var(--key-line);
		border-radius: var(--radius-control);
		background-color: var(--key);
		background-image: var(--paper-key, none);
		background-size: var(--paper-key-size);
		background-blend-mode: var(--key-blend);
		box-shadow: var(--relief-raised-1);
		color: inherit;
		cursor: pointer;
	}
	.voice-trigger:hover {
		background-color: var(--key-hover);
	}
	.voice-trigger[aria-expanded='true'] {
		border-color: var(--primary);
	}
	.voice-trigger-detail {
		display: block;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
</style>
