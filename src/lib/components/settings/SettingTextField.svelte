<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * A text field in a settings row (a server URL, a model name, a voice id),
	 * at the shared control width. The row's
	 * `<label for>` names it through `id`. Settings save as the learner types.
	 */
	import TextField from '#lib/components/ui/TextField.svelte';
	import { CONTROL_WIDTH_CLASS } from './SettingRow.svelte';

	interface Props {
		id: string;
		value: string;
		placeholder?: string;
		/** Called with the field's text on every keystroke. */
		oninput: (text: string) => void;
	}

	let { id, value, placeholder, oninput }: Props = $props();
</script>

<div class={CONTROL_WIDTH_CLASS}>
	<TextField
		{id}
		{placeholder}
		{value}
		oninput={(event: Event) => oninput((event.target as HTMLInputElement).value)}
	/>
</div>
