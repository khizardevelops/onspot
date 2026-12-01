<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	import '#lib/components/settings/settings.css';
	import { onDestroy, onMount, tick } from 'svelte';
	import { LEVELS, appSettings, setSetting } from '#lib/stores/settings.js';
	import { setTargetLanguage, setInstructionLanguage } from '#lib/stores/practice.js';
	import { pageHref } from '#lib/pages.js';
	import {
		LANGUAGE_SUPPORT_GROUP_ORDER,
		OFFERED_LANGUAGES,
		instructionLanguagesFor,
		isCandidate,
		languageSupportGroup,
		requireLanguage
	} from '#lib/languages/index.js';
	import SettingsSection from '#lib/components/settings/SettingsSection.svelte';
	import SettingRow from '#lib/components/settings/SettingRow.svelte';
	import SettingSelect from '#lib/components/settings/SettingSelect.svelte';
	import Switch from '#lib/components/ui/Switch.svelte';
	import ProcessingSection from '#lib/components/settings/ProcessingSection.svelte';
	import SetupSection from '#lib/components/settings/SetupSection.svelte';
	import IosInstallSection from '#lib/components/settings/IosInstallSection.svelte';
	import ZoomSettings from '#lib/components/settings/ZoomSettings.svelte';
	import TextSizeSettings from '#lib/components/settings/TextSizeSettings.svelte';
	import ReminderSettings from '#lib/components/settings/ReminderSettings.svelte';

	import DataSettings from '#lib/components/settings/DataSettings.svelte';
	import UsageMonitor from '#lib/components/settings/UsageMonitor.svelte';
	import VoiceLibraryPanel from '#lib/components/settings/VoiceLibraryPanel.svelte';
	import LanguageSupportNotice from '#lib/components/settings/LanguageSupportNotice.svelte';
	import { closeVoiceLibrary, voiceLibrary, type VoiceRole } from '#lib/stores/voiceLibrary.js';
	import { Tabs as ArkTabs } from '@ark-ui/svelte/tabs';
	import Tabs, { type TabItem } from '#lib/components/ui/Tabs.svelte';
	import AppHeader from '#lib/components/AppHeader.svelte';
	import { SwipeBetweenTabs, type TabStep } from '#lib/gestures/swipeBetweenTabs.js';
	import type { ProcessingTarget } from '#lib/stores/processing.js';

	type TabId = 'learning' | 'usage' | 'data';

	const TAB_IDS: readonly TabId[] = ['learning', 'usage', 'data'];

	const TAB_LABELS: Record<TabId, string> = { learning: 'Learning', usage: 'Usage', data: 'Data' };

	const SETTINGS_TABS: readonly TabItem[] = TAB_IDS.map((id) => ({ value: id, label: TAB_LABELS[id] }));

	const targetLanguageOptions = OFFERED_LANGUAGES.map((entry) => ({
		value: entry.id,
		label: `${entry.name} (${entry.nativeName})${isCandidate(entry) ? ' · candidate, not yet approved' : ''}`,
		group: languageSupportGroup(entry)
	}));

	const HASH_TABS: Record<string, TabId> = {
		'#language': 'learning',
		'#processing': 'learning',
		'#speech-to-text': 'learning',
		'#llm': 'learning',
		'#text-to-speech': 'learning',
		'#ai-provider': 'learning',
		'#transcription': 'learning',
		'#voice': 'learning',
		'#interface-scale': 'learning',
		'#zoom': 'learning',
		'#text-size': 'learning',
		'#setup': 'learning',
		'#reminders': 'learning',
		'#about': 'learning',
		'#usage': 'usage',
		'#storage': 'data',
		'#cloud-sync': 'data'
	};

	/** Legacy anchors from earlier builds still focus the right row. */
	const HASH_FOCUS: Record<string, ProcessingTarget> = {
		'#speech-to-text': 'speech-to-text',
		'#transcription': 'speech-to-text',
		'#llm': 'llm',
		'#ai-provider': 'llm',
		'#text-to-speech': 'text-to-speech',
		'#voice': 'text-to-speech'
	};

	let tab = $state<TabId>('learning');
	let focusTarget = $state<ProcessingTarget | null>(null);
	let focusNonce = $state(0);

	function showHash(): void {
		const hash = location.hash;
		const next = HASH_TABS[hash];
		if (next) tab = next;

		const target = HASH_FOCUS[hash] ?? null;
		focusTarget = target;
		if (target) focusNonce++;

		if (!hash) return;
		const scrollTarget = target ? `#${target}` : hash;

		void tick().then(() => {
			document.querySelector(scrollTarget)?.scrollIntoView({ block: 'center', behavior: 'auto' });
		});
	}

	onMount(() => {
		showHash();
		addEventListener('hashchange', showHash);
		return () => removeEventListener('hashchange', showHash);
	});

	function selectTab(next: string): void {
		const nextTab = TAB_IDS.find((id) => id === next);
		if (!nextTab) return;
		tab = nextTab;
		focusTarget = null;
	}

	/*
	 * Touch screens: a swipe sideways across the page shows the next or previous
	 * tab. When the tabs have scrolled out of sight, the page returns to them, so
	 * it is clear which tab is showing.
	 */
	let scroller = $state<HTMLElement>();
	let tabsRow = $state<HTMLElement>();

	$effect(() => {
		if (!scroller) return;
		const tabSwipe = new SwipeBetweenTabs(stepTab);
		return tabSwipe.listen(scroller);
	});

	/*
	 * The on-device voice library opens beside the settings when the page has
	 * room for both, and the settings column moves left; otherwise it opens
	 * over them as a sheet. The width is the page's own (after the interface
	 * scale), so a zoomed-in window gets the sheet sooner.
	 */
	const LIBRARY_BESIDE_MIN_PAGE_WIDTH = 1100;

	/** The trigger that opens each role's library, to give focus back when it closes. */
	const LIBRARY_TRIGGER_IDS: Record<VoiceRole, string> = { target: 'ttsVoice', explanation: 'explanationVoice' };

	let pageWidth = $state(0);
	const libraryRole = $derived($voiceLibrary.open);
	const libraryBeside = $derived(libraryRole !== null && pageWidth >= LIBRARY_BESIDE_MIN_PAGE_WIDTH);
	const libraryOver = $derived(libraryRole !== null && !libraryBeside);

	// The library belongs to the on-device voices on the Learning tab.
	$effect(() => {
		if (tab !== 'learning' || $appSettings.ttsMode !== 'local') closeVoiceLibrary();
	});

	onDestroy(closeVoiceLibrary);

	function closeLibrary(): void {
		const role = libraryRole;
		closeVoiceLibrary();
		if (role) void tick().then(() => document.getElementById(LIBRARY_TRIGGER_IDS[role])?.focus({ preventScroll: true }));
	}

	function stepTab(step: TabStep): void {
		const next = TAB_IDS[TAB_IDS.indexOf(tab) + step];
		if (!next) return;
		selectTab(next);
		if (scroller && tabsRow && tabsRow.getBoundingClientRect().top < scroller.getBoundingClientRect().top) {
			scroller.scrollTo({ top: 0 });
		}
	}
