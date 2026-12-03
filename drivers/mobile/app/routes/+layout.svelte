<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	import '../app.css';
	import { onMount } from 'svelte';
	import { get } from 'svelte/store';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { pageHref } from '#lib/pages.js';
	import { initSettings, settingsReady } from '#lib/stores/settings.js';
	import { initPractice } from '#lib/stores/practice.js';
	import { llmConfigured } from '#lib/stores/llm.js';
	import { initReminders } from '#lib/stores/reminders.js';
	import { shouldOfferOnboarding } from '#lib/onboarding.js';
	import { registerPwa } from '#lib/platform/pwa.js';
	import { applyTheme, theme } from '#lib/stores/theme.svelte.js';
	// Applies the learner's text sizes (Settings → Text size) and the whole-app
	// interface scale before the first render.
	import '#lib/stores/textSize.svelte.js';
	import '#lib/stores/zoom.svelte.js';
	import { toast } from '#lib/stores/toast.js';
	import { getCoreClient } from '#lib/core-client/client.js';
	import Toasts from '#lib/components/Toasts.svelte';
	import PermissionsPrompt from '#lib/components/PermissionsPrompt.svelte';
	import LanguageDownloadBar from '#lib/components/LanguageDownloadBar.svelte';
	import PwaInstallPrompt from '#lib/components/PwaInstallPrompt.svelte';
	import PwaUpdate from '#lib/components/PwaUpdate.svelte';
	import PaperTexture from '#lib/components/PaperTexture.svelte';
	import WindowBar from '#lib/components/WindowBar.svelte';
	import TitleTooltips from '#lib/components/TitleTooltips.svelte';
	import { currentRuntime, isTauri } from '#lib/platform/runtime.js';
	import { appBar } from '#lib/navigation/appBar.svelte.js';
	import { trackPageHistory } from '#lib/navigation/back.svelte.js';
	import type { PaperTextureParams } from '@paper-design/shaders';
	import { setLucideProps } from '@lucide/svelte';

	let { children } = $props();

	/** Every icon's stroke: lucide's default 2px reads heavier than the 14px text beside it. */
	const ICON_STROKE_WIDTH = 1.75;
	setLucideProps({ strokeWidth: ICON_STROKE_WIDTH });

	/* The theme the page opened in; the store has already marked <html> with it. */
	const initialTheme = theme.current;
	/* The desktop app draws its own title bar; the browser and the phone apps have none. */
	const hasWindowBar = currentRuntime() === 'desktop';
	/* The Rune preview owns its own core on /rune/; do not boot the Svelte one beside it. */
	const runePreview = page.url.pathname.replace(/\/+$/, '').endsWith('/rune');
	/* Back (the header's and Android's) returns to the previous onspot page, or to Practice when there is none. */
	trackPageHistory();
	/* How tall the overlay dock's cards stand, so toasts can rise above them. */
	let dockHeight = $state(0);

	/*
	 * Paper Shaders' paper texture, tuned to gently crumpled paper: soft crumple
	 * and wrinkle facets, almost no grain or fibre, no speckles. Colours sit on
	 * the theme's --background; dark mode lightens the facets instead.
	 */
	const COVER: PaperTextureParams = { fit: 'cover', scale: 1 };
	const PAGE_PAPER: PaperTextureParams = {
		...COVER,
		roughness: 0.1,
		roughnessSize: 0.6,
		fiber: 0.1,
		fiberSize: 0.3,
		// No folds: straight creases would run across the whole window.
		folds: 0,
		wrinkles: 0.4,
		wrinkleSize: 0.6,
		crumples: 0.6,
		crumpleCount: 7,
		drops: 0,
		seed: 12
	};
	const PAGE: Record<'light' | 'dark', PaperTextureParams> = {
		light: { ...PAGE_PAPER, colorBack: '#efeae0', colorPaper: '#f2ede3', colorShadow: '#c2b7a2' },
		/*
		 * Dark paper stays genuinely dark. The old shadow colour (#3d3830)
		 * lifted the rendered page to about #2c2823, within a step of the cards;
		 * the paper now lands near #1b1815, so every surface above it has room
		 * to read as a separate plane.
		 */
		dark: { ...PAGE_PAPER, colorBack: '#12110f', colorPaper: '#141210', colorShadow: '#26231f' }
	};
	/*
	 * Card stock for neo components (--paper-key): fine fibre and tooth, no
	 * crumples, so keys and wells read as a different paper from the page.
	 * It is blended over the component colour (multiply in light, screen in
	 * dark), so light mode is near-white and dark mode near-black.
	 */
	const KEY_PAPER: PaperTextureParams = {
		...COVER,
		roughness: 0.22,
		roughnessSize: 0.35,
		fiber: 0.35,
		fiberSize: 0.22,
		folds: 0,
		wrinkles: 0.12,
		wrinkleSize: 0.3,
		crumples: 0,
		drops: 0,
		seed: 41
	};
	const KEY: Record<'light' | 'dark', PaperTextureParams> = {
		light: { ...KEY_PAPER, colorBack: '#ffffff', colorPaper: '#ffffff', colorShadow: '#e2d9c8' },
		dark: { ...KEY_PAPER, colorBack: '#000000', colorPaper: '#000000', colorShadow: '#211d18' }
	};
	const PAGE_PAPERS = [PAGE.light, PAGE.dark];

	/**
	 * First run: send a learner with no usable LLM to the setup guide. Skipping
	 * or finishing the guide stops this; Settings can always reopen it.
	 */
	async function offerOnboarding(): Promise<void> {
		if (page.url.pathname === pageHref('/welcome')) return;
		if (!(await shouldOfferOnboarding())) return;
		if (get(llmConfigured)) return;
		void goto(pageHref('/welcome'));
	}

	onMount(() => {
		applyTheme(initialTheme);
		// Production web builds only; the module skips dev and the Tauri apps. The
		// Rune preview registers it too, so a first visit there installs the app.
		void registerPwa();
		if (runePreview) return;
		// The Tauri shell always has its Rust core. Boot it at startup so the
		// driver host (sync, export, language downloads, OAuth) is answering
		// before the learner opens the screen that needs it. The browser build
		// still boots lazily, when a core feature first asks.
		if (isTauri()) {
			void getCoreClient().catch((error) => {
				console.error('[startup] the core bridge could not start', error);
			});
		}
		void initSettings()
			.then(() => {
				// Reminders follow the saved preference; start them before Practice so
				// its bar can show a due nudge as soon as the page appears.
				initReminders();
				// Practice needs the persisted language, so it waits for settings.
				// The language-data status re-checks itself in its store subscription.
				return initPractice();
			})
			.then(() => offerOnboarding())
			.catch((error) => {
				console.error('[startup] saved data could not be loaded', error);
				const message = error instanceof Error ? error.message : '';
				// A lock held by another tab is the learner's to fix, so say exactly that.
				toast(
					/another tab/.test(message)
						? message
						: 'Saved data could not be loaded. History has details and a retry action.',
					10000
				);
				// Practice keeps the reason on screen after the toast has gone.
				void initPractice().catch(() => undefined);
			});
	});
