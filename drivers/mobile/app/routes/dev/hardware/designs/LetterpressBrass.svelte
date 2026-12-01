<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	import { ChevronDown, Eye } from '@lucide/svelte';
	import {
		CHANNELS,
		DOWNLOAD_PERCENT,
		EQ_BANDS,
		KNOB_NUMBERS,
		NAV_KEYS,
		USAGE_PERCENT,
		dragKnob,
		knobAngle,
		scalePosition,
		stepKnob,
		type EqBand
	} from '../specimen.js';

	/*
	 * Design D, letterpress and brass. Neumorphism as paper does it: keys are
	 * blind-embossed up out of thick cotton stock and printed by letterpress;
	 * pressed or chosen, a key is debossed into the sheet. The hardware is
	 * what a study desk has: brass eyelets for lamps (lit, light shows through
	 * the hole), volvelles for knobs (a printed paper wheel turning on a brass
	 * split pin, as in old almanacs and study wheels), pop-up-book pull tabs
	 * for switches, and a strip of punched holes for meters.
	 */
	let currentPage = $state('settings');
	let channel = $state('learning');
	let source = $state('cloud');
	let switches = $state({ reminders: true, partOfSpeech: false });
	let wheels = $state<Record<EqBand, number>>({ bass: 35, mid: 60, treble: 75 });

	const SWITCH_ROWS = [
		{ key: 'reminders', label: 'Daily reminder' },
		{ key: 'partOfSpeech', label: 'Show part of speech' }
	] as const;
	/** Punched holes along a meter strip. */
	const HOLES = 24;
	const holeLit = (index: number, percent: number) => (index + 0.5) / HOLES <= percent / 100;
</script>

