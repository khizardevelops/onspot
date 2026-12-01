<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * Settings → Learning → Text size: the way into the live preview (a
	 * session on the practice screen, where each text is sized by tapping it;
	 * see `routes/settings/text-size`), the sizes that differ from 100%, and
	 * the resets. The sizes belong to this device (`stores/textSize.svelte.ts`).
	 */
	import { goto } from '$app/navigation';
	import { pageHref } from '#lib/pages.js';
	import {
		TEXT_DEVICES,
		changedTextSizes,
		currentTextDevice,
		resetTextDevice,
		resetTextScales,
		type ChangedTextSize
	} from '#lib/stores/textSize.svelte.js';
	import SettingsSection from './SettingsSection.svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import { RotateCcw, Type } from '@lucide/svelte';

	const device = $derived(currentTextDevice());
	const deviceLabel = $derived(TEXT_DEVICES.find((layout) => layout.id === device)?.label ?? '');
	const changed = $derived(changedTextSizes());
	/** The changed sizes, grouped by layout, this one first. */
	const changedByDevice = $derived(
		[...TEXT_DEVICES]
			.sort((a, b) => Number(b.id === device) - Number(a.id === device))
			.map((layout) => ({ layout, sizes: changed.filter((size) => size.device === layout.id) }))
			.filter((group) => group.sizes.length > 0)
	);
	/* Each reset shows only when it would change something, and "all" only when it reaches past this layout. */
	const changedHere = $derived(changed.some((size) => size.device === device));
	const changedElsewhere = $derived(changed.some((size) => size.device !== device));

	function percent(size: ChangedTextSize): string {
		return `${Math.round(size.scale * 100)}%`;
	}
</script>

<SettingsSection id="text-size" title="Text size">
	<div class="text-size">
		<p class="text-size-intro">
			Open a sample session and tap any text to resize it. Phones, tablets and desktops keep their own
			sizes, and so do short and long takes.
		</p>

		<Button onclick={() => goto(pageHref('/settings/text-size'))}>
			{#snippet icon()}<Type size={16} />{/snippet}
			Open live preview
		</Button>

		{#if changedByDevice.length === 0}
			<p class="text-size-summary">Every part reads at 100%</p>
		{:else}
			<ul class="text-size-summary" aria-label="Sizes other than 100%">
				{#each changedByDevice as group (group.layout.id)}
					<li>
						<span class="summary-device">{group.layout.label}</span>
						{#each group.sizes as size, index (`${size.section.id}-${size.length}`)}
							{#if index > 0}<span aria-hidden="true"> · </span>{/if}
							<span>{size.section.label} <span class="summary-figure">{percent(size)}</span>{#if size.length}{` (${size.length} takes)`}{/if}</span>
						{/each}
					</li>
				{/each}
			</ul>
		{/if}

		{#if changedHere || changedElsewhere}
			<div class="reset-row">
				{#if changedHere}
					<Button variant="text" class="small-button" onclick={() => resetTextDevice(device)}>
						{#snippet icon()}<RotateCcw size={14} />{/snippet}
						Reset {deviceLabel.toLowerCase()} sizes
					</Button>
				{/if}
				{#if changedElsewhere}
					<Button variant="text" class="small-button" onclick={resetTextScales}>
						{#snippet icon()}<RotateCcw size={14} />{/snippet}
						Reset all sizes
					</Button>
				{/if}
			</div>
		{/if}
	</div>
</SettingsSection>

<style>
	.text-size {
		display: grid;
		justify-items: start;
		gap: 0.75rem;
		padding-block: 1rem;
	}
	.text-size-intro {
		color: var(--muted-foreground);
		font-size: 0.8125rem;
		line-height: 1.25rem;
	}
	.text-size-summary {
		display: grid;
		gap: 0.25rem;
		margin: 0;
		padding: 0;
		color: var(--muted-foreground);
		font-size: 0.8125rem;
		line-height: 1.25rem;
		list-style: none;
	}
	.summary-device {
		margin-right: 0.375rem;
		color: var(--foreground);
		font-weight: 500;
	}
	.summary-figure {
		color: var(--foreground);
		font-family: var(--font-mono);
		font-size: 0.75rem;
		font-variant-numeric: tabular-nums;
	}
	/*
	 * The resets sit together on the left, quiet: they undo, they are not the
	 * section's action. Pulled left by the text buttons' own padding, so their
	 * icons line up with the text above.
	 */
	.reset-row {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem;
		margin-left: -0.625rem;
	}
	.reset-row :global(.ui-button.small-button) {
		color: var(--muted-foreground);
	}
</style>
