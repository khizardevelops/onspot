<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * The bar across the top of every page: onspot's navigation on the left
	 * (new session, the five sections, light or dark), then the page's own title
	 * and controls. It replaced the vertical navigation rail, which took a strip
	 * off the side of every screen. On phones the navigation folds into one menu
	 * at the end of the bar.
	 *
	 * Each page renders its own bar, so Practice can keep it above the attempt
	 * stack only and leave the Feedback panel its full height. Practice also
	 * puts its prompt and recording controls in it: there is no bottom bar.
	 * Whenever the bar is narrow (phones, or a window shared with the Feedback
	 * panel), the navigation folds into one menu so the page keeps the room.
	 * On phones the bar sits at the bottom of the screen, under the thumb.
	 *
	 * Every page but Practice starts its heading with a Back button: the
	 * previous onspot page, or Practice when there is none (see
	 * `navigation/back.svelte.ts`; Android's Back does the same).
	 *
	 * A page can give the bar a second row (`below`; Practice on phones: the
	 * prompt above, every button below). The navigation menu then starts that
	 * row, so the first row is the heading alone.
	 */
	import type { Snippet } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { pageHref } from '#lib/pages.js';
	import { appBar } from '#lib/navigation/appBar.svelte.js';
	import { goBack, onPractice } from '#lib/navigation/back.svelte.js';
	import { newSession } from '#lib/stores/practice.js';
	import { theme, toggleTheme } from '#lib/stores/theme.svelte.js';
	import AppLogo from '#lib/components/AppLogo.svelte';
	import Menu, { type MenuItem } from '#lib/components/ui/Menu.svelte';
	import Tooltip from '#lib/components/ui/Tooltip.svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import type { Placement } from '@floating-ui/dom';
	import { ArrowLeft, BarChart3, History, Info, Menu as MenuIcon, Mic, Moon, Plus, Settings2, Sun } from '@lucide/svelte';

	interface Props {
		/** The page's name, shown as its heading. */
		title?: string;
		/** Richer heading content instead of `title` (Practice: the session's name, language and level). */
		heading?: Snippet;
		/** The page's own controls, at the end of the bar. */
		actions?: Snippet;
		/** A second row inside the same bar, full width, after the navigation menu (Practice on phones: its buttons). */
		below?: Snippet;
		/** The bar's element (Practice on phones pulls Feedback up from it). */
		element?: HTMLElement;
		/**
		 * The bar of Settings → Text size's live preview, a copy of Practice's:
		 * no Back key (Practice has none), and its navigation looks the same but
		 * is inert, so it cannot leave the preview (its own Done does).
		 */
		preview?: boolean;
	}

	let { title = '', heading, actions, below, element = $bindable(), preview = false }: Props = $props();

	const SECTIONS = [
		{ href: pageHref('/'), label: 'Practice', icon: Mic },
		{ href: pageHref('/history'), label: 'History', icon: History },
		{ href: pageHref('/insights'), label: 'Insights', icon: BarChart3 },
		{ href: pageHref('/settings'), label: 'Settings', icon: Settings2 },
		{ href: pageHref('/about'), label: 'About', icon: Info }
	];

	const themeLabel = $derived(theme.current === 'dark' ? 'Light appearance' : 'Dark appearance');

	/*
	 * The page's own bar tells the overlays how tall it stands (Text size's
	 * preview copy does not), and takes it back when the page goes, for a page
	 * without a bar (Welcome).
	 */
	let height = $state(0);
	$effect(() => {
		if (preview) return;
		appBar.height = height;
		return () => {
			if (appBar.height === height) appBar.height = 0;
		};
	});

	function startNewSession(): void {
		newSession();
		void goto(pageHref('/'));
	}

	const menuIcons: Record<string, typeof Mic> = {
		new: Plus,
		...Object.fromEntries(SECTIONS.map((section) => [section.href, section.icon]))
	};

	const menuItems = $derived<MenuItem[]>([
		{ value: 'new', label: 'New session', before: menuIcon, divider: { bottom: true } },
		...SECTIONS.map((section, index) => ({
			value: section.href,
			label: section.label,
			before: menuIcon,
			color: page.url.pathname === section.href ? ('primary' as const) : undefined,
			divider: index === SECTIONS.length - 1 ? { bottom: true } : undefined
		})),
		{ value: 'theme', label: themeLabel, before: menuIcon }
	]);

	function onMenuSelect(item: MenuItem): void {
		if (item.value === 'new') startNewSession();
		else if (item.value === 'theme') switchThemeAfterMenuCloses();
		else void goto(String(item.value));
	}

	/**
	 * The menu's closing fade reads the page's style as it starts. With the new
	 * theme already set, that read restyled the whole page inside the tap (on
	 * Practice with two long takes, the largest single cost of a switch). The
	 * menu starts closing in this frame; the colours change in the next one.
	 */
	function switchThemeAfterMenuCloses(): void {
		requestAnimationFrame(() => toggleTheme());
	}
</script>

{#snippet menuIcon({ item }: { item: { value: unknown } })}
	{@const Icon = item.value === 'theme' ? (theme.current === 'dark' ? Sun : Moon) : menuIcons[String(item.value)]}
	<Icon size={16} />
{/snippet}

<!-- A narrow bar: the navigation is one menu, so the bar keeps its room for the page. -->
{#snippet navigationMenu(placement: Placement)}
	<div class="app-menu bar-band" inert={preview}>
		<Menu items={menuItems} {placement} onSelect={onMenuSelect}>
			<!-- Raised like the section keys it folds away. -->
			{#snippet trigger(props)}<Button {...props} class="bar-key" aria-label="Open navigation menu">
				{#snippet icon()}<MenuIcon size={16} />{/snippet}
			</Button>{/snippet}
		</Menu>
	</div>
{/snippet}

<header class="app-header paper-surface relative z-20 border-b" bind:this={element} bind:offsetHeight={height}>
	<div class="app-header-row">
		<!--
			The five sections are the bar's only raised keys, so a raised key always
			means "go there"; New session and the theme are actions, drawn flat.
		-->
		<nav class="app-nav bar-band gap-1" aria-label="Primary navigation" inert={preview}>
			<AppLogo size={32} label="onspot" />
			<span class="nav-divider mx-2" aria-hidden="true"></span>

			<Tooltip label="New session" placement="bottom">
				{#snippet trigger(props)}<Button {...props} aria-label="New session" class="bar-key" variant="text" onclick={startNewSession}>
					{#snippet icon()}<Plus size={16} />{/snippet}
				</Button>{/snippet}
			</Tooltip>

			{#each SECTIONS as section (section.href)}
				{@const Icon = section.icon}
				{@const current = page.url.pathname === section.href}
				<Tooltip label={section.label} placement="bottom">
					<!-- The current section's key is latched down, its lamp lit. -->
					{#snippet trigger(props)}<Button
						{...props}
						href={section.href}
						aria-label={section.label}
						aria-current={current ? 'page' : undefined}
						class="bar-key {current ? 'current' : ''}"
						data-state={current ? 'on' : 'off'}
						lamp
					>
						{#snippet icon()}<Icon size={16} />{/snippet}
					</Button>{/snippet}
				</Tooltip>
			{/each}

			<Tooltip label={themeLabel} placement="bottom">
				{#snippet trigger(props)}<Button {...props} aria-label={`Switch to ${themeLabel.toLowerCase()}`} class="bar-key" variant="text" onclick={toggleTheme}>
					{#snippet icon()}
						<!--
							Both icons stay and the theme shows one, like the logo. A keyed swap
							with a fade read the computed style the moment the theme changed,
							restyling the whole page synchronously; the page's own view
							transition already crossfades the icon.
						-->
						<span class="grid place-items-center dark:hidden"><Moon size={16} /></span>
						<span class="hidden place-items-center dark:grid"><Sun size={16} /></span>
					{/snippet}
				</Button>{/snippet}
			</Tooltip>
		</nav>

		<span class="nav-divider" aria-hidden="true"></span>

		{#if !onPractice() && !preview}
			<div class="bar-band">
				<Tooltip label="Back" placement="bottom">
					{#snippet trigger(props)}<Button {...props} aria-label="Back" class="bar-key" variant="text" onclick={goBack}>
						{#snippet icon()}<ArrowLeft size={16} />{/snippet}
					</Button>{/snippet}
				</Tooltip>
			</div>
		{/if}

		<div class="app-heading">
			{#if heading}
				{@render heading()}
			{:else}
				<h1 class="truncate text-base font-medium">{title}</h1>
			{/if}
		</div>

		{#if actions}
			<div class="bar-band gap-2">{@render actions()}</div>
		{/if}

		{#if !below}{@render navigationMenu('bottom-end')}{/if}
	</div>

	{#if below}
		<div class="app-header-below">
			{@render navigationMenu('top-start')}
			{@render below()}
		</div>
	{/if}
</header>

<style>
	/*
	 * A strip cut from the desk's own paper, quiet next to the page's content:
	 * transparent, a hairline seam on its lower edge and a highlight under it.
	 */
	.app-header {
		/* The band every part of a row is centred in (see .bar-band). */
		--bar-band: 48px;
		--divider-height: 20px;
		container: app-header / inline-size;
		padding: 0.5rem var(--page-gutter);
		box-shadow: 0 1px 0 color-mix(in srgb, white 40%, transparent);
	}
	:global([data-theme='dark']) .app-header {
		box-shadow:
			0 1px 0 rgba(255, 245, 225, 0.07),
			inset 0 1px 0 rgba(255, 245, 225, 0.04);
	}

	/*
	 * Every part of the row is centred in the same band at the top of the row,
	 * so the navigation sits at the same height on every page, however tall a
	 * page's heading grows (Practice's prompt, enlarged in Settings → Text size).
	 */
	.app-header-row {
		display: flex;
		align-items: flex-start;
		gap: 0.75rem;
	}
	.bar-band {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		height: var(--bar-band);
	}
	.app-heading {
		display: flex;
		flex: 1;
		flex-direction: column;
		justify-content: center;
		min-width: 0;
		min-height: var(--bar-band);
	}
	.app-header-below {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		min-height: var(--bar-band);
		margin-top: 0.25rem;
	}

	.nav-divider {
		flex-shrink: 0;
		width: 1px;
		height: var(--divider-height);
		margin-block: calc((var(--bar-band) - var(--divider-height)) / 2);
		background: var(--border);
	}
	.app-nav .nav-divider {
		margin-block: 0;
	}

	/*
	 * Every key in the bar has the same footprint and neutral ink, so the
	 * accent marks only the current section. Relief and states come from neo.
	 */
	.app-header :global(.ui-button.bar-key) {
		width: 32px;
		height: 32px;
		padding: 0;
		color: var(--muted-foreground);
	}
	/* Pointers that hover only: a tapped key would keep the look until the next tap. */
	@media (hover: hover) {
		.app-header :global(.ui-button.bar-key:hover) {
			color: var(--foreground);
		}
	}
	/* A fingertip-sized key (the app's touch floor, see app.css). */
	@media (pointer: coarse) {
		.app-header :global(.ui-button.bar-key) {
			width: var(--touch-target);
			height: var(--touch-target);
		}
	}
	/* The current section: latched (Button draws it pressed in), accent ink and border, also under the pointer. */
	.app-nav :global(.ui-button.bar-key.current),
	.app-nav :global(.ui-button.bar-key.current [data-part='cap']) {
		color: var(--primary);
	}

	.app-menu {
		display: none;
	}

	/* A narrow bar: the page gets the room; the navigation is the menu at its end. */
	@container app-header (width < 900px) {
		.app-header-row {
			gap: 0.5rem;
		}
		.app-nav,
		.nav-divider {
			display: none;
		}
		.app-menu {
			display: flex;
		}
	}
	/*
	 * Phones: the bar is at the bottom, under the thumb (pages lay out as a
	 * flex column, so `order` moves it there), clear of the gesture area. Its
	 * seam is on top; paper on paper needs no shadow.
	 */
	@media (max-width: 640px) {
		.app-header {
			/* Practice's round main action (40px) sets the band. */
			--bar-band: 40px;
			order: 99;
			padding: 0.25rem var(--page-gutter) calc(0.25rem + env(safe-area-inset-bottom));
			border-top: 1px solid var(--border);
			border-bottom-width: 0;
			box-shadow: 0 -1px 0 color-mix(in srgb, white 40%, transparent);
		}
		:global([data-theme='dark']) .app-header {
			box-shadow: 0 -1px 0 rgba(255, 245, 225, 0.06);
		}
	}
</style>
