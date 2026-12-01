<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/** A settings row's dropdown: the app's select (`ui/Select.svelte`) at the settings field width. */
	import Select, { type SelectOption } from '#lib/components/ui/Select.svelte';
	import { CONTROL_WIDTH_CLASS } from './SettingRow.svelte';

	interface Props {
		id: string;
		/** Accessible name of the select. */
		label: string;
		options: SelectOption[];
		value: string;
		onchange: (value: string) => void;
		/** Width classes; by default the shared settings control width (`CONTROL_WIDTH_CLASS`). */
		class?: string;
		/** Greys the whole field out while what it tunes is switched off (reminder frequency with reminders off). */
		disabled?: boolean;
		/** A filter field above the options, for long lists (36 languages). */
		searchable?: boolean;
		/** Section headings, in display order, when options carry `group`. */
		groupOrder?: readonly string[];
	}

	let { class: className = CONTROL_WIDTH_CLASS, ...select }: Props = $props();
</script>

<Select class="setting-select w-full {className}" {...select} />
