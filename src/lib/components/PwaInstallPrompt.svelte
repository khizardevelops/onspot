<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * A dismissible first-visit card on an iPhone or iPad in a browser tab. The
	 * permanent version of the same steps lives in Settings → iPhone and iPad,
	 * so a dismissal never loses the instructions. It sits in the root layout's
	 * overlay dock.
	 */
	import { page } from '$app/state';
	import { pageHref } from '#lib/pages.js';
	import {
		dismissIosInstall,
		iosBrowserName,
		iosInstallDismissed,
		isIosBrowser
	} from '#lib/platform/pwa.js';
	import Button from '#lib/components/ui/Button.svelte';
	import { X } from '@lucide/svelte';

	const ios = isIosBrowser();
	const browser = iosBrowserName();
	let dismissed = $state(iosInstallDismissed());
	const showing = $derived(
		ios &&
			!dismissed &&
			!page.url.pathname.startsWith(pageHref('/welcome')) &&
			// Settings keeps the full instructions permanently, so the overlay would only cover them.
			!page.url.pathname.startsWith(pageHref('/settings'))
	);

	function putAway(): void {
		dismissIosInstall();
		dismissed = true;
	}
</script>

{#if showing}
	<div class="install-card" role="status" aria-labelledby="pwa-install-title">
		<div class="install-body">
			<p id="pwa-install-title" class="install-title">Install onspot on this iPhone or iPad</p>
			<ol class="install-steps">
				<li>Tap <strong>Share</strong> in {browser}</li>
				<li>Choose <strong>Add to Home Screen</strong></li>
				<li>Open onspot from the home screen</li>
			</ol>
			<p class="install-note">
				Installed, onspot opens full screen and keeps its storage. Safari can clear website
				data after about a week; install first, or export and restore.
			</p>
			<p class="install-note">
				Cloud speech is the lightest option on iPhone; on-device models stay available in
				Settings.
			</p>
		</div>
		<Button variant="text" class="install-close" aria-label="Dismiss install instructions" title="Not now" onclick={putAway}>
			{#snippet icon()}<X size={16} />{/snippet}
		</Button>
	</div>
{/if}

<style>
	.install-card {
		display: flex;
		align-items: flex-start;
		gap: 0.5rem;
		/* The dock stands above the phone's bar; the card scrolls inside rather than running off the top. */
		max-height: calc(var(--ui-vh) - 8rem);
		padding: 0.75rem 0.5rem 0.75rem 1rem;
		border-radius: var(--radius);
		background: var(--card);
		box-shadow: var(--sheet-highlight), var(--shadow-float);
	}
	.install-body {
		display: grid;
		flex: 1;
		min-width: 0;
		min-height: 0;
		gap: 0.25rem;
		overflow-y: auto;
	}
	.install-title {
		font-size: 0.875rem;
		font-weight: 500;
		line-height: 1.25rem;
	}
	.install-steps {
		display: grid;
		margin: 0;
		padding-left: 1.125rem;
		color: var(--muted-foreground);
		font-size: 0.75rem;
		line-height: 1.125rem;
	}
	.install-steps strong {
		color: var(--foreground);
		font-weight: 500;
	}
	.install-note {
		color: var(--muted-foreground);
		font-size: 0.75rem;
		line-height: 1.125rem;
	}
	.install-card :global(.ui-button.install-close) {
		flex: 0 0 auto;
	}
</style>
