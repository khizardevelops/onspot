<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	import type { Component } from 'svelte';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import AppHeader from '#lib/components/AppHeader.svelte';
	import FlatDraft from './designs/FlatDraft.svelte';
	import BakeliteNickel from './designs/BakeliteNickel.svelte';
	import AmpFaceplate from './designs/AmpFaceplate.svelte';
	import LetterpressBrass from './designs/LetterpressBrass.svelte';

	/*
	 * Development tool: specimen sheets of the controls drawn as hardware on
	 * paper (neumorphic depth, skeuomorphic parts, like a guitar amp's panel),
	 * one design per sheet, to agree the look before it goes into
	 * `src/lib/components/ui/`. The maintainer flips between designs here
	 * (`?design=`) until one is chosen. Nothing in the product imports this.
	 */
	interface Design {
		id: string;
		name: string;
		/** What the design is trying, in a sentence. */
		idea: string;
		view: Component;
	}

	const DESIGNS: Design[] = [
		{
			id: 'a',
			name: 'A · First draft',
			idea: 'Flat gradient caps with soft dual shadows. Kept to compare against ("looks like adobe flash player").',
			view: FlatDraft
		},
		{
			id: 'b',
			name: 'B · Bakelite & nickel',
			idea: 'Keys built like real ones: a cap with side walls sinking into a housing. Mottled ivory bakelite, brushed and spun nickel, faceted jewel lamps, an illuminated rocker, knurled knobs over a printed scale, LEDs behind smoked glass.',
			view: BakeliteNickel
		},
		{
			id: 'c',
			name: 'C · Amp faceplate',
			idea: 'Controls mounted on brushed aluminium plates (black anodised at night) screwed to the paper, legends printed on the plate: chicken-head knobs, chrome bat toggles, a rotary channel selector, black keys in chrome bezels, dark glass display windows and an analogue VU meter.',
			view: AmpFaceplate
		},
		{
			id: 'd',
			name: 'D · Letterpress & brass',
			idea: 'Neumorphism as paper does it: keys blind-embossed up out of thick cotton stock and printed by letterpress, debossed when pressed or chosen. Study-desk hardware: brass eyelets for lamps (lit, light shows through), volvelles for knobs (a paper wheel on a brass split pin), pop-up-book pull tabs for switches, punched holes for meters, index cards and a manila tag.',
			view: LetterpressBrass
		}
	];

	const chosen = $derived(DESIGNS.find((design) => design.id === page.url.searchParams.get('design')) ?? DESIGNS.at(-1)!);

	/*
	 * A design's link spells out the whole path: app.html sets <base href> to the
	 * app's root (for the static build's assets), so a bare `?design=b` led to
	 * the root's Practice page instead of this one.
	 */
	const SPECIMEN_PATH = `${resolve('/dev/hardware')}/`;
	const designHref = (id: string) => `${SPECIMEN_PATH}?design=${id}`;
</script>

<div class="flex h-full flex-col">
	<AppHeader title="Hardware specimen" />
	<div class="specimen-page min-h-0 flex-1 overflow-y-auto">
		{#if !import.meta.env.DEV}
			<p class="p-6 text-sm text-muted-foreground">This page is for development builds only.</p>
		{:else}
			<nav class="design-picker" aria-label="Designs">
				{#each DESIGNS as design (design.id)}
					<a href={designHref(design.id)} aria-current={design === chosen ? 'page' : undefined} data-sveltekit-replacestate data-sveltekit-noscroll>
						{design.name}
					</a>
				{/each}
			</nav>
			<p class="design-idea">{chosen.idea}</p>
			{#key chosen.id}
				<chosen.view />
			{/key}
		{/if}
	</div>
</div>

<style>
	.specimen-page {
		padding: 1.25rem var(--page-gutter) 4rem;
	}
	.design-picker {
		display: flex;
		flex-wrap: wrap;
		gap: 0.4rem 1.2rem;
		max-width: 62rem;
		margin: 0 auto 0.5rem;
		font-size: 0.875rem;
	}
	.design-picker a {
		color: var(--muted-foreground);
		text-decoration: none;
	}
	.design-picker a[aria-current='page'] {
		color: var(--foreground);
		font-weight: 600;
		text-decoration: underline;
		text-underline-offset: 5px;
		text-decoration-color: var(--primary);
	}
	.design-idea {
		max-width: 62rem;
		margin: 0 auto 1.5rem;
		color: var(--muted-foreground);
		font-size: 0.8125rem;
	}
</style>
