<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * The way back into the first-run guide. The guide is also opened
	 * automatically on a device with no usable LLM, but a learner who skipped it
	 * needs a deliberate way back without hunting through the key fields.
	 */
	import { pageHref } from '#lib/pages.js';
	import SettingsSection from './SettingsSection.svelte';
	import SettingRow from './SettingRow.svelte';
	import Button from '#lib/components/ui/Button.svelte';
</script>

<SettingsSection id="setup" title="Getting started">
	<SettingRow label="Setup guide" hint="Your key and voice again, with a link to get each key">
		<Button href={pageHref('/welcome')}>Open setup guide</Button>
	</SettingRow>
</SettingsSection>
