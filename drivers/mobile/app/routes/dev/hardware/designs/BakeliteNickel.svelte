<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	import { ChevronDown, Eye } from '@lucide/svelte';
	import {
		CHANNELS,
		DOWNLOAD_PERCENT,
		EQ_BANDS,
		KNOB_NUMBERS,
		METER_SEGMENTS,
		NAV_KEYS,
		USAGE_PERCENT,
		dragKnob,
		knobAngle,
		ledLit,
		ledZone,
		scalePosition,
		stepKnob,
		type EqBand
	} from '../specimen.js';

	/*
	 * Design B, bakelite and nickel. Every part is built as the object is: a
	 * housing recessed into the panel and a cap with side walls that sinks into
	 * it; ivory (light) or brown-black (dark) bakelite with mottle and grain,
	 * brushed and spun nickel, glass jewels and LED lenses (the textures are
	 * `--tex-*` in app.css). One light, from the top left, lights all of it.
	 */

	let currentPage = $state('settings');
	let channel = $state('learning');
	let source = $state('cloud');
	let switches = $state({ reminders: true, partOfSpeech: false });
	let scale = $state(100);
	let faders = $state<Record<EqBand, number>>({ bass: 40, mid: 55, treble: 70 });
	let knobs = $state<Record<EqBand, number>>({ bass: 35, mid: 60, treble: 75 });

	const SWITCH_ROWS = [
		{ key: 'reminders', label: 'Daily reminder' },
		{ key: 'partOfSpeech', label: 'Show part of speech' }
	] as const;
</script>

