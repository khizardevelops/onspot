<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * A new production build is waiting in the service worker. It never takes
	 * over by itself: the learner decides when to reload, so an update cannot
	 * interrupt a take or a feedback request. It sits in the root layout's
	 * overlay dock.
	 */
	import { applyPwaUpdate, pwaUpdateReady } from '#lib/platform/pwa.js';
	import Button from '#lib/components/ui/Button.svelte';
</script>

{#if $pwaUpdateReady}
	<div class="pwa-update" role="status">
		<p class="min-w-0 flex-1 text-sm">A new version of onspot is ready</p>
		<div class="flex shrink-0 items-center gap-2">
			<Button variant="text" onclick={() => pwaUpdateReady.set(false)}>Later</Button>
			<Button variant="primary" onclick={() => void applyPwaUpdate()}>Reload</Button>
		</div>
	</div>
{/if}

<style>
	.pwa-update {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 0.5rem 0.5rem 0.5rem 1rem;
		border-radius: var(--radius);
		background: var(--card);
		box-shadow: var(--sheet-highlight), var(--shadow-float);
	}
</style>