</script>

{#if runePreview}
	<!-- The Rune shell draws its own canvas and owns the page. -->
	{@render children()}
{:else}
<PaperTexture class="paper-page" params={PAGE[theme.current]} preloadParams={PAGE_PAPERS} publishAs="--paper-page" />
<PaperTexture class="paper-key" params={KEY[theme.current]} preloadParams={[KEY.light, KEY.dark]} publishAs="--paper-key" />

{#if hasWindowBar}
	<WindowBar />
{/if}
<!-- Navigation lives in each page's top bar (AppHeader); the page has the rest of the window. -->
<main
	class="app-page paper-surface relative z-[1] min-w-0 overflow-hidden text-foreground"
	class:under-window-bar={hasWindowBar}
>
	{#key page.url.pathname}
		<div class="page-enter h-full">
			{@render children()}
		</div>
	{/key}
</main>

<!--
	Cards that wait on the learner (a language download, a new version, the
	iPhone install steps) share one column above the phone's bar, so they
	stack instead of covering each other. Wider windows' toasts rise above
	the column; a phone's come down from the top.
-->
<div class="overlay-dock" style:--app-bar-height="{appBar.height}px" bind:offsetHeight={dockHeight}>
	<LanguageDownloadBar />
	<PwaUpdate />
	<PwaInstallPrompt />
</div>
<Toasts lift={dockHeight} />
<TitleTooltips />

{#if $settingsReady && page.url.pathname === '/'}
	<!-- Only where it is needed: Practice records. History, Insights and Settings never ask. -->
	<PermissionsPrompt />
{/if}
{/if}

<style>
	/* The page texture is a WebGL canvas; the plain colour shows until it renders. */
	:global(.paper-page) {
		position: fixed;
		inset: 0;
		z-index: 0;
		pointer-events: none;
	}
	/*
	 * `--ui-vh` is the viewport height in the root's pre-zoom pixels, so the
	 * zoomed page still fills the window instead of becoming taller than it.
	 * The window bar sits outside `main` and is zoomed too, so it is subtracted
	 * after the division.
	 */
	:global(main.app-page) {
		height: var(--ui-vh);
		padding-top: env(safe-area-inset-top);
	}
	main.under-window-bar {
		height: calc(var(--ui-vh) - var(--window-bar-height));
	}
	/*
	 * Each page fades in as it replaces the last. A CSS animation, not a Svelte
	 * transition: Svelte's fade reads the new page's computed opacity first,
	 * which forced a style pass over the whole page while it was being built.
	 */
	.page-enter {
		animation: page-enter 90ms linear;
	}
	@keyframes page-enter {
		from {
			opacity: 0;
		}
	}
	@media (prefers-reduced-motion: reduce) {
		.page-enter {
			animation: none;
		}
	}
	/*
	 * Phones: just above the bar at the bottom of the screen, however tall it
	 * stands (Practice has two rows; the measured height includes the safe
	 * area). Wider windows have their bar at the top: the column sits near the
	 * bottom edge.
	 */
	.overlay-dock {
		position: fixed;
		inset-inline: var(--page-gutter);
		bottom: calc(max(var(--app-bar-height, 0px), env(safe-area-inset-bottom)) + 0.5rem);
		z-index: 110;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.5rem;
		pointer-events: none;
	}
	.overlay-dock > :global(*) {
		width: min(36rem, 100%);
		pointer-events: auto;
	}
	@media (min-width: 641px) {
		.overlay-dock {
			bottom: 1rem;
		}
	}
	/* Only published as --paper-key; never painted itself. */
	:global(.paper-key) {
		position: fixed;
		inset: 0;
		z-index: -1;
		visibility: hidden;
		pointer-events: none;
	}
</style>
