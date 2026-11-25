<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * One group of settings: its name in sentence case above a sheet of card
	 * stock holding the rows. The name sits closer to its sheet than to the
	 * group above, so each group reads as one block.
	 */
	import type { Snippet } from 'svelte';

	interface Props {
		id: string;
		title: string;
		children: Snippet;
	}

	let { id, title, children }: Props = $props();
</script>

<section {id} class="settings-section scroll-mt-6" aria-labelledby={`${id}-title`}>
	<h2 id={`${id}-title`} class="section-label">{title}</h2>
	<div class="sheet py-1">
		<!-- The group is the container the rows' responsive layout queries. -->
		<div class="@container/field-group flex w-full flex-col px-4 sm:px-6">
			{@render children()}
		</div>
	</div>
</section>

<style>
	/* Groups are 32px apart; the label is 8px above its own sheet. */
	.settings-section {
		margin-bottom: 2rem;
	}

	/* neo's theme sizes bare headings outside any layer; the label keeps the shared size. */
	h2.section-label {
		margin-bottom: 0.5rem;
		font-size: 0.8125rem;
		line-height: 1.25rem;
		font-weight: 500;
	}
</style>
