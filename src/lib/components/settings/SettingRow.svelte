<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts" module>
	/**
	 * The width of a row's control: the whole row while the row is stacked (a
	 * narrow sheet), and one 18rem column once label and control sit side by
	 * side, so every select, field and voice trigger lines up on both edges.
	 * SettingSelect, SettingTextField, SecretInput and VoiceTrigger carry it;
	 * any other control in a row takes it too.
	 */
	export const CONTROL_WIDTH_CLASS = 'w-full @md/field-group:w-72';
</script>

<script lang="ts">
	import type { Snippet } from 'svelte';

	interface Props {
		label: string;
		/** Id of the control the label names. */
		for?: string;
		/** Secondary line under the label. */
		hint?: string;
		children: Snippet;
		/** Extra content under the whole row, e.g. a helper message for the control. */
		below?: Snippet;
	}

	let { label, for: htmlFor, hint, children, below }: Props = $props();
</script>

<!-- Responsive row: stacked on narrow cards, label left / control right otherwise. -->
<div class="setting-row border-b py-3 last:border-b-0">
	<div class="setting-layout flex flex-col gap-2 @md/field-group:flex-row @md/field-group:items-center @md/field-group:gap-6">
		<div class="flex min-w-0 flex-1 flex-col gap-0.5">
			{#if htmlFor}
				<label for={htmlFor} class="text-sm leading-5 font-medium">{label}</label>
			{:else}
				<p class="text-sm leading-5 font-medium">{label}</p>
			{/if}
			{#if hint}<p class="max-w-sm text-xs leading-4 text-muted-foreground">{hint}</p>{/if}
		</div>
		<div class="setting-control flex shrink-0 items-center gap-2 @md/field-group:justify-end">
			{@render children()}
		</div>
	</div>
	{#if below}{@render below()}{/if}
</div>

<style>
	.setting-row {
		border-color: var(--border);
	}

	/* A switch is small enough to stay beside its label on a narrow sheet, as a phone's own settings show it. */
	.setting-row:has(:global([data-scope='switch'])) > .setting-layout {
		flex-direction: row;
		align-items: center;
		gap: 1rem;
	}
</style>
