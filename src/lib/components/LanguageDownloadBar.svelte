<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * A language's model files downloading: what, how far, and a way to stop.
	 * It sits in the root layout's overlay dock.
	 */
	import { fade, fly } from 'svelte/transition';
	import { cancelLanguageDownload, languageData } from '#lib/stores/languageData.js';
	import { getLanguage } from '#lib/languages/index.js';
	import Button from '#lib/components/ui/Button.svelte';
	import Progress from '#lib/components/ui/Progress.svelte';
	import { Loader2, X } from '@lucide/svelte';

	const language = $derived(getLanguage($languageData.languageId));
	const show = $derived($languageData.status === 'downloading');
</script>

{#if show}
	<!-- Opaque, not a frosted sheet: page content scrolling underneath must never show through. -->
	<div
		class="download-card"
		role="group"
		aria-label="Language data download"
		in:fly={{ y: 12, duration: 160 }}
		out:fade={{ duration: 100 }}
	>
		<div class="download-body">
			<div class="flex items-center gap-2">
				<Loader2 class="size-4 shrink-0 animate-spin text-muted-foreground" aria-hidden="true" />
				<span class="min-w-0 flex-1 truncate text-sm font-medium" role="status">
					Downloading {$languageData.downloading || `${language?.name ?? 'language'} data`}
				</span>
				<span class="meta shrink-0">{Math.round($languageData.progress)}%</span>
			</div>
			<Progress value={$languageData.progress} height="4px" aria-label="Language data download progress" />
			<p class="truncate text-xs text-muted-foreground">
				{$languageData.statusText || 'Fetching model files…'}
			</p>
		</div>
		<Button
			class="download-cancel"
			variant="text"
			aria-label="Cancel language data download"
			title="Cancel download"
			onclick={cancelLanguageDownload}
		>
			{#snippet icon()}<X size={16} />{/snippet}
		</Button>
	</div>
{/if}

<style>
	.download-card {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.75rem 0.5rem 0.75rem 1rem;
		border-radius: var(--radius);
		background-color: var(--card);
		box-shadow: var(--sheet-highlight), var(--shadow-float);
	}
	.download-body {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 0.5rem;
		min-width: 0;
	}
	.download-card :global(.ui-button.download-cancel) {
		width: 32px;
		height: 32px;
		padding: 0;
		color: var(--muted-foreground);
	}
	@media (hover: hover) {
		.download-card :global(.ui-button.download-cancel:hover) {
			color: var(--foreground);
		}
	}
	/* A fingertip-sized key (the app's touch floor, see app.css). */
	@media (pointer: coarse) {
		.download-card :global(.ui-button.download-cancel) {
			width: var(--touch-target);
			height: var(--touch-target);
		}
	}
</style>
