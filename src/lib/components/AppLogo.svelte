<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * onspot's mark: the v2 circle icon (`brand-assets/v2/`), drawn in one ink
	 * as the brand asks ("no tile and no colour"). The light and dark files
	 * differ in the beam's strength, so each theme masks its own.
	 */
	import { asset } from '$app/paths';

	interface Props {
		/** Width and height in px. */
		size?: number;
		/** Names the mark for screen readers; leave empty where text beside it already says "onspot". */
		label?: string;
	}

	let { size = 32, label = '' }: Props = $props();

	const LIGHT_ICON = asset('app-icon-circle-light-tile.svg');
	const DARK_ICON = asset('app-icon-circle-dark-tile.svg');
</script>

<span
	class="app-logo"
	style:width="{size}px"
	style:height="{size}px"
	role={label ? 'img' : undefined}
	aria-label={label || undefined}
	aria-hidden={label ? undefined : 'true'}
>
	<span class="logo-ink block dark:hidden" style:mask-image="url({LIGHT_ICON})" style:-webkit-mask-image="url({LIGHT_ICON})"></span>
	<span class="logo-ink hidden dark:block" style:mask-image="url({DARK_ICON})" style:-webkit-mask-image="url({DARK_ICON})"></span>
</span>

<style>
	.app-logo {
		display: inline-block;
		flex-shrink: 0;
	}

	/* The icon file masks the ink, so its fades stay and it takes the page's text colour. */
	.logo-ink {
		width: 100%;
		height: 100%;
		background-color: var(--foreground);
		-webkit-mask-position: center;
		mask-position: center;
		-webkit-mask-size: contain;
		mask-size: contain;
		-webkit-mask-repeat: no-repeat;
		mask-repeat: no-repeat;
	}
</style>
