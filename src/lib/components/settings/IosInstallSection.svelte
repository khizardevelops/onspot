<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * The permanent copy of the iPhone/iPad install steps. The first-visit card
	 * can be dismissed; this section cannot, so the instructions are always
	 * reopenable from Settings.
	 */
	import {
		iosBrowserName,
		isAppleTouchDevice,
		isStandalone
	} from '#lib/platform/pwa.js';
	import SettingsSection from './SettingsSection.svelte';

	const apple = isAppleTouchDevice();
	const installed = isStandalone();
	const browser = iosBrowserName();
</script>

{#if apple}
	<SettingsSection id="ios-install" title="iPhone and iPad">
		<div class="ios-install">
			{#if installed}
				<p class="ios-title">onspot is installed on this device</p>
			{:else}
				<div>
					<p class="ios-title">Install onspot from {browser}</p>
					<p class="ios-note">It opens full screen and keeps its own storage.</p>
				</div>
				<ol class="ios-steps">
					<li>Tap <strong>Share</strong> in {browser}.</li>
					<li>Choose <strong>Add to Home Screen</strong>.</li>
					<li>Open onspot from the home screen.</li>
				</ol>
			{/if}

			<p class="ios-note">
				Safari can clear a website's storage after about a week without use; the installed app keeps
				it. What you do in Safari does not carry into the installed app, so install first, or export
				and restore.
			</p>
			<p class="ios-note">
				Cloud speech is the lightest choice on an iPhone. On-device Whisper needs about 2 GB of memory,
				and iOS may close the app; the on-device voice is much smaller and downloads on its own.
			</p>
		</div>
	</SettingsSection>
{/if}

<style>
	.ios-install {
		display: grid;
		gap: 0.75rem;
		padding-block: 1rem;
	}
	.ios-title {
		font-size: 0.875rem;
		line-height: 1.25rem;
		font-weight: 600;
	}
	/* Numbered steps, the numbers set as figures: Tailwind's reset removes list markers, so they are put back here. */
	.ios-steps {
		display: grid;
		gap: 0.25rem;
		margin: 0;
		padding-left: 1.5rem;
		font-size: 0.875rem;
		line-height: 1.25rem;
		list-style: decimal;
	}
	.ios-steps li::marker {
		color: var(--muted-foreground);
		font-family: var(--font-mono);
		font-size: 0.8125rem;
	}
	.ios-steps strong {
		font-weight: 500;
	}
	.ios-note {
		color: var(--muted-foreground);
		font-size: 0.8125rem;
		line-height: 1.25rem;
	}
</style>