<div class="specimen">
	<div class="sheet-stock">
		<section>
			<h2 class="legend">Navigation</h2>
			<div class="row custom-selection">
				{#each NAV_KEYS as key (key.id)}
					<button class="emboss emboss--round" aria-label={key.label} data-state={currentPage === key.id ? 'on' : 'off'} onclick={() => (currentPage = key.id)}>
						<span class="eyelet" aria-hidden="true"></span>
						<span class="face"><key.icon size={16} strokeWidth={2} /></span>
					</button>
				{/each}
			</div>
		</section>

		<section>
			<h2 class="legend">Keys</h2>
			<div class="row">
				<button class="emboss"><span class="face">Test connection</span></button>
				<button class="emboss" data-variant="primary"><span class="face">Save changes</span></button>
				<button class="emboss" data-variant="destructive"><span class="face">Delete session</span></button>
				<button class="emboss" disabled><span class="face">Download</span></button>
				<button class="pencil">Hide changes</button>
				<button class="pencil">Whole text</button>
			</div>
		</section>

		<section>
			<h2 class="legend">Channel selector</h2>
			<div class="row">
				<div class="key-run custom-selection" role="tablist" aria-label="Settings">
					{#each CHANNELS as item (item.id)}
						<button class="emboss" role="tab" aria-selected={channel === item.id} data-state={channel === item.id ? 'on' : 'off'} onclick={() => (channel = item.id)}>
							<span class="face"><span class="eyelet" aria-hidden="true"></span>{item.label}</span>
						</button>
					{/each}
				</div>
				<div class="key-run custom-selection" role="radiogroup" aria-label="Speech-to-text">
					{#each ['local', 'cloud'] as option (option)}
						<button class="emboss" role="radio" aria-checked={source === option} data-state={source === option ? 'on' : 'off'} onclick={() => (source = option)}>
							<span class="face"><span class="eyelet" aria-hidden="true"></span>{option === 'local' ? 'Local' : 'Cloud'}</span>
						</button>
					{/each}
				</div>
			</div>
		</section>

		<section>
			<h2 class="legend">Fields</h2>
			<div class="fields">
				<label class="field-row">
					<span class="field-label">Session name</span>
					<input class="deboss" placeholder="Job interview practice" />
				</label>
				<div class="field-row">
					<span class="field-label">Studying</span>
					<button class="deboss deboss--select">
						<span>French (Français)</span>
						<ChevronDown size={15} />
					</button>
				</div>
				<label class="field-row">
					<span class="field-label">Groq key</span>
					<span class="deboss deboss--affix">
						<input type="password" value="gsk_example_key" aria-label="Groq key" />
						<button class="emboss emboss--mini" aria-label="Show the key"><span class="face"><Eye size={14} /></span></button>
					</span>
				</label>
			</div>
		</section>

		<section>
			<h2 class="legend">Switches</h2>
			<div class="switches">
				{#each SWITCH_ROWS as item (item.key)}
					{@const on = switches[item.key]}
					<div class="switch-row">
						<span class="field-label">{item.label}</span>
						<button class="pull-tab" role="switch" aria-checked={on} aria-label={item.label} data-state={on ? 'on' : 'off'} onclick={() => (switches[item.key] = !on)}>
							<span class="pull-tab-slot" aria-hidden="true">
								<span class="pull-tab-word pull-tab-word--off">off</span>
								<span class="pull-tab-word pull-tab-word--on">on</span>
							</span>
							<span class="pull-tab-card" aria-hidden="true"><span class="eyelet"></span></span>
						</button>
					</div>
				{/each}
			</div>
		</section>

		<section>
			<h2 class="legend">Volvelles</h2>
			<div class="wheels">
				{#each EQ_BANDS as band (band)}
					<div class="wheel-block">
						<div
							class="wheel"
							role="slider"
							tabindex="0"
							aria-label={band}
							aria-valuemin={0}
							aria-valuemax={100}
							aria-valuenow={wheels[band]}
							onpointerdown={(event) => dragKnob(event, () => wheels[band], (value) => (wheels[band] = value))}
							onkeydown={(event) => stepKnob(event, () => wheels[band], (value) => (wheels[band] = value))}
						>
							<span class="wheel-ticks" aria-hidden="true"></span>
							{#each KNOB_NUMBERS as number (number)}
								{@const position = scalePosition(number, 46)}
								<span class="wheel-number" style:left={position.left} style:top={position.top} aria-hidden="true">{number}</span>
							{/each}
							<span class="wheel-disc" style:--angle="{knobAngle(wheels[band])}deg" aria-hidden="true">
								<span class="wheel-window"></span>
								<span class="wheel-pointer"></span>
							</span>
							<span class="split-pin" aria-hidden="true"></span>
						</div>
						<span class="field-label">{band}</span>
					</div>
				{/each}
			</div>
		</section>

		<section>
			<h2 class="legend">Meters</h2>
			<div class="meters">
				{#each [{ label: 'Downloading Whisper small', value: DOWNLOAD_PERCENT, role: 'progressbar' }, { label: 'Groq speech this hour', value: USAGE_PERCENT, role: 'meter' }] as meter (meter.label)}
					<div class="meter-row">
						<span class="field-label">{meter.label}</span>
						<div class="punch-strip" role={meter.role} aria-label={meter.label} aria-valuenow={meter.value} aria-valuemin={0} aria-valuemax={100}>
							{#each Array.from({ length: HOLES }, (_, i) => i) as hole (hole)}
								<span class="punch" data-lit={holeLit(hole, meter.value)} data-warm={meter.role === 'meter' && hole >= HOLES - 5}></span>
							{/each}
						</div>
					</div>
				{/each}
			</div>
		</section>

		<section>
			<h2 class="legend">Lifted surfaces</h2>
			<div class="row row--surfaces">
				<div class="menu-card" role="menu" aria-label="Session actions">
					<div class="menu-row" role="menuitem">Rename session</div>
					<div class="menu-row" role="menuitemradio" aria-checked="true"><span class="eyelet eyelet--inline" aria-hidden="true"></span>Exam</div>
					<div class="menu-row" role="menuitemradio" aria-checked="false"><span class="eyelet eyelet--inline" aria-hidden="true"></span>Casual</div>
					<hr class="menu-rule" />
					<div class="menu-row menu-row--danger" role="menuitem">Delete session</div>
				</div>
				<div class="dialog-card" role="dialog" aria-label="Delete this session?">
					<span class="corner corner--tl" aria-hidden="true"></span>
					<span class="corner corner--tr" aria-hidden="true"></span>
					<span class="corner corner--bl" aria-hidden="true"></span>
					<span class="corner corner--br" aria-hidden="true"></span>
					<h3 class="dialog-title">Delete this session?</h3>
					<p class="dialog-text">Its takes, recordings and feedback go. This cannot be undone.</p>
					<div class="row row--end">
						<button class="emboss"><span class="face">Keep session</span></button>
						<button class="emboss" data-variant="destructive"><span class="face">Delete</span></button>
					</div>
				</div>
				<span class="tag" role="tooltip">
					<span class="tag-hole" aria-hidden="true"></span>
					More attempt actions
				</span>
			</div>
		</section>
	</div>
</div>

<style>
	/*
	 * ── Stock, ink and brass ─────────────────────────────────────────────
	 * A heavy cotton sheet (the app's own key paper), lit from the top left:
	 * an embossed shape catches light on its upper-left slope and throws a
	 * soft shadow below-right; a debossed one the reverse. Letterpress ink
	 * sits slightly into the paper. Brass is warm and a little worn.
	 */
	.specimen {
		--stock: #f6f1e6;
		--stock-shade: rgb(120 98 62 / 0.32);
		--stock-shade-soft: rgb(120 98 62 / 0.16);
		--stock-light: rgb(255 255 255 / 0.95);
		--ink: #2a2520;
		--ink-bite: rgb(255 255 255 / 0.6);
		--brass-hi: #fff1c4;
		--brass: #c9a45a;
		--brass-lo: #7a5a22;
		--hole: #3a3127;
		--lamp: var(--primary);

		--brass-face:
			var(--tex-brushed) 0 0 / 120px 15px,
			radial-gradient(circle at 35% 30%, var(--brass-hi), var(--brass) 45%, var(--brass-lo));
		--brass-blend: overlay, normal;
	}
	:global([data-theme='dark']) .specimen {
		--stock: #2b2722;
		--stock-shade: rgb(0 0 0 / 0.6);
		--stock-shade-soft: rgb(0 0 0 / 0.35);
		--stock-light: rgb(255 238 210 / 0.09);
		--ink: #ede5d6;
		--ink-bite: rgb(0 0 0 / 0.55);
		--brass-hi: #e8cf8a;
		--brass: #9c7c3c;
		--brass-lo: #4e3a14;
		--hole: #0d0b09;
	}

	/* ── The sheet of stock ─────────────────────────────────────────────── */
	.sheet-stock {
		position: relative;
		display: grid;
		gap: 2.4rem;
		max-width: 62rem;
		margin-inline: auto;
		padding: 2.75rem clamp(1.25rem, 4vw, 3rem);
		border-radius: 4px;
		background-color: var(--stock);
		background-image: var(--paper-key, none), var(--tex-grain);
		background-size: var(--paper-key-size, cover), 96px;
		background-blend-mode: var(--key-blend), soft-light;
		box-shadow:
			0 1px 1px var(--stock-shade-soft),
			0 6px 14px -6px var(--stock-shade),
			0 22px 34px -20px var(--stock-shade);
	}
	.sheet-stock > section {
		min-width: 0;
	}
	.sheet-stock input {
		min-width: 0;
	}
	/* Letterpress: ink bitten into the sheet, so a hairline of light under each stroke. */
	.legend {
		margin-bottom: 1rem;
		color: var(--ink);
		font: 500 0.75rem/1 var(--font-serif, serif);
		font-style: italic;
		letter-spacing: 0.04em;
		opacity: 0.8;
		text-shadow: 0 1px 0 var(--ink-bite);
	}
	.row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 1rem;
	}
	.row--surfaces {
		align-items: flex-start;
		gap: 2rem;
	}
	.row--end {
		justify-content: flex-end;
	}
	.field-label {
		color: var(--ink);
		font-size: 0.8125rem;
		text-shadow: 0 1px 0 var(--ink-bite);
	}

	/*
	 * ── Blind emboss ─────────────────────────────────────────────────────
	 * The key is the sheet itself pushed up: the same stock and grain, a lit
	 * upper-left slope, a shaded lower-right one, a soft cast shadow and a
	 * crisp crease where it leaves the sheet. Pressed or chosen, it is
	 * debossed: the slopes swap and the face sinks below the sheet.
	 */
	.emboss {
		--ink-colour: var(--ink);
		position: relative;
		display: inline-flex;
		cursor: pointer;
	}
	.emboss .face {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 0.45rem;
		min-height: 2.35rem;
		padding: 0 1.05rem;
		border-radius: 10px;
		background-color: var(--stock);
		background-image: var(--paper-key, none), var(--tex-grain), radial-gradient(120% 90% at 25% 10%, var(--stock-light), transparent 65%);
		background-size: var(--paper-key-size, cover), 96px, 100% 100%;
		background-blend-mode: var(--key-blend), soft-light, normal;
		box-shadow:
			inset 1px 1px 0 var(--stock-light),
			inset -1px -1px 1px var(--stock-shade-soft),
			-2px -2px 4px var(--stock-light),
			2px 3px 5px var(--stock-shade),
			5px 7px 12px -4px var(--stock-shade-soft);
		color: var(--ink-colour);
		font-size: 0.875rem;
		font-weight: 500;
		text-shadow: 0 1px 0 var(--ink-bite);
		transition:
			box-shadow var(--motion-press) var(--motion-ease-out),
			transform var(--motion-press) var(--motion-ease-out);
	}
	@media (hover: hover) {
		.emboss:hover:not(:disabled) .face {
			box-shadow:
				inset 1px 1px 0 var(--stock-light),
				inset -1px -1px 1px var(--stock-shade-soft),
				-3px -3px 6px var(--stock-light),
				3px 4px 7px var(--stock-shade),
				6px 9px 16px -4px var(--stock-shade-soft);
		}
	}
	.emboss:active:not(:disabled) .face,
	.emboss[data-state='on'] .face {
		transform: translateY(1px);
		background-image: var(--paper-key, none), var(--tex-grain), linear-gradient(160deg, var(--stock-shade-soft), transparent 45%);
		box-shadow:
			inset 2px 2px 4px var(--stock-shade),
			inset -2px -2px 3px var(--stock-light),
			0 0 0 transparent,
			0 1px 0 var(--stock-light),
			0 0 0 transparent;
	}
	/* Printed keys: a block of letterpress ink on the embossed face, its texture biting through. */
	.emboss[data-variant='primary'] .face,
	.emboss[data-variant='destructive'] .face {
		--ink-block: var(--primary);
		background-color: var(--ink-block);
		background-image: var(--tex-grain), var(--tex-mottle), radial-gradient(120% 90% at 25% 10%, rgb(255 255 255 / 0.25), transparent 65%);
		background-size: 96px, 440px, 100% 100%;
		background-blend-mode: overlay, soft-light, normal;
		color: var(--primary-foreground);
		text-shadow: 0 -1px 0 rgb(0 0 0 / 0.25);
	}
	.emboss[data-variant='destructive'] .face {
		--ink-block: var(--error);
		color: #fff7f2;
	}
	.emboss:disabled {
		cursor: not-allowed;
	}
	.emboss:disabled .face {
		color: color-mix(in srgb, var(--ink) 45%, transparent);
		box-shadow:
			inset 1px 1px 0 var(--stock-light),
			1px 1px 2px var(--stock-shade-soft);
	}
	.emboss--round .face {
		width: 2.6rem;
		height: 2.6rem;
		min-height: 0;
		padding: 0;
		border-radius: 50%;
	}
	.emboss--round {
		flex-direction: column;
		align-items: center;
		gap: 0.55rem;
	}
	.emboss--round[data-state='on'] .face {
		color: var(--lamp);
	}
	.emboss--mini .face {
		width: 1.9rem;
		min-height: 1.9rem;
		padding: 0;
		border-radius: 7px;
	}
	.key-run {
		display: inline-flex;
		gap: 0.4rem;
	}
	.key-run .emboss .face {
		padding-left: 0.75rem;
	}

	/* A pencil-written action: graphite with its own sheen, underlined by hand. */
	.pencil {
		padding: 0.2rem 0.1rem;
		color: color-mix(in srgb, var(--ink) 82%, #6b6a70);
		font-size: 0.875rem;
		font-weight: 500;
		text-decoration: underline wavy;
		text-decoration-color: color-mix(in srgb, var(--ink) 30%, transparent);
		text-decoration-thickness: 1px;
		text-underline-offset: 5px;
		cursor: pointer;
	}
	@media (hover: hover) {
		.pencil:hover {
			text-decoration-color: var(--lamp);
		}
	}

	/*
	 * ── Brass eyelet ─────────────────────────────────────────────────────
	 * A rolled brass ring set through the sheet. Unlit, the hole shows the
	 * dark behind the paper; lit, light comes through it.
	 */
	.eyelet {
		position: relative;
		flex: none;
		display: inline-block;
		width: 11px;
		height: 11px;
		border-radius: 50%;
		background: var(--brass-face);
		background-blend-mode: var(--brass-blend);
		box-shadow:
			inset 0 0 0 0.5px rgb(255 255 255 / 0.4),
			0 1px 1px var(--stock-shade),
			0 0 0 1px rgb(90 65 20 / 0.35);
	}
	.eyelet::after {
		content: '';
		position: absolute;
		inset: 3px;
		border-radius: 50%;
		background: radial-gradient(circle at 60% 70%, color-mix(in srgb, var(--hole) 70%, black), var(--hole));
		box-shadow: inset 1px 1px 1px rgb(0 0 0 / 0.7);
	}
	.eyelet--inline {
		margin-right: 0.1rem;
	}
	[data-state='on'] .eyelet::after,
	[aria-selected='true'] .eyelet::after,
	[aria-checked='true'] > .eyelet::after,
	.pull-tab[data-state='on'] .eyelet::after {
		background: radial-gradient(circle, #fff 0 25%, color-mix(in srgb, var(--lamp) 50%, white) 45%, var(--lamp));
		box-shadow:
			0 0 3px 1px color-mix(in srgb, var(--lamp) 80%, transparent),
			0 0 9px 2px color-mix(in srgb, var(--lamp) 40%, transparent);
	}
	.emboss--round .eyelet {
		order: -1;
	}

	/*
	 * ── Debossed fields ──────────────────────────────────────────────────
	 * Pressed down into the sheet: shade along the upper-left wall, light on
	 * the lower-right lip, the floor a shade darker than the sheet.
	 */
	.fields {
		display: grid;
		gap: 1rem;
		max-width: 34rem;
	}
	.field-row {
		display: grid;
		grid-template-columns: 9rem 1fr;
		align-items: center;
		gap: 1rem;
	}
	.deboss {
		width: 100%;
		min-height: 2.6rem;
		padding: 0 0.9rem;
		border-radius: 10px;
		background-color: color-mix(in srgb, var(--stock) 94%, black);
		background-image: var(--paper-key, none), var(--tex-grain);
		background-size: var(--paper-key-size, cover), 96px;
		background-blend-mode: var(--key-blend), soft-light;
		box-shadow:
			inset 2px 2px 4px var(--stock-shade),
			inset 1px 1px 1px var(--stock-shade-soft),
			inset -2px -2px 3px var(--stock-light),
			1px 1px 0 var(--stock-light);
		color: var(--ink);
		font-size: 0.875rem;
	}
	.deboss::placeholder {
		color: color-mix(in srgb, var(--ink) 45%, transparent);
		font-family: var(--font-serif, serif);
		font-style: italic;
	}
	.deboss--select,
	.deboss--affix {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.5rem;
		padding-right: 0.35rem;
		text-align: left;
		cursor: pointer;
	}
	.deboss--select {
		padding-right: 0.8rem;
	}
	.deboss--affix input {
		flex: 1;
		background: none;
		font-family: var(--font-mono, monospace);
		letter-spacing: 0.1em;
	}

	/*
	 * ── Pull tab ─────────────────────────────────────────────────────────
	 * A pop-up book's tab: a slot cut in the sheet, a card tab riding in it
	 * with a brass eyelet as its grip. Pulled across, it uncovers "on"
	 * printed under it, and the eyelet lights.
	 */
	.switches {
		display: grid;
		gap: 1.1rem;
		max-width: 26rem;
	}
	.switch-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 1rem;
	}
	.pull-tab {
		position: relative;
		width: 4.6rem;
		height: 1.9rem;
		cursor: pointer;
	}
	.pull-tab-slot {
		position: absolute;
		inset: 0.45rem 0;
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0 0.45rem;
		border-radius: 3px;
		background: color-mix(in srgb, var(--stock) 78%, black);
		box-shadow:
			inset 1px 2px 3px rgb(0 0 0 / 0.45),
			inset 0 0 0 1px rgb(0 0 0 / 0.08),
			0 1px 0 var(--stock-light);
		font: italic 500 0.6875rem/1 var(--font-serif, serif);
	}
	.pull-tab-word {
		color: color-mix(in srgb, var(--ink) 70%, transparent);
	}
	.pull-tab-word--on {
		color: var(--lamp);
		font-weight: 700;
	}
	.pull-tab-card {
		position: absolute;
		top: 0;
		bottom: 0;
		left: 0;
		width: 2.6rem;
		display: grid;
		place-items: center;
		border-radius: 4px;
		background-color: var(--stock);
		background-image: var(--paper-key, none), var(--tex-grain), linear-gradient(180deg, var(--stock-light), transparent 50%);
		background-size: var(--paper-key-size, cover), 96px, 100% 100%;
		background-blend-mode: var(--key-blend), soft-light, normal;
		box-shadow:
			inset 0 1px 0 var(--stock-light),
			0 0 0 0.5px var(--stock-shade-soft),
			1px 2px 3px var(--stock-shade),
			3px 5px 8px -3px var(--stock-shade-soft);
		transition: translate var(--motion-slide) var(--motion-ease-out);
	}
	/* Off, the tab covers "on" (right); pulled to the right when on, it covers "off". */
	.pull-tab[data-state='off'] .pull-tab-card {
		translate: 2rem 0;
	}

	/*
	 * ── Volvelle ─────────────────────────────────────────────────────────
	 * A printed paper wheel on a brass split pin: the scale is printed on the
	 * sheet, the disc turns over it, a window and an arrow on the disc point
	 * at the value. The disc is a separate layer of card with its own shadow.
	 */
	.wheels {
		display: flex;
		flex-wrap: wrap;
		gap: 1.5rem;
	}
	.wheel-block {
		display: grid;
		justify-items: center;
		gap: 0.5rem;
	}
	.wheel {
		position: relative;
		width: 7.5rem;
		height: 7.5rem;
		border-radius: 50%;
		cursor: grab;
		touch-action: none;
	}
	.wheel:focus-visible {
		outline: 2px solid var(--ring);
		outline-offset: 2px;
	}
	/* The scale's ticks, printed on the sheet in a ring just outside the disc. */
	.wheel-ticks {
		position: absolute;
		inset: 0;
		border-radius: 50%;
		background: repeating-conic-gradient(from -135deg, color-mix(in srgb, var(--ink) 60%, transparent) 0 0.8deg, transparent 0.8deg 13.5deg);
		mask: radial-gradient(circle closest-side, transparent 0 66%, #000 67% 76%, transparent 77%);
		-webkit-mask: radial-gradient(circle closest-side, transparent 0 66%, #000 67% 76%, transparent 77%);
	}
	.wheel-number {
		position: absolute;
		translate: -50% -50%;
		color: var(--ink);
		font: 500 0.625rem/1 var(--font-serif, serif);
		text-shadow: 0 1px 0 var(--ink-bite);
	}
	.wheel-disc {
		position: absolute;
		inset: 22%;
		border-radius: 50%;
		background-color: color-mix(in srgb, var(--stock) 92%, #c9a45a);
		background-image:
			var(--tex-grain),
			repeating-radial-gradient(circle, transparent 0 7px, color-mix(in srgb, var(--ink) 10%, transparent) 7px 7.5px),
			radial-gradient(circle at 35% 30%, var(--stock-light), transparent 70%);
		background-size: 96px, 100% 100%, 100% 100%;
		background-blend-mode: soft-light, normal, normal;
		box-shadow:
			inset 0 0 0 1px var(--stock-shade-soft),
			1px 2px 2px var(--stock-shade),
			3px 5px 8px -2px var(--stock-shade-soft);
		rotate: var(--angle);
	}
	/* The window cut in the disc and its printed arrow, both turning with it. */
	.wheel-window {
		position: absolute;
		top: -9%;
		left: 50%;
		width: 0;
		height: 0;
		translate: -50% 0;
		border-left: 7px solid transparent;
		border-right: 7px solid transparent;
		border-bottom: 12px solid var(--error);
		filter: drop-shadow(0 1px 0 rgb(0 0 0 / 0.2));
	}
	.wheel-pointer {
		position: absolute;
		top: 12%;
		left: calc(50% - 1px);
		width: 2px;
		height: 26%;
		border-radius: 1px;
		background: var(--error);
	}
	.split-pin {
		position: absolute;
		top: 50%;
		left: 50%;
		width: 15px;
		height: 15px;
		translate: -50% -50%;
		border-radius: 50%;
		background:
			radial-gradient(circle at 36% 30%, rgb(255 255 255 / 0.85) 0 10%, transparent 32%),
			var(--brass-face);
		background-blend-mode: normal, var(--brass-blend);
		box-shadow:
			inset 0 -1px 1px rgb(60 40 10 / 0.5),
			0 1px 2px rgb(60 40 10 / 0.5),
			0 0 0 1px rgb(90 65 20 / 0.3);
	}

	/*
	 * ── Punched strip ────────────────────────────────────────────────────
	 * A row of holes punched through the sheet: dark until the value reaches
	 * them, then lit from behind.
	 */
	.meters {
		display: grid;
		gap: 1rem;
		max-width: 38rem;
	}
	.meter-row {
		display: grid;
		grid-template-columns: 13rem 1fr;
		align-items: center;
		gap: 1rem;
	}
	.punch-strip {
		display: grid;
		grid-template-columns: repeat(24, 1fr);
		gap: 4px;
	}
	.punch {
		aspect-ratio: 1;
		max-width: 11px;
		border-radius: 50%;
		background: radial-gradient(circle at 60% 70%, color-mix(in srgb, var(--hole) 70%, black), var(--hole));
		box-shadow:
			inset 1px 1px 2px rgb(0 0 0 / 0.75),
			1px 1px 0 var(--stock-light);
	}
	.punch[data-lit='true'] {
		--glow: var(--lamp);
		background: radial-gradient(circle, #fff 0 22%, color-mix(in srgb, var(--glow) 55%, white) 45%, var(--glow));
		box-shadow:
			inset 1px 1px 1px rgb(0 0 0 / 0.35),
			0 0 4px 1px color-mix(in srgb, var(--glow) 55%, transparent);
	}
	.punch[data-lit='true'][data-warm='true'] {
		--glow: #e0782f;
	}

	/* ── Lifted surfaces: index cards ──────────────────────────────────── */
	.menu-card {
		display: grid;
		gap: 2px;
		min-width: 13rem;
		padding: 6px;
		border-radius: 3px;
		background-color: var(--stock);
		background-image: var(--paper-key, none), repeating-linear-gradient(180deg, transparent 0 35px, rgb(70 120 170 / 0.18) 35px 36px);
		background-size: var(--paper-key-size, cover), 100% 100%;
		background-blend-mode: var(--key-blend), normal;
		box-shadow:
			0 1px 1px var(--stock-shade-soft),
			3px 10px 22px -8px var(--stock-shade);
		rotate: -0.6deg;
	}
	.menu-row {
		display: flex;
		align-items: center;
		gap: 0.6rem;
		min-height: 2.25rem;
		padding: 0 0.7rem;
		border-radius: 3px;
		font-size: 0.875rem;
	}
	.menu-row:hover {
		background: color-mix(in srgb, #ffe766 45%, transparent);
	}
	.menu-row--danger {
		color: var(--error);
	}
	.menu-rule {
		margin: 2px 6px;
		border: 0;
		border-top: 1px solid rgb(200 60 50 / 0.35);
	}
	.dialog-card {
		position: relative;
		display: grid;
		gap: 0.75rem;
		width: min(100%, 23rem);
		padding: 1.75rem 1.75rem 1.5rem;
		border-radius: 3px;
		background-color: var(--stock);
		background-image: var(--paper-key, none), var(--tex-grain);
		background-size: var(--paper-key-size, cover), 96px;
		background-blend-mode: var(--key-blend), soft-light;
		box-shadow:
			0 1px 1px var(--stock-shade-soft),
			4px 16px 30px -10px var(--stock-shade);
	}
	/* Brass corner protectors, as on a ledger. */
	.corner {
		position: absolute;
		width: 18px;
		height: 18px;
		background: var(--brass-face);
		background-blend-mode: var(--brass-blend);
		box-shadow: 1px 1px 2px rgb(60 40 10 / 0.4);
	}
	.corner--tl {
		top: -2px;
		left: -2px;
		clip-path: polygon(0 0, 100% 0, 0 100%);
		border-top-left-radius: 4px;
	}
	.corner--tr {
		top: -2px;
		right: -2px;
		clip-path: polygon(0 0, 100% 0, 100% 100%);
		border-top-right-radius: 4px;
	}
	.corner--bl {
		bottom: -2px;
		left: -2px;
		clip-path: polygon(0 0, 100% 100%, 0 100%);
		border-bottom-left-radius: 4px;
	}
	.corner--br {
		right: -2px;
		bottom: -2px;
		clip-path: polygon(100% 0, 100% 100%, 0 100%);
		border-bottom-right-radius: 4px;
	}
	.dialog-title {
		font-family: var(--font-serif, serif);
		font-size: 1.25rem;
		font-weight: 600;
	}
	.dialog-text {
		color: var(--muted-foreground);
		font-size: 0.875rem;
	}
	/* A manila tag with a brass-ringed hole, tied on: the tooltip. */
	.tag {
		position: relative;
		align-self: flex-start;
		display: inline-flex;
		align-items: center;
		gap: 0.45rem;
		padding: 0.35rem 0.75rem 0.35rem 0.5rem;
		background-color: #e9d3a3;
		background-image: var(--tex-grain), var(--tex-mottle);
		background-size: 96px, 440px;
		background-blend-mode: soft-light, soft-light;
		clip-path: polygon(10px 0, 100% 0, 100% 100%, 10px 100%, 0 50%);
		filter: drop-shadow(1px 2px 1.5px rgb(60 40 10 / 0.35));
		color: #3a2a12;
		font: italic 500 0.75rem/1.2 var(--font-serif, serif);
		rotate: -2deg;
	}
	.tag-hole {
		width: 7px;
		height: 7px;
		margin-left: 4px;
		border-radius: 50%;
		background: var(--brass-face);
		background-blend-mode: var(--brass-blend);
		box-shadow: inset 0 0 0 2px #6b4f1c;
	}

	@media (max-width: 640px) {
		.field-row,
		.meter-row {
			grid-template-columns: 1fr;
			gap: 0.4rem;
		}
	}
</style>