</script>

<svelte:head><title>Settings · onspot</title></svelte:head>

<div class="flex h-full flex-col" bind:clientWidth={pageWidth} inert={libraryOver}>
	<AppHeader title="Settings" />
	<div class="settings-body min-h-0 flex-1" class:library-beside={libraryBeside}>
		<div class="h-full min-h-0 overflow-y-auto" bind:this={scroller}>
			<div class="mx-auto max-w-[760px] px-4 pt-6 pb-16 sm:px-8 sm:pt-8">
				<div class="settings-tabs" bind:this={tabsRow}>
					<Tabs aria-label="Settings sections" variant="line" tabs={SETTINGS_TABS} value={tab} onValueChange={selectTab}>
						<ArkTabs.Content value="learning">
							<SetupSection />

							<IosInstallSection />

							<SettingsSection id="language" title="Language">
								<SettingRow label="Studying" for="targetLanguage">
									<SettingSelect
										id="targetLanguage"
										searchable
										label="Language you are studying"
										options={targetLanguageOptions}
										groupOrder={LANGUAGE_SUPPORT_GROUP_ORDER}
										value={$appSettings.targetLanguage}
										onchange={(value) => void setTargetLanguage(value)}
									/>
								</SettingRow>
								<SettingRow
									label="Explanations in"
									for="instructionLanguage"
									hint="Also translations and word meanings"
								>
									<SettingSelect
										id="instructionLanguage"
										searchable
										label="Language of instruction"
										options={instructionLanguagesFor(requireLanguage($appSettings.targetLanguage)).map((entry) => ({
											value: entry.id,
											label: entry.nativeName === entry.name ? entry.name : `${entry.name} (${entry.nativeName})`
										}))}
										value={$appSettings.instructionLanguage}
										onchange={(value) => setInstructionLanguage(value)}
									/>
									{#snippet below()}<LanguageSupportNotice />{/snippet}
								</SettingRow>
								<SettingRow label="Level" for="level">
									<SettingSelect
										id="level"
										label="Your level"
										options={LEVELS.map((level) => ({ value: level, label: level }))}
										value={$appSettings.level}
										onchange={(value) => setSetting('level', value)}
									/>
								</SettingRow>
								<SettingRow label="Default mode" for="defaultMode">
									<SettingSelect
										id="defaultMode"
										label="Default mode"
										options={[
											{ value: 'exam', label: 'Exam', description: 'Formal, correct speech, as an exam expects' },
											{ value: 'casual', label: 'Casual', description: 'Everyday speech; formality noted, not insisted on' },
											{ value: 'freeflow', label: 'Free Flow', description: 'Talk about anything, with no set prompt' }
										]}
										value={$appSettings.mode}
										onchange={(value) => setSetting('mode', value as 'exam' | 'casual' | 'freeflow')}
									/>
								</SettingRow>
								<SettingRow label="Show part of speech" for="showWordPos" hint="Noun, verb, adjective… beside a word's meaning">
									<Switch
										id="showWordPos"
										checked={$appSettings.showWordPos}
										label="Show part of speech in word meanings"
										ontoggle={() => setSetting('showWordPos', !$appSettings.showWordPos)}
									/>
								</SettingRow>
							</SettingsSection>

							<ProcessingSection focus={focusTarget} {focusNonce} />

							<ZoomSettings />

							<TextSizeSettings />

							<ReminderSettings />

							<p id="about" class="about-link">
								<a href={pageHref('/about')} class="ink-link settings-link">About onspot: aims, limits and source code</a>
							</p>
						</ArkTabs.Content>

						<ArkTabs.Content value="usage">
							<UsageMonitor visible={tab === 'usage'} />
						</ArkTabs.Content>

						<ArkTabs.Content value="data">
							<DataSettings />
						</ArkTabs.Content>
					</Tabs>
				</div>
			</div>
		</div>
		{#if libraryBeside && libraryRole}
			<div class="library-column">
				<VoiceLibraryPanel role={libraryRole} layout="beside" onclose={closeLibrary} />
			</div>
		{/if}
	</div>
</div>

{#if libraryOver && libraryRole}
	<VoiceLibraryPanel role={libraryRole} layout="over" onclose={closeLibrary} />
{/if}

<style>
	/* With the voice library open beside them, the settings take the space left of it. */
	.settings-body.library-beside {
		display: grid;
		grid-template-columns: minmax(0, 1fr) clamp(24rem, 36%, 30rem);
	}
	.library-column {
		min-height: 0;
		padding: 1.25rem 1.25rem 1.25rem 0;
	}

	/* The section tabs head the page, apart from the first section under them. */
	.settings-tabs :global(.ui-tabs-list) {
		margin-bottom: 2rem;
	}

	.about-link {
		margin-top: -0.5rem;
		font-size: 0.875rem;
	}

</style>
