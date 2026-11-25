<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * One processing step (speech-to-text, the LLM, text-to-speech): its name
	 * and state, what it does, where it runs (Local or Cloud), and the settings
	 * of that choice, which open under it in an inset panel: Ark's
	 * Collapsible, the summary its trigger. A row's settings are built the
	 * first time it opens, then kept (hidden), so it reopens at once; all
	 * three used to be built with the Settings page, which made it slow to
	 * open. They show at once, with the panel's own reveal.
	 */
	import type { Snippet } from 'svelte';
	import { Collapsible } from '@ark-ui/svelte/collapsible';
	import SegmentedControl from '#lib/components/ui/SegmentedControl.svelte';
	import { ChevronDown } from '@lucide/svelte';
	import type { ProcessingTarget } from '#lib/stores/processing.js';

	interface Props {
		id: ProcessingTarget;
		title: string;
		hint: string;
		mode: 'local' | 'cloud';
		/** The step's state in a word or two: "Ready", "Not installed", … */
		status: string;
		ready: boolean;
		open: boolean;
		/** Cloud-only languages lock this row to Cloud (the hint says so). */
		localAllowed?: boolean;
		onToggle: () => void;
		onModeChange: (value: string) => void;
		children: Snippet;
	}

	let {
		id,
		title,
		hint,
		mode,
		status,
		ready,
		open,
		localAllowed = true,
		onToggle,
		onModeChange,
		children
	}: Props = $props();
</script>

<Collapsible.Root class="capability" ids={{ root: id, content: `${id}-detail` }} {open} onOpenChange={onToggle} lazyMount>
	<div class="capability-header">
		<!-- The whole summary (name, state, what it does) is the disclosure; its chevron is part of it. -->
		<Collapsible.Trigger>
			{#snippet asChild(triggerProps)}
				<button {...triggerProps({ class: 'capability-summary' })}>
					<span class="capability-title">
						<span class="text-sm leading-5 font-medium">{title}</span>
						<span class="status-text" data-ready={ready}><span aria-hidden="true">·</span> {status}</span>
						<ChevronDown class="capability-chevron size-4" aria-hidden="true" />
					</span>
					<span class="block text-xs leading-4 text-muted-foreground">{hint}</span>
				</button>
			{/snippet}
		</Collapsible.Trigger>

		<SegmentedControl
			value={mode}
			options={[
				{ value: 'local', label: 'Local' },
				{ value: 'cloud', label: 'Cloud' }
			]}
			ariaLabel={`${title} processing`}
			size="sm"
			disabled={!localAllowed}
			onValueChange={onModeChange}
		/>
	</div>

	<Collapsible.Content>
		<!-- The panel is the rows' own container, so they lay out by its width. -->
		<div class="setting-panel setting-reveal @container/field-group">
			{@render children()}
		</div>
	</Collapsible.Content>
</Collapsible.Root>

<style>
	/* Stacked on a narrow sheet: summary, then Local/Cloud under it; side by side once there is room. */
	.capability-header {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 0.5rem;
		padding: 0.75rem 0;
	}
	@container field-group (min-width: 28rem) {
		.capability-header {
			flex-direction: row;
			align-items: center;
			justify-content: space-between;
			gap: 1.5rem;
		}
	}

	.capability-summary {
		display: flex;
		flex: 1 1 auto;
		flex-direction: column;
		gap: 0.125rem;
		min-width: 0;
		padding: 0;
		border: 0;
		border-radius: var(--radius-control);
		background: none;
		color: inherit;
		text-align: left;
		cursor: pointer;
	}
	.capability-title {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.375rem;
	}

	/* A state, not an action: plain 12px text after a dot, green only once the step is ready. */
	.status-text {
		font-size: 0.75rem;
		line-height: 1rem;
		color: var(--muted-foreground);
	}
	.status-text[data-ready='true'] {
		color: var(--good);
	}

	.capability-summary :global(.capability-chevron) {
		color: var(--muted-foreground);
	}
	.capability-summary:hover :global(.capability-chevron) {
		color: var(--foreground);
	}
	.capability-summary[data-state='open'] :global(.capability-chevron) {
		rotate: 180deg;
	}
</style>