<div class="specimen">
	<div class="panel">
		<section>
			<h2 class="legend">Navigation</h2>
			<div class="row custom-selection">
				{#each NAV_KEYS as key (key.id)}
					<button
						class="round-key"
						aria-label={key.label}
						data-state={currentPage === key.id ? 'on' : 'off'}
						onclick={() => (currentPage = key.id)}
					>
						<span class="jewel" aria-hidden="true"></span>
						<span class="round-key-bezel" aria-hidden="true"></span>
						<span class="round-key-cap"><key.icon size={16} strokeWidth={2} /></span>
					</button>
				{/each}
			</div>
		</section>

		<section>
			<h2 class="legend">Push keys</h2>
			<div class="row">
				<button class="key"><span class="cap">Test connection</span></button>
				<button class="key" data-variant="primary"><span class="cap">Save changes</span></button>
				<button class="key" data-variant="destructive"><span class="cap">Delete session</span></button>
				<button class="key" disabled><span class="cap">Download</span></button>
				<button class="print-key">Hide changes</button>
				<button class="print-key">Whole text</button>
			</div>
		</section>

		<section>
			<h2 class="legend">Channel selector</h2>
			<div class="row">
				<div class="key-bank custom-selection" role="tablist" aria-label="Settings">
					{#each CHANNELS as item (item.id)}
						<button
							class="bank-key"
							role="tab"
							aria-selected={channel === item.id}
							data-state={channel === item.id ? 'on' : 'off'}
							onclick={() => (channel = item.id)}
						>
							<span class="jewel" aria-hidden="true"></span>
							<span class="cap">{item.label}</span>
						</button>
					{/each}
				</div>
				<div class="key-bank custom-selection" role="radiogroup" aria-label="Speech-to-text">
					{#each ['local', 'cloud'] as option (option)}
						<button
							class="bank-key"
							role="radio"
							aria-checked={source === option}
							data-state={source === option ? 'on' : 'off'}
							onclick={() => (source = option)}
						>
							<span class="jewel" aria-hidden="true"></span>
							<span class="cap">{option === 'local' ? 'Local' : 'Cloud'}</span>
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
					<input class="well" placeholder="Job interview practice" />
				</label>
				<div class="field-row">
					<span class="field-label">Studying</span>
					<button class="well well--select">
						<span>French (Français)</span>
						<span class="key key--mini" aria-hidden="true"><span class="cap"><ChevronDown size={14} /></span></span>
					</button>
				</div>
				<label class="field-row">
					<span class="field-label">Groq key</span>
					<span class="well well--affix">
						<input type="password" value="gsk_example_key" aria-label="Groq key" />
						<button class="key key--mini" aria-label="Show the key"><span class="cap"><Eye size={14} /></span></button>
					</span>
				</label>
			</div>
		</section>

		<section>
			<h2 class="legend">Switches</h2>
			<div class="switches">
				{#each SWITCH_ROWS as item (item.key)}
					<div class="switch-row">
						<span class="field-label">{item.label}</span>
						<button
							class="rocker"
							role="switch"
							aria-checked={switches[item.key]}
							aria-label={item.label}
							data-state={switches[item.key] ? 'on' : 'off'}
							onclick={() => (switches[item.key] = !switches[item.key])}
						>
							<span class="rocker-face" aria-hidden="true">
								<span class="rocker-mark">O</span>
								<span class="rocker-mark">I</span>
							</span>
						</button>
					</div>
				{/each}
			</div>
		</section>

		<section>
			<h2 class="legend">Knobs and faders</h2>
			<div class="row row--controls">
				<div class="knobs">
					{#each EQ_BANDS as band (band)}
						<div class="knob-block">
							<div class="knob-area">
								{#each KNOB_NUMBERS as number (number)}
									{@const position = scalePosition(number)}
									<span class="knob-number" style:left={position.left} style:top={position.top} aria-hidden="true">{number}</span>
								{/each}
								<div
									class="knob"
									role="slider"
									tabindex="0"
									aria-label={band}
									aria-valuemin={0}
									aria-valuemax={100}
									aria-valuenow={knobs[band]}
									style:--angle="{knobAngle(knobs[band])}deg"
									onpointerdown={(event) => dragKnob(event, () => knobs[band], (value) => (knobs[band] = value))}
									onkeydown={(event) => stepKnob(event, () => knobs[band], (value) => (knobs[band] = value))}
								>
									<span class="knob-skirt" aria-hidden="true"></span>
									<span class="knob-cap" aria-hidden="true"></span>
									<span class="knob-pointer" aria-hidden="true"></span>
								</div>
							</div>
							<span class="engraved">{band}</span>
						</div>
					{/each}
				</div>

				<div class="faders">
					<label class="fader-block">
						<span class="field-label">Interface scale <span class="readout">{scale}%</span></span>
						<input class="fader" type="range" min="80" max="150" step="5" bind:value={scale} style:--fill="{((scale - 80) / 70) * 100}%" />
					</label>
					<div class="eq">
						{#each EQ_BANDS as band (band)}
							<label class="eq-band">
								<input class="fader fader--vertical" type="range" min="0" max="100" bind:value={faders[band]} style:--fill="{faders[band]}%" aria-label={band} />
								<span class="engraved">{band}</span>
							</label>
						{/each}
					</div>
				</div>
			</div>
		</section>

		<section>
			<h2 class="legend">Meters</h2>
			<div class="meters">
				<div class="meter-row">
					<span class="field-label">Downloading Whisper small</span>
					<div class="meter-window" role="progressbar" aria-valuenow={DOWNLOAD_PERCENT} aria-valuemin={0} aria-valuemax={100}>
						{#each Array.from({ length: METER_SEGMENTS }, (_, i) => i) as segment (segment)}
							<span class="led" data-lit={ledLit(segment, DOWNLOAD_PERCENT)} data-zone="accent"></span>
						{/each}
					</div>
				</div>
				<div class="meter-row">
					<span class="field-label">Groq speech this hour</span>
					<div class="meter-window" role="meter" aria-valuenow={USAGE_PERCENT} aria-valuemin={0} aria-valuemax={100}>
						{#each Array.from({ length: METER_SEGMENTS }, (_, i) => i) as segment (segment)}
							<span class="led" data-lit={ledLit(segment, USAGE_PERCENT)} data-zone={ledZone(segment)}></span>
						{/each}
					</div>
				</div>
			</div>
		</section>

		<section>
			<h2 class="legend">Lifted surfaces</h2>
			<div class="row row--controls">
				<div class="menu-slip" role="menu" aria-label="Session actions">
					<div class="menu-row" role="menuitem">Rename session</div>
					<div class="menu-row" role="menuitemradio" aria-checked="true"><span class="jewel" aria-hidden="true"></span>Exam</div>
					<div class="menu-row" role="menuitemradio" aria-checked="false"><span class="jewel" aria-hidden="true"></span>Casual</div>
					<hr class="menu-rule" />
					<div class="menu-row menu-row--danger" role="menuitem">Delete session</div>
				</div>
				<div class="dialog-plate" role="dialog" aria-label="Delete this session?">
					<span class="screw screw--tl" aria-hidden="true"></span>
					<span class="screw screw--tr" aria-hidden="true"></span>
					<span class="screw screw--bl" aria-hidden="true"></span>
					<span class="screw screw--br" aria-hidden="true"></span>
					<h3 class="dialog-title">Delete this session?</h3>
					<p class="dialog-text">Its takes, recordings and feedback go. This cannot be undone.</p>
					<div class="row row--end">
						<button class="key"><span class="cap">Keep session</span></button>
						<button class="key" data-variant="destructive"><span class="cap">Delete</span></button>
					</div>
				</div>
				<span class="dymo" role="tooltip">More attempt actions</span>
			</div>
		</section>
	</div>
</div>

<style>
	/*
	 * ── Materials ────────────────────────────────────────────────────────
	 * Light: ivory bakelite and aged nickel on paper. Dark: brown-black
	 * bakelite and darker nickel. The light is at the top left in both.
	 */
	.specimen {
		--bk-top: #fbf6ec;
		--bk: #ede5d4;
		--bk-low: #ddd2bd;
		--bk-wall: #c2b49a;
		--bk-edge: rgba(92, 72, 42, 0.42);
		--sheen: rgba(255, 255, 255, 0.55);
		--metal-hi: #fbf9f4;
		--metal-mid: #c4beb2;
		--metal-lo: #8e877a;
		--well: #e2d9c8;
		--recess-dark: rgba(84, 64, 34, 0.42);
		--recess-deep: rgba(60, 44, 20, 0.5);
		--recess-light: rgba(255, 255, 255, 0.9);
		--cast: rgba(70, 52, 25, 0.3);
		--contact: rgba(50, 36, 16, 0.42);
		--lift-light: rgba(255, 255, 255, 0.85);
		--ink-print: #2a2620;
		--emboss: rgba(255, 255, 255, 0.75);
		--glass-off: #33413d;
		--lamp: var(--primary);

		/*
		 * Bakelite: a broad sheen from the light, the mottle and grain of the
		 * moulding (blended, so the colour stays), over the shading of its form.
		 */
		--bakelite:
			radial-gradient(130% 100% at 28% 0%, var(--sheen), transparent 58%),
			var(--tex-mottle) 0 0 / 440px,
			var(--tex-grain) 0 0 / 96px,
			linear-gradient(180deg, var(--bk-top), var(--bk) 48%, var(--bk-low));
		--bakelite-blend: normal, soft-light, overlay, normal;
		/* Nickel: a ring of reflections (what a turned metal part mirrors), brushed. */
		--nickel:
			var(--tex-brushed) 0 0 / 320px 40px,
			conic-gradient(from 215deg, var(--metal-hi), var(--metal-mid) 14%, var(--metal-hi) 27%, var(--metal-lo) 42%, var(--metal-mid) 55%, var(--metal-hi) 68%, var(--metal-lo) 84%, var(--metal-hi));
		--nickel-blend: overlay, normal;
	}
	:global([data-theme='dark']) .specimen {
		--bk-top: #403830;
		--bk: #2f2924;
		--bk-low: #241f1b;
		--bk-wall: #15120f;
		--bk-edge: rgba(0, 0, 0, 0.7);
		--sheen: rgba(255, 238, 210, 0.13);
		--metal-hi: #d9d3c8;
		--metal-mid: #857e72;
		--metal-lo: #4a453d;
		--well: #171512;
		--recess-dark: rgba(0, 0, 0, 0.8);
		--recess-deep: rgba(0, 0, 0, 0.9);
		--recess-light: rgba(255, 238, 210, 0.08);
		--cast: rgba(0, 0, 0, 0.65);
		--contact: rgba(0, 0, 0, 0.75);
		--lift-light: rgba(255, 238, 210, 0.05);
		--ink-print: #ece5d8;
		--emboss: rgba(0, 0, 0, 0.6);
		--glass-off: #1b2522;
	}

	/* ── The panel ─────────────────────────────────────────────────────── */
	.panel {
		position: relative;
		display: grid;
		gap: 2.4rem;
		max-width: 62rem;
		margin-inline: auto;
		padding: 2.5rem clamp(1.25rem, 4vw, 3rem);
		border-radius: 14px;
		background-color: var(--card);
		background-image: var(--paper-key, none);
		background-size: var(--paper-key-size, cover);
		background-blend-mode: var(--key-blend);
		box-shadow:
			inset 0 1px 0 var(--sheen),
			-6px -6px 14px var(--lift-light),
			8px 10px 22px -6px var(--cast);
	}
	.panel > section {
		min-width: 0;
	}
	.panel input {
		min-width: 0;
	}
	.legend {
		margin-bottom: 1rem;
		font: 600 0.6875rem/1rem var(--font-mono, monospace);
		letter-spacing: 0.16em;
		text-transform: uppercase;
		color: var(--muted-foreground);
		text-shadow: 0 1px 0 var(--emboss);
	}
	.row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 1rem;
	}
	.row--controls {
		align-items: flex-start;
		gap: 2.5rem;
	}
	.row--end {
		justify-content: flex-end;
	}
	.field-label {
		font-size: 0.8125rem;
		color: var(--ink-print);
		text-shadow: 0 1px 0 var(--emboss);
	}
	.engraved {
		font: 600 0.625rem/1 var(--font-mono, monospace);
		letter-spacing: 0.16em;
		text-transform: uppercase;
		color: var(--ink-print);
		opacity: 0.75;
		text-shadow: 0 1px 0 var(--emboss);
	}
	.readout {
		margin-left: 0.4rem;
		font: 500 0.75rem var(--font-mono, monospace);
		color: var(--muted-foreground);
	}

	/*
	 * ── Push key ─────────────────────────────────────────────────────────
	 * The button is the housing: a slot pressed into the panel. The cap sits
	 * in it on a visible side wall (the solid shadow under it) and casts a
	 * short shadow into the slot. Pressed, the cap sinks to the slot's floor.
	 */
	.key {
		--wall: 3px;
		--cap-top: var(--bk-top);
		--cap: var(--bk);
		--cap-low: var(--bk-low);
		--cap-wall: var(--bk-wall);
		--cap-ink: var(--ink-print);
		--cap-emboss: var(--emboss);

		display: inline-grid;
		padding: 3px 3px calc(3px + var(--wall));
		border-radius: 12px;
		background: var(--well);
		box-shadow:
			inset 0 2px 3px var(--recess-dark),
			inset 0 -1px 0 var(--recess-light),
			0 1px 0 var(--lift-light);
		cursor: pointer;
	}
	.key .cap {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 0.4rem;
		min-height: 2.1rem;
		padding: 0 1rem;
		border-radius: 9px;
		background:
			radial-gradient(130% 100% at 28% 0%, var(--sheen), transparent 58%),
			var(--tex-mottle) 0 0 / 440px,
			var(--tex-grain) 0 0 / 96px,
			linear-gradient(180deg, var(--cap-top), var(--cap) 48%, var(--cap-low));
		background-blend-mode: var(--bakelite-blend);
		box-shadow:
			inset 0 1px 0 rgba(255, 255, 255, 0.5),
			inset 0 -1px 1px rgba(0, 0, 0, 0.12),
			0 var(--wall) 0 var(--cap-wall),
			0 var(--wall) 0 1px var(--bk-edge),
			0 calc(var(--wall) + 2px) 4px var(--cast);
		color: var(--cap-ink);
		font-size: 0.875rem;
		font-weight: 500;
		text-shadow: 0 1px 0 var(--cap-emboss);
		transition:
			transform var(--motion-press) var(--motion-ease-out),
			box-shadow var(--motion-press) var(--motion-ease-out);
	}
	@media (hover: hover) {
		.key:hover:not(:disabled) .cap {
			--cap-top: color-mix(in srgb, var(--bk-top) 70%, white);
		}
	}
	.key:active:not(:disabled) .cap {
		transform: translateY(var(--wall));
		box-shadow:
			inset 0 1px 0 rgba(255, 255, 255, 0.35),
			inset 0 -1px 1px rgba(0, 0, 0, 0.12),
			0 0 0 var(--cap-wall),
			0 0 0 1px var(--bk-edge),
			0 1px 2px var(--cast);
	}
	/* Coloured keys: enamel, glossier, on a wall of their own colour. */
	.key[data-variant='primary'],
	.key[data-variant='destructive'] {
		--enamel: var(--primary);
		--cap-top: color-mix(in srgb, var(--enamel) 55%, white);
		--cap: var(--enamel);
		--cap-low: color-mix(in srgb, var(--enamel) 78%, black);
		--cap-wall: color-mix(in srgb, var(--enamel) 55%, black);
		--cap-ink: var(--primary-foreground);
		--cap-emboss: rgba(0, 0, 0, 0.3);
	}
	.key[data-variant='destructive'] {
		--enamel: var(--error);
		--cap-ink: #fff7f2;
	}
	.key[data-variant='primary'] .cap,
	.key[data-variant='destructive'] .cap {
		background:
			radial-gradient(110% 70% at 50% -10%, rgba(255, 255, 255, 0.45), transparent 60%),
			var(--tex-grain) 0 0 / 96px,
			linear-gradient(180deg, var(--cap-top), var(--cap) 45%, var(--cap-low));
		background-blend-mode: normal, soft-light, normal;
	}
	.key:disabled {
		cursor: not-allowed;
	}
	.key:disabled .cap {
		opacity: 0.55;
		transform: translateY(var(--wall));
		box-shadow:
			inset 0 1px 0 rgba(255, 255, 255, 0.3),
			0 0 0 1px var(--bk-edge);
	}
	.key--mini {
		--wall: 2px;
		padding: 2px 2px calc(2px + var(--wall));
		border-radius: 9px;
	}
	.key--mini .cap {
		width: 1.75rem;
		min-height: 1.6rem;
		padding: 0;
		border-radius: 7px;
		color: var(--muted-foreground);
	}

	/* Printed panel text: ink with an embossed edge, underlined in the lamp's colour on hover. */
	.print-key {
		padding: 0.25rem 0.15rem;
		color: var(--ink-print);
		font-size: 0.875rem;
		font-weight: 500;
		text-decoration: underline;
		text-decoration-color: color-mix(in srgb, var(--ink-print) 28%, transparent);
		text-underline-offset: 4px;
		text-shadow: 0 1px 0 var(--emboss);
		cursor: pointer;
	}
	@media (hover: hover) {
		.print-key:hover {
			text-decoration-color: var(--lamp);
		}
	}

	/*
	 * ── Jewel lamp ───────────────────────────────────────────────────────
	 * Faceted glass in a nickel ring. Unlit, the tinted glass shows only a
	 * glint; lit, the facets blaze and light spills onto the panel.
	 */
	.jewel {
		position: relative;
		flex: none;
		display: inline-block;
		width: 10px;
		height: 10px;
		border-radius: 50%;
		background: var(--nickel);
		background-blend-mode: var(--nickel-blend);
		box-shadow:
			0 1px 1px var(--contact),
			0 0 0 0.5px var(--bk-edge);
	}
	.jewel::after {
		content: '';
		position: absolute;
		inset: 2px;
		border-radius: 50%;
		background:
			radial-gradient(circle at 35% 30%, rgba(255, 255, 255, 0.55) 0 14%, transparent 34%),
			repeating-conic-gradient(from 10deg, rgba(255, 255, 255, 0.08) 0 30deg, rgba(0, 0, 0, 0.18) 30deg 60deg),
			radial-gradient(circle at 50% 60%, color-mix(in srgb, var(--glass-off) 70%, var(--lamp)), var(--glass-off));
		box-shadow: inset 0 1px 1px rgba(0, 0, 0, 0.5);
	}
	[data-state='on'] > .jewel::after,
	[aria-checked='true'] > .jewel::after {
		background:
			radial-gradient(circle at 35% 30%, white 0 16%, transparent 38%),
			repeating-conic-gradient(from 10deg, rgba(255, 255, 255, 0.28) 0 30deg, rgba(0, 0, 0, 0.08) 30deg 60deg),
			radial-gradient(circle, color-mix(in srgb, var(--lamp) 40%, white), var(--lamp) 70%);
		box-shadow:
			0 0 4px 1px color-mix(in srgb, var(--lamp) 80%, transparent),
			0 0 12px 3px color-mix(in srgb, var(--lamp) 40%, transparent);
	}

	/*
	 * ── Round key ────────────────────────────────────────────────────────
	 * A domed bakelite cap in a nickel bezel, in a soft collar of the panel,
	 * with its jewel above. The current page stays pressed in, lit.
	 */
	.round-key {
		position: relative;
		display: grid;
		place-items: center;
		width: 2.9rem;
		height: 2.9rem;
		margin-top: 0.75rem;
		border-radius: 50%;
		box-shadow:
			-3px -3px 6px var(--lift-light),
			3px 4px 8px -2px var(--cast);
		cursor: pointer;
	}
	.round-key > .jewel {
		position: absolute;
		top: -14px;
		left: 50%;
		translate: -50% 0;
	}
	.round-key-bezel {
		position: absolute;
		inset: 0;
		border-radius: 50%;
		background: var(--nickel);
		background-blend-mode: var(--nickel-blend);
		box-shadow:
			inset 0 1px 0 rgba(255, 255, 255, 0.6),
			inset 0 -1px 1px rgba(0, 0, 0, 0.35),
			0 1px 1px var(--contact);
	}
	/* The bezel's bore: a dark ring the cap sits in. */
	.round-key-bezel::after {
		content: '';
		position: absolute;
		inset: 4px;
		border-radius: 50%;
		background: var(--bk-wall);
		box-shadow: inset 0 2px 3px var(--recess-deep);
	}
	.round-key-cap {
		position: relative;
		display: grid;
		place-items: center;
		width: 2.05rem;
		height: 2.05rem;
		border-radius: 50%;
		background:
			radial-gradient(circle at 34% 26%, rgba(255, 255, 255, 0.7) 0 6%, transparent 30%),
			var(--tex-mottle) 0 0 / 440px,
			var(--tex-grain) 0 0 / 96px,
			radial-gradient(circle at 40% 30%, var(--bk-top), var(--bk) 55%, var(--bk-low) 85%, var(--bk-wall));
		background-blend-mode: normal, soft-light, overlay, normal;
		box-shadow:
			0 2px 0 var(--bk-wall),
			0 3px 3px var(--recess-deep);
		color: var(--ink-print);
		transform: translateY(-1px);
		transition:
			transform var(--motion-press) var(--motion-ease-out),
			box-shadow var(--motion-press) var(--motion-ease-out);
	}
	.round-key:active .round-key-cap,
	.round-key[data-state='on'] .round-key-cap {
		transform: translateY(1px) scale(0.97);
		background:
			radial-gradient(circle at 34% 26%, rgba(255, 255, 255, 0.4) 0 6%, transparent 30%),
			var(--tex-mottle) 0 0 / 440px,
			var(--tex-grain) 0 0 / 96px,
			radial-gradient(circle at 40% 30%, var(--bk), var(--bk-low) 60%, var(--bk-wall));
		background-blend-mode: normal, soft-light, overlay, normal;
		box-shadow:
			0 0 0 var(--bk-wall),
			0 1px 1px var(--recess-deep);
	}
	.round-key[data-state='on'] .round-key-cap {
		color: var(--lamp);
	}

	/*
	 * ── Key bank ─────────────────────────────────────────────────────────
	 * Latching keys side by side in one slot; the latched key sits down in
	 * it, its jewel lit.
	 */
	.key-bank {
		display: inline-flex;
		gap: 3px;
		padding: 3px 3px 6px;
		border-radius: 13px;
		background: var(--well);
		box-shadow:
			inset 0 2px 3px var(--recess-dark),
			inset 0 -1px 0 var(--recess-light),
			0 1px 0 var(--lift-light);
	}
	.bank-key {
		--wall: 3px;
		position: relative;
		cursor: pointer;
	}
	.bank-key .cap {
		display: inline-flex;
		align-items: center;
		min-height: 2.1rem;
		padding: 0 1rem 0 1.75rem;
		border-radius: 9px;
		background: var(--bakelite);
		background-blend-mode: var(--bakelite-blend);
		box-shadow:
			inset 0 1px 0 rgba(255, 255, 255, 0.5),
			0 var(--wall) 0 var(--bk-wall),
			0 var(--wall) 0 1px var(--bk-edge),
			0 calc(var(--wall) + 2px) 4px var(--cast);
		color: var(--muted-foreground);
		font-size: 0.875rem;
		font-weight: 500;
		text-shadow: 0 1px 0 var(--emboss);
		transition:
			transform var(--motion-press) var(--motion-ease-out),
			box-shadow var(--motion-press) var(--motion-ease-out);
	}
	.bank-key > .jewel {
		position: absolute;
		z-index: 1;
		top: calc(50% - 6.5px);
		left: 0.7rem;
		transition: transform var(--motion-press) var(--motion-ease-out);
	}
	.bank-key[data-state='on'] .cap,
	.bank-key:active .cap {
		transform: translateY(var(--wall));
		box-shadow:
			inset 0 1px 0 rgba(255, 255, 255, 0.3),
			inset 0 2px 4px rgba(0, 0, 0, 0.1),
			0 0 0 var(--bk-wall),
			0 0 0 1px var(--bk-edge),
			0 1px 2px var(--cast);
		color: var(--ink-print);
	}
	.bank-key[data-state='on'] > .jewel,
	.bank-key:active > .jewel {
		transform: translateY(var(--wall));
	}

	/*
	 * ── Wells ────────────────────────────────────────────────────────────
	 * Recessed into the panel: the upper rim in shadow, the lower lip
	 * catching the light, powder-coated inside.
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
	.well {
		width: 100%;
		min-height: 2.6rem;
		padding: 0 0.9rem;
		border-radius: 11px;
		background:
			linear-gradient(180deg, rgba(0, 0, 0, 0.06), transparent 40%),
			var(--tex-grain) 0 0 / 96px,
			var(--well);
		background-blend-mode: normal, soft-light, normal;
		box-shadow:
			inset 0 2px 4px var(--recess-dark),
			inset 0 1px 1px var(--recess-deep),
			inset 0 -1px 0 var(--recess-light),
			0 1px 0 var(--lift-light);
		color: var(--ink-print);
		font-size: 0.875rem;
	}
	.well::placeholder {
		color: color-mix(in srgb, var(--muted-foreground) 85%, transparent);
	}
	.well--select,
	.well--affix {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.5rem;
		padding-right: 0.3rem;
		text-align: left;
		cursor: pointer;
	}
	.well--affix input {
		flex: 1;
		background: none;
		font-family: var(--font-mono, monospace);
		letter-spacing: 0.1em;
	}

	/*
	 * ── Rocker switch ────────────────────────────────────────────────────
	 * An illuminated rocker in a bezel: the raised half catches the light,
	 * the pressed half falls away into shadow. On, the translucent rocker
	 * glows from within.
	 */
	.switches {
		display: grid;
		gap: 1rem;
		max-width: 24rem;
	}
	.switch-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 1rem;
	}
	.rocker {
		position: relative;
		width: 3.4rem;
		height: 1.85rem;
		padding: 3px;
		border-radius: 7px;
		background:
			var(--tex-grain) 0 0 / 96px,
			linear-gradient(180deg, color-mix(in srgb, var(--bk-wall) 70%, black), var(--bk-wall));
		background-blend-mode: soft-light, normal;
		box-shadow:
			inset 0 1px 0 rgba(255, 255, 255, 0.18),
			0 1px 0 var(--lift-light),
			0 2px 3px var(--cast),
			0 0 0 1px var(--bk-edge);
		cursor: pointer;
	}
	.rocker-face {
		display: grid;
		grid-template-columns: 1fr 1fr;
		height: 100%;
		border-radius: 4px;
		/* Off: the O half (left) is pressed in, the I half raised. */
		background:
			var(--tex-grain) 0 0 / 96px,
			linear-gradient(
				90deg,
				color-mix(in srgb, var(--bk-low) 75%, black) 0%,
				var(--bk-low) 46%,
				color-mix(in srgb, var(--bk-wall) 80%, black) 50%,
				var(--bk-top) 53%,
				var(--bk) 80%,
				var(--bk-low) 100%
			);
		background-blend-mode: overlay, normal;
		box-shadow:
			inset 0 1px 0 rgba(255, 255, 255, 0.35),
			inset 0 -1px 1px rgba(0, 0, 0, 0.3);
		color: var(--ink-print);
		font: 700 0.625rem/1 var(--font-mono, monospace);
	}
	.rocker-mark {
		display: grid;
		place-items: center;
		opacity: 0.55;
		text-shadow: 0 1px 0 var(--emboss);
	}
	.rocker[data-state='on'] .rocker-face {
		/* On: the I half (right) is pressed in, and the rocker glows. */
		background:
			var(--tex-grain) 0 0 / 96px,
			radial-gradient(80% 120% at 72% 50%, color-mix(in srgb, var(--lamp) 40%, white), transparent 70%),
			linear-gradient(
				90deg,
				color-mix(in srgb, var(--lamp) 70%, white) 0%,
				var(--lamp) 45%,
				color-mix(in srgb, var(--lamp) 55%, black) 50%,
				color-mix(in srgb, var(--lamp) 80%, black) 53%,
				var(--lamp) 100%
			);
		background-blend-mode: soft-light, screen, normal;
		box-shadow:
			inset 0 1px 0 rgba(255, 255, 255, 0.45),
			inset 0 -1px 1px rgba(0, 0, 0, 0.3),
			0 0 8px 1px color-mix(in srgb, var(--lamp) 45%, transparent);
		color: var(--primary-foreground);
	}
	.rocker[data-state='on'] .rocker-mark {
		opacity: 0.9;
		text-shadow: 0 0 4px rgba(255, 255, 255, 0.7);
	}

	/*
	 * ── Knob ─────────────────────────────────────────────────────────────
	 * A knurled bakelite skirt, a spun-nickel cap and an engraved pointer,
	 * over a scale printed 0 to 10. Only the pointer turns: the light on the
	 * metal stays where the lamp is.
	 */
	.knobs {
		display: flex;
		gap: 1rem;
	}
	.knob-block {
		display: grid;
		justify-items: center;
		gap: 0.25rem;
	}
	.knob-area {
		position: relative;
		width: 6.5rem;
		height: 6.5rem;
	}
	.knob-number {
		position: absolute;
		translate: -50% -50%;
		color: var(--ink-print);
		font: 600 0.5625rem/1 var(--font-mono, monospace);
		opacity: 0.7;
		text-shadow: 0 1px 0 var(--emboss);
	}
	.knob {
		position: absolute;
		inset: 1.15rem;
		border-radius: 50%;
		box-shadow:
			-3px -3px 7px var(--lift-light),
			4px 6px 10px -2px var(--cast),
			0 2px 3px var(--contact);
		cursor: grab;
		touch-action: none;
	}
	.knob:focus-visible {
		outline: 2px solid var(--ring);
		outline-offset: 4px;
	}
	.knob-skirt {
		position: absolute;
		inset: 0;
		border-radius: 50%;
		background:
			linear-gradient(135deg, rgba(255, 255, 255, 0.35), transparent 45%, rgba(0, 0, 0, 0.35)),
			repeating-conic-gradient(from 0deg, var(--bk-top) 0 3deg, var(--bk-wall) 3deg 6deg),
			var(--bk);
		background-blend-mode: soft-light, normal, normal;
		box-shadow: inset 0 0 0 1px var(--bk-edge);
	}
	.knob-cap {
		position: absolute;
		inset: 17%;
		border-radius: 50%;
		background:
			var(--tex-spun) center / cover,
			conic-gradient(from 210deg, var(--metal-hi), var(--metal-mid) 13%, var(--metal-hi) 25%, var(--metal-lo) 40%, var(--metal-hi) 55%, var(--metal-mid) 68%, var(--metal-lo) 82%, var(--metal-hi));
		background-blend-mode: overlay, normal;
		box-shadow:
			0 0 0 1.5px var(--bk-wall),
			0 1px 3px 1.5px rgba(0, 0, 0, 0.35),
			inset 0 1px 1px rgba(255, 255, 255, 0.7),
			inset 0 -1px 2px rgba(0, 0, 0, 0.35);
	}
	/* The engraved line on the cap; it turns about the knob's centre, at its foot. */
	.knob-pointer {
		position: absolute;
		top: 19%;
		left: calc(50% - 1.25px);
		width: 2.5px;
		height: 31%;
		border-radius: 2px;
		background: var(--ink-print);
		box-shadow: 0.5px 0.5px 0 rgba(255, 255, 255, 0.5);
		transform-origin: 50% 100%;
		rotate: var(--angle);
	}

	/*
	 * ── Fader ────────────────────────────────────────────────────────────
	 * A slot cut through the panel, lit inside up to the value, and a
	 * moulded cap riding in it with grip ridges and a white index line.
	 */
	.faders {
		display: grid;
		gap: 1.5rem;
	}
	.fader-block {
		display: grid;
		gap: 0.75rem;
		width: 16rem;
	}
	.fader {
		--fill: 50%;
		appearance: none;
		width: 100%;
		height: 1.9rem;
		background: none;
		cursor: pointer;
	}
	.fader::-webkit-slider-runnable-track {
		height: 7px;
		border-radius: 4px;
		background:
			linear-gradient(90deg, color-mix(in srgb, var(--lamp) 70%, white) 0 var(--fill), transparent var(--fill)),
			#14110e;
		box-shadow:
			inset 0 2px 2px rgba(0, 0, 0, 0.6),
			0 1px 0 var(--lift-light),
			0 0 0 1px var(--bk-edge);
	}
	.fader::-webkit-slider-thumb {
		appearance: none;
		width: 16px;
		height: 30px;
		margin-top: -12px;
		border-radius: 3px;
		background:
			linear-gradient(90deg, transparent 7px, white 7px 9px, transparent 9px),
			repeating-linear-gradient(180deg, rgba(255, 255, 255, 0.35) 0 1px, transparent 1px 3px, rgba(0, 0, 0, 0.22) 3px 4px),
			var(--tex-grain) 0 0 / 96px,
			linear-gradient(90deg, var(--bk-low), var(--bk-top) 35%, var(--bk) 65%, var(--bk-low));
		background-blend-mode: normal, normal, overlay, normal;
		box-shadow:
			inset 0 1px 0 rgba(255, 255, 255, 0.6),
			0 0 0 1px var(--bk-edge),
			0 3px 0 var(--bk-wall),
			2px 5px 6px var(--cast);
	}
	.eq {
		display: flex;
		gap: 1.4rem;
	}
	.eq-band {
		display: grid;
		justify-items: center;
		gap: 0.6rem;
	}
	.fader--vertical {
		width: 1.9rem;
		height: 8rem;
		writing-mode: vertical-lr;
		direction: rtl;
	}
	.fader--vertical::-webkit-slider-runnable-track {
		width: 7px;
		height: auto;
		background:
			linear-gradient(0deg, color-mix(in srgb, var(--lamp) 70%, white) 0 var(--fill), transparent var(--fill)),
			#14110e;
	}
	.fader--vertical::-webkit-slider-thumb {
		width: 30px;
		height: 16px;
		margin-top: 0;
		margin-left: -12px;
		background:
			linear-gradient(180deg, transparent 7px, white 7px 9px, transparent 9px),
			repeating-linear-gradient(90deg, rgba(255, 255, 255, 0.35) 0 1px, transparent 1px 3px, rgba(0, 0, 0, 0.22) 3px 4px),
			var(--tex-grain) 0 0 / 96px,
			linear-gradient(180deg, var(--bk-top), var(--bk) 55%, var(--bk-low));
		background-blend-mode: normal, normal, overlay, normal;
	}

	/*
	 * ── Meter ────────────────────────────────────────────────────────────
	 * LEDs behind a smoked glass window: each a lens that is dark tinted
	 * plastic until lit, then bright with a hot centre and a bloom.
	 */
	.meters {
		display: grid;
		gap: 1rem;
		max-width: 36rem;
	}
	.meter-row {
		display: grid;
		grid-template-columns: 13rem 1fr;
		align-items: center;
		gap: 1rem;
	}
	.meter-window {
		position: relative;
		display: grid;
		grid-template-columns: repeat(20, 1fr);
		gap: 3px;
		padding: 5px 6px;
		border-radius: 6px;
		background: #100e0c;
		box-shadow:
			inset 0 2px 3px rgba(0, 0, 0, 0.8),
			inset 0 -1px 0 rgba(255, 255, 255, 0.08),
			0 1px 0 var(--lift-light),
			0 0 0 1px var(--bk-edge);
	}
	/* The glass over the LEDs: a soft reflection across its upper half. */
	.meter-window::after {
		content: '';
		position: absolute;
		inset: 1px;
		border-radius: 5px;
		background: linear-gradient(180deg, rgba(255, 255, 255, 0.1), rgba(255, 255, 255, 0.02) 50%, transparent 52%);
		pointer-events: none;
	}
	.led {
		--led: #49b077;
		height: 7px;
		border-radius: 1.5px;
		background:
			linear-gradient(180deg, rgba(255, 255, 255, 0.12), transparent 60%),
			color-mix(in srgb, var(--led) 22%, #0d0b09);
		box-shadow: inset 0 0 0 0.5px rgba(255, 255, 255, 0.06);
	}
	.led[data-zone='accent'] {
		--led: var(--lamp);
	}
	.led[data-zone='amber'] {
		--led: #f0a43a;
	}
	.led[data-zone='red'] {
		--led: #e5543c;
	}
	.led[data-lit='true'] {
		background:
			radial-gradient(70% 90% at 50% 40%, color-mix(in srgb, var(--led) 30%, white), transparent 75%),
			var(--led);
		box-shadow:
			0 0 4px color-mix(in srgb, var(--led) 85%, transparent),
			0 0 9px color-mix(in srgb, var(--led) 40%, transparent);
	}

	/* ── Lifted surfaces ───────────────────────────────────────────────── */
	.menu-slip {
		display: grid;
		gap: 2px;
		min-width: 13rem;
		padding: 6px;
		border-radius: 12px;
		background-color: var(--card);
		background-image: var(--paper-key, none);
		background-size: var(--paper-key-size, cover);
		background-blend-mode: var(--key-blend);
		box-shadow:
			inset 0 1px 0 var(--sheen),
			0 1px 2px var(--contact),
			6px 14px 28px -10px var(--cast),
			-3px -3px 8px var(--lift-light);
	}
	.menu-row {
		display: flex;
		align-items: center;
		gap: 0.6rem;
		min-height: 2.25rem;
		padding: 0 0.7rem;
		border-radius: 8px;
		font-size: 0.875rem;
	}
	.menu-row:hover {
		background:
			var(--tex-grain) 0 0 / 96px,
			var(--well);
		background-blend-mode: soft-light, normal;
		box-shadow:
			inset 0 1px 2px var(--recess-dark),
			inset 0 -1px 0 var(--recess-light);
	}
	.menu-row--danger {
		color: var(--error);
	}
	.menu-rule {
		margin: 4px 6px;
		border: 0;
		border-top: 1px solid var(--recess-dark);
		border-bottom: 1px solid var(--recess-light);
	}
	.dialog-plate {
		position: relative;
		display: grid;
		gap: 0.75rem;
		width: min(100%, 22rem);
		padding: 1.75rem 1.75rem 1.5rem;
		border-radius: 14px;
		background-color: var(--card);
		background-image: var(--paper-key, none);
		background-size: var(--paper-key-size, cover);
		background-blend-mode: var(--key-blend);
		box-shadow:
			inset 0 1px 0 var(--sheen),
			0 3px 6px var(--contact),
			10px 22px 40px -14px var(--cast),
			-4px -4px 10px var(--lift-light);
	}
	/* A slotted nickel screw head in its countersink. */
	.screw {
		position: absolute;
		width: 10px;
		height: 10px;
		border-radius: 50%;
		background:
			linear-gradient(var(--screw-turn, 30deg), transparent 42%, rgba(0, 0, 0, 0.55) 43% 57%, transparent 58%),
			radial-gradient(circle at 35% 30%, rgba(255, 255, 255, 0.75) 0 12%, transparent 40%),
			var(--tex-brushed) 0 0 / 80px 10px,
			conic-gradient(from 215deg, var(--metal-hi), var(--metal-mid) 25%, var(--metal-lo) 50%, var(--metal-hi) 75%, var(--metal-mid));
		background-blend-mode: normal, normal, overlay, normal;
		box-shadow:
			0 0 0 2px color-mix(in srgb, var(--card) 80%, black),
			0 0 0 2.5px var(--recess-light),
			inset 0 -1px 1px rgba(0, 0, 0, 0.4),
			1px 1px 2px var(--contact);
	}
	.screw--tl {
		--screw-turn: 35deg;
		top: 10px;
		left: 10px;
	}
	.screw--tr {
		--screw-turn: 105deg;
		top: 10px;
		right: 10px;
	}
	.screw--bl {
		--screw-turn: 70deg;
		bottom: 10px;
		left: 10px;
	}
	.screw--br {
		--screw-turn: 150deg;
		right: 10px;
		bottom: 10px;
	}
	.dialog-title {
		font-family: var(--font-serif, serif);
		font-size: 1.25rem;
		font-weight: 600;
	}
	.dialog-text {
		font-size: 0.875rem;
		color: var(--muted-foreground);
	}
	/*
	 * Label-maker tape: letters pressed up out of black plastic (lit on their
	 * top edges, shadowed below), a faint sheen along the strip, its ends cut.
	 */
	.dymo {
		align-self: flex-start;
		padding: 0.35rem 0.7rem 0.3rem;
		background:
			linear-gradient(180deg, rgba(255, 255, 255, 0.16), transparent 35%, transparent 70%, rgba(0, 0, 0, 0.3)),
			var(--tex-grain) 0 0 / 96px,
			#1c1a18;
		background-blend-mode: normal, overlay, normal;
		clip-path: polygon(3px 0, 100% 0, calc(100% - 3px) 100%, 0 100%);
		filter: drop-shadow(1px 2px 1.5px rgba(0, 0, 0, 0.35));
		color: #f4f1ea;
		font: 700 0.6875rem/1 var(--font-mono, monospace);
		letter-spacing: 0.14em;
		text-transform: uppercase;
		text-shadow:
			0 -1px 0 rgba(255, 255, 255, 0.35),
			0 1px 1px rgba(0, 0, 0, 0.9);
		rotate: -1.5deg;
	}

	/* Phones: each label above its control, one column. */
	@media (max-width: 640px) {
		.field-row,
		.meter-row {
			grid-template-columns: 1fr;
			gap: 0.4rem;
		}
	}
</style>
