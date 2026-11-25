<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * Settings → Learning → Practice reminders. Off by default: a nudge is a
	 * preference, not a default the app imposes. Frequency is about a day or a
	 * few days; the reminder itself is checked when the app opens, returns to
	 * view, or while it stays open (see `stores/reminders.ts`).
	 */
	import { appSettings, setSetting } from '#lib/stores/settings.js';
	import { refreshReminders } from '#lib/stores/reminders.js';
	import {
		notificationsSupported,
		requestNotificationPermission
	} from '#lib/platform/notifications.js';
	import SettingsSection from './SettingsSection.svelte';
	import SettingRow from './SettingRow.svelte';
	import SettingSelect from './SettingSelect.svelte';
	import Switch from '#lib/components/ui/Switch.svelte';

	const enabled = $derived($appSettings.practiceReminders);
	const hint = $derived(
		notificationsSupported()
			? 'A nudge after a while without practice, in onspot and as a notification'
			: 'A nudge in onspot after a while without practice'
	);

	async function toggleReminders(): Promise<void> {
		const next = !$appSettings.practiceReminders;
		// Ask inside this tap: browsers ignore permission requests without one.
		if (next) await requestNotificationPermission();
		setSetting('practiceReminders', next);
		await refreshReminders();
	}
</script>

<SettingsSection id="reminders" title="Practice reminders">
	<SettingRow label="Remind me to practise" hint={hint}>
		<Switch checked={enabled} label="Remind me to practise" ontoggle={() => void toggleReminders()} />
	</SettingRow>

	<SettingRow label="How often" for="reminderFrequency">
		<SettingSelect
			id="reminderFrequency"
			label="Reminder frequency"
			options={[
				{ value: 'frequent', label: 'About once a day' },
				{ value: 'infrequent', label: 'About every three days' }
			]}
			value={$appSettings.reminderFrequency}
			disabled={!enabled}
			onchange={(value) => {
				setSetting('reminderFrequency', value as 'frequent' | 'infrequent');
				void refreshReminders();
			}}
		/>
	</SettingRow>
</SettingsSection>
