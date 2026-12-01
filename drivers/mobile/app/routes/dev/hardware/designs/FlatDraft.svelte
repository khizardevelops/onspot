<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	import { BarChart3, ChevronDown, Eye, History, Info, Mic, Moon, Plus, Settings2 } from '@lucide/svelte';

	/*
	 * Design A, the first draft: flat gradient caps with soft dual shadows.
	 * Kept for comparison (the maintainer: "looks like adobe flash player").
	 */

	let latchedChannel = $state('learning');
	let source = $state('cloud');
	let reminders = $state(true);
	let partOfSpeech = $state(false);
	let scale = $state(100);
	let eq = $state({ bass: 40, mid: 55, treble: 70 });
	let knobs = $state({ bass: 35, mid: 60, treble: 75 });
	let currentPage = $state('settings');

	const CHANNELS = [
		{ id: 'learning', label: 'Learning' },
		{ id: 'usage', label: 'Usage' },
		{ id: 'data', label: 'Data' }
	];
	const NAV = [
		{ id: 'new', label: 'New session', icon: Plus },
		{ id: 'practice', label: 'Practice', icon: Mic },
		{ id: 'history', label: 'History', icon: History },
		{ id: 'insights', label: 'Insights', icon: BarChart3 },
		{ id: 'settings', label: 'Settings', icon: Settings2 },
		{ id: 'about', label: 'About', icon: Info },
		{ id: 'theme', label: 'Dark appearance', icon: Moon }
	];

	/** A knob turns through 270°, from 7 o'clock to 5 o'clock, as an amp's does. */
	const KNOB_SWEEP_DEG = 270;
	function knobAngle(value: number): number {
		return -KNOB_SWEEP_DEG / 2 + (value / 100) * KNOB_SWEEP_DEG;
	}

	/** Drag a knob up or down to turn it (as amp-sim plugins do); the arrow keys step it. */
	function turnKnob(name: keyof typeof knobs, event: PointerEvent): void {
		const target = event.currentTarget as HTMLElement;
		target.setPointerCapture(event.pointerId);
		const startY = event.clientY;
		const startValue = knobs[name];
		const move = (moveEvent: PointerEvent) => {
			knobs[name] = Math.max(0, Math.min(100, Math.round(startValue + (startY - moveEvent.clientY) * 0.6)));
		};
		const stop = () => {
			target.removeEventListener('pointermove', move);
			target.removeEventListener('pointerup', stop);
		};
		target.addEventListener('pointermove', move);
		target.addEventListener('pointerup', stop);
	}

	function stepKnob(name: keyof typeof knobs, event: KeyboardEvent): void {
		const step = event.key === 'ArrowUp' || event.key === 'ArrowRight' ? 5 : event.key === 'ArrowDown' || event.key === 'ArrowLeft' ? -5 : 0;
		if (!step) return;
		event.preventDefault();
		knobs[name] = Math.max(0, Math.min(100, knobs[name] + step));
	}

	/** The LED meter: 20 segments, the last few amber then red, like a level meter. */
	const METER_SEGMENTS = 20;
	const usage = 72;
</script>

<div class="specimen">
			<div class="panel">
				<span class="screw screw--tl" aria-hidden="true"></span>
				<span class="screw screw--tr" aria-hidden="true"></span>
				<span class="screw screw--bl" aria-hidden="true"></span>
				<span class="screw screw--br" aria-hidden="true"></span>

				<section>
					<h2 class="legend">Navigation keys</h2>
					<p class="note">Round caps seated in a recessed collar, like footswitches. The current page stays latched in, its lamp lit.</p>
					<div class="row custom-selection">
						{#each NAV as key (key.id)}
							<button
								class="hw-round"
								aria-label={key.label}
								title={key.label}
								data-state={currentPage === key.id ? 'on' : 'off'}
								onclick={() => (currentPage = key.id)}
							>
								<span class="hw-round-cap"><key.icon size={17} /></span>
							</button>
						{/each}
					</div>
				</section>

				<section>
					<h2 class="legend">Push keys</h2>
					<p class="note">Domed caps that travel when pressed. Press and hold one.</p>
					<div class="row">
						<button class="hw-key">Test connection</button>
						<button class="hw-key" data-variant="primary">Save changes</button>
						<button class="hw-key" data-variant="destructive">Delete session</button>
						<button class="hw-key" disabled>Download</button>
						<button class="hw-text">Hide changes</button>
						<button class="hw-text">Whole text</button>
					</div>
				</section>

				<section>
					<h2 class="legend">Channel selector</h2>
					<p class="note">Settings tabs and the Local / Cloud choice: a bank of latching buttons in a tray. One stays down, lamp lit.</p>
					<div class="row">
						<div class="hw-tray custom-selection" role="tablist" aria-label="Settings">
							{#each CHANNELS as channel (channel.id)}
								<button
									class="hw-channel"
									role="tab"
									aria-selected={latchedChannel === channel.id}
									data-state={latchedChannel === channel.id ? 'on' : 'off'}
									onclick={() => (latchedChannel = channel.id)}
								>
									<span class="hw-lamp" aria-hidden="true"></span>
									{channel.label}
								</button>
							{/each}
						</div>
						<div class="hw-tray hw-tray--small custom-selection" role="radiogroup" aria-label="Speech-to-text">
							{#each ['local', 'cloud'] as option (option)}
								<button
									class="hw-channel"
									role="radio"
									aria-checked={source === option}
									data-state={source === option ? 'on' : 'off'}
									onclick={() => (source = option)}
								>
									<span class="hw-lamp" aria-hidden="true"></span>
									{option === 'local' ? 'Local' : 'Cloud'}
								</button>
							{/each}
						</div>
					</div>
				</section>

				<section>
					<h2 class="legend">Fields</h2>
					<p class="note">Recessed wells. A select is a display window with a small cap to open it.</p>
					<div class="fields">
						<label class="field-row">
							<span class="field-label">Session name</span>
							<input class="hw-well" placeholder="Job interview practice" />
						</label>
						<div class="field-row">
							<span class="field-label">Studying</span>
							<button class="hw-select">
								<span class="hw-select-value">French (Français)</span>
								<span class="hw-select-cap" aria-hidden="true"><ChevronDown size={15} /></span>
							</button>
						</div>
						<label class="field-row">
							<span class="field-label">Groq key</span>
							<span class="hw-well hw-well--affix">
								<input type="password" value="gsk_example_key" aria-label="Groq key" />
								<button class="hw-mini" aria-label="Show the key"><Eye size={15} /></button>
							</span>
						</label>
					</div>
				</section>

				<section>
					<h2 class="legend">Switches</h2>
					<p class="note">A slide switch in a slot, with a pilot lamp that lights while it is on.</p>
					<div class="switches">
						{#each [{ label: 'Daily reminder', get: () => reminders, set: (v: boolean) => (reminders = v) }, { label: 'Show part of speech', get: () => partOfSpeech, set: (v: boolean) => (partOfSpeech = v) }] as item (item.label)}
							<div class="switch-row">
								<span>{item.label}</span>
								<span class="hw-lamp" data-state={item.get() ? 'on' : 'off'} aria-hidden="true"></span>
								<button
									class="hw-switch"
									role="switch"
									aria-checked={item.get()}
									aria-label={item.label}
									data-state={item.get() ? 'on' : 'off'}
									onclick={() => item.set(!item.get())}
								>
									<span class="hw-switch-knob"></span>
								</button>
							</div>
						{/each}
					</div>
				</section>

				<section>
					<h2 class="legend">Faders and knobs</h2>
					<p class="note">Interface scale as a fader; the voice equaliser as faders or as amp knobs (drag up/down or use the arrow keys).</p>
					<div class="row row--top">
						<label class="fader-block">
							<span class="field-label">Interface scale <span class="readout">{scale}%</span></span>
							<input class="hw-fader" type="range" min="80" max="150" step="5" bind:value={scale} style:--fill="{((scale - 80) / 70) * 100}%" />
						</label>

						<div class="eq" aria-label="Equaliser as faders">
							{#each Object.keys(eq) as band (band)}
								<label class="eq-band">
									<input
										class="hw-fader hw-fader--vertical"
										type="range"
										min="0"
										max="100"
										bind:value={eq[band as keyof typeof eq]}
										style:--fill="{eq[band as keyof typeof eq]}%"
										aria-label={band}
									/>
									<span class="engraved">{band}</span>
								</label>
							{/each}
						</div>

						<div class="knobs" aria-label="Equaliser as knobs">
							{#each Object.keys(knobs) as band (band)}
								{@const name = band as keyof typeof knobs}
								<div class="knob-block">
									<div
										class="hw-knob"
										role="slider"
										tabindex="0"
										aria-label={band}
										aria-valuemin={0}
										aria-valuemax={100}
										aria-valuenow={knobs[name]}
										style:--angle="{knobAngle(knobs[name])}deg"
										onpointerdown={(event) => turnKnob(name, event)}
										onkeydown={(event) => stepKnob(name, event)}
									>
										<span class="hw-knob-scale" aria-hidden="true"></span>
										<span class="hw-knob-body" aria-hidden="true"><span class="hw-knob-pointer"></span></span>
									</div>
									<span class="engraved">{band}</span>
								</div>
							{/each}
						</div>
					</div>
				</section>

				<section>
					<h2 class="legend">Meters</h2>
					<p class="note">Progress and usage as an LED ladder in a slot; the last segments warm to amber and red.</p>
					<div class="meters">
						<div class="meter-row">
							<span class="field-label">Downloading Whisper small</span>
							<div class="hw-meter" role="progressbar" aria-valuenow={46} aria-valuemin={0} aria-valuemax={100} style:--value="46%">
								<span class="hw-meter-fill"></span>
							</div>
						</div>
						<div class="meter-row">
							<span class="field-label">Groq speech this hour</span>
							<div class="hw-meter hw-meter--level" role="meter" aria-valuenow={usage} aria-valuemin={0} aria-valuemax={100} style:--value="{usage}%">
								{#each Array.from({ length: METER_SEGMENTS }, (_, i) => i) as segment (segment)}
									<span class="hw-led" data-lit={(segment + 0.5) / METER_SEGMENTS <= usage / 100} data-zone={segment >= 17 ? 'red' : segment >= 14 ? 'amber' : 'green'}></span>
								{/each}
							</div>
						</div>
					</div>
				</section>

				<section>
					<h2 class="legend">Lifted surfaces</h2>
					<p class="note">A menu and a dialog: sheets of card lifted off the panel; a tooltip as a strip of label-maker tape.</p>
					<div class="row row--top">
						<div class="hw-menu" role="menu" aria-label="Session actions">
							<div class="hw-menu-row" role="menuitem">Rename session</div>
							<div class="hw-menu-row" role="menuitemradio" aria-checked="true"><span class="hw-lamp" data-state="on" aria-hidden="true"></span>Exam</div>
							<div class="hw-menu-row" role="menuitemradio" aria-checked="false"><span class="hw-lamp" aria-hidden="true"></span>Casual</div>
							<hr class="hw-menu-rule" />
							<div class="hw-menu-row hw-menu-row--danger" role="menuitem">Delete session</div>
						</div>
						<div class="hw-dialog" role="dialog" aria-label="Delete this session?">
							<span class="screw screw--tl" aria-hidden="true"></span>
							<span class="screw screw--tr" aria-hidden="true"></span>
							<span class="screw screw--bl" aria-hidden="true"></span>
							<span class="screw screw--br" aria-hidden="true"></span>
							<h3 class="dialog-title">Delete this session?</h3>
							<p class="dialog-text">Its takes, recordings and feedback go. This cannot be undone.</p>
							<div class="row row--end">
								<button class="hw-key">Keep session</button>
								<button class="hw-key" data-variant="destructive">Delete</button>
							</div>
						</div>
						<span class="hw-dymo" role="tooltip">More attempt actions</span>
					</div>
				</section>
			</div>
</div>

<style>
	/*
	 * ── Hardware tokens ──────────────────────────────────────────────────
	 * Light: bone-white bakelite caps on paper, lit from the top left.
	 * Dark: brown-black bakelite on a dark panel; lamps glow more.
	 */
	.specimen {
		--hw-cap-top: #fffdf8;
		--hw-cap: #f4eee3;
		--hw-cap-bottom: #e2dacb;
		--hw-cap-edge: rgba(98, 78, 48, 0.24);
		--hw-cap-gloss: rgba(255, 255, 255, 0.9);
		--hw-raise-light: rgba(255, 255, 255, 0.95);
		--hw-raise-dark: rgba(105, 86, 55, 0.38);
		--hw-contact: rgba(70, 55, 30, 0.22);
		--hw-well: #e6dfd1;
		--hw-sink-dark: rgba(105, 86, 55, 0.34);
		--hw-sink-light: rgba(255, 255, 255, 0.9);
		--hw-ink-emboss: rgba(255, 255, 255, 0.7);
		--hw-lamp-off-core: #6b6157;
		--hw-lamp-off-rim: #3a332c;
		--hw-lamp: var(--primary);
		--hw-screw: #cfc6b5;

	}
	:global([data-theme='dark']) .specimen {
		--hw-cap-top: #463f37;
		--hw-cap: #37312a;
		--hw-cap-bottom: #27231e;
		--hw-cap-edge: rgba(0, 0, 0, 0.65);
		--hw-cap-gloss: rgba(255, 238, 210, 0.14);
		--hw-raise-light: rgba(255, 238, 210, 0.07);
		--hw-raise-dark: rgba(0, 0, 0, 0.75);
		--hw-contact: rgba(0, 0, 0, 0.6);
		--hw-well: #1a1815;
		--hw-sink-dark: rgba(0, 0, 0, 0.8);
		--hw-sink-light: rgba(255, 238, 210, 0.06);
		--hw-ink-emboss: rgba(0, 0, 0, 0.6);
		--hw-lamp-off-core: #3b352f;
		--hw-lamp-off-rim: #141210;
		--hw-screw: #6d6457;
	}

	/* ── The panel: a sheet of card screwed to the desk ─────────────────── */
	.panel {
		position: relative;
		display: grid;
		gap: 2.25rem;
		max-width: 60rem;
		margin-inline: auto;
		padding: 2.5rem clamp(1.25rem, 4vw, 3rem);
		border-radius: 14px;
		background-color: var(--card);
		background-image: var(--paper-key, none);
		background-size: var(--paper-key-size, cover);
		background-blend-mode: var(--key-blend);
		box-shadow:
			inset 0 1px 0 var(--hw-cap-gloss),
			-6px -6px 14px var(--hw-raise-light),
			8px 10px 22px -6px var(--hw-raise-dark);
	}
	.screw {
		position: absolute;
		width: 11px;
		height: 11px;
		border-radius: 50%;
		background:
			linear-gradient(45deg, transparent 44%, rgba(0, 0, 0, 0.45) 45% 55%, transparent 56%),
			radial-gradient(circle at 35% 30%, rgba(255, 255, 255, 0.7), var(--hw-screw) 55%, color-mix(in srgb, var(--hw-screw) 60%, black));
		box-shadow: inset 0 0 0 1px rgba(0, 0, 0, 0.25), 0 1px 1px rgba(255, 255, 255, 0.5);
	}
	.screw--tl { top: 12px; left: 12px; }
	.screw--tr { top: 12px; right: 12px; transform: rotate(70deg); }
	.screw--bl { bottom: 12px; left: 12px; transform: rotate(20deg); }
	.screw--br { bottom: 12px; right: 12px; transform: rotate(110deg); }

	.panel > section {
		min-width: 0;
	}
	.panel input {
		min-width: 0;
		width: 100%;
	}

	.legend {
		margin-bottom: 0.25rem;
		font: 600 0.6875rem/1rem var(--font-mono, monospace);
		letter-spacing: 0.14em;
		text-transform: uppercase;
		color: var(--muted-foreground);
		text-shadow: 0 1px 0 var(--hw-ink-emboss);
	}
	.note {
		margin-bottom: 1rem;
		max-width: 42rem;
		font-size: 0.8125rem;
		color: var(--muted-foreground);
	}
	.row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.9rem;
	}
	.row--top {
		align-items: flex-start;
		gap: 2.5rem;
	}
	.row--end {
		justify-content: flex-end;
	}
	.engraved,
	.field-label {
		font-size: 0.8125rem;
		color: var(--foreground);
		text-shadow: 0 1px 0 var(--hw-ink-emboss);
	}
	.engraved {
		font: 600 0.625rem/1 var(--font-mono, monospace);
		letter-spacing: 0.14em;
		text-transform: uppercase;
		color: var(--muted-foreground);
	}
	.readout {
		margin-left: 0.4rem;
		font: 500 0.75rem var(--font-mono, monospace);
		color: var(--muted-foreground);
	}

	/* ── Push key: a domed cap that travels ─────────────────────────────── */
	.hw-key {
		--cap-top: var(--hw-cap-top);
		--cap: var(--hw-cap);
		--cap-bottom: var(--hw-cap-bottom);
		--cap-edge: var(--hw-cap-edge);
		--cap-ink: var(--foreground);
		--cap-emboss: var(--hw-ink-emboss);

		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 0.4rem;
		min-height: 2.375rem;
		padding: 0 1.05rem;
		border: 1px solid var(--cap-edge);
		border-radius: 11px;
		background: linear-gradient(180deg, var(--cap-top) 0%, var(--cap) 52%, var(--cap-bottom) 100%);
		box-shadow:
			inset 0 1px 0 var(--hw-cap-gloss),
			inset 0 -2px 3px rgba(60, 45, 25, 0.08),
			-3px -3px 7px var(--hw-raise-light),
			3px 4px 9px -2px var(--hw-raise-dark),
			0 1px 1px var(--hw-contact);
		color: var(--cap-ink);
		font-size: 0.875rem;
		font-weight: 500;
		text-shadow: 0 1px 0 var(--cap-emboss);
		cursor: pointer;
		transition:
			transform var(--motion-press) var(--motion-ease-out),
			box-shadow var(--motion-press) var(--motion-ease-out);
	}
	@media (hover: hover) {
		.hw-key:hover:not(:disabled) {
			--cap-top: color-mix(in srgb, var(--hw-cap-top) 80%, white);
			--cap: color-mix(in srgb, var(--hw-cap) 88%, white);
		}
	}
	.hw-key:active:not(:disabled) {
		transform: translateY(1.5px);
		background: linear-gradient(180deg, var(--cap-bottom) 0%, var(--cap) 55%, var(--cap-top) 100%);
		box-shadow:
			inset 2px 2px 5px var(--hw-sink-dark),
			inset -2px -2px 4px var(--hw-sink-light),
			0 0 0 transparent;
	}
	.hw-key[data-variant='primary'] {
		--cap-top: color-mix(in srgb, var(--primary) 62%, white);
		--cap: var(--primary);
		--cap-bottom: color-mix(in srgb, var(--primary) 72%, black);
		--cap-edge: color-mix(in srgb, var(--primary) 60%, black);
		--cap-ink: var(--primary-foreground);
		--cap-emboss: rgba(0, 0, 0, 0.25);
	}
	.hw-key[data-variant='destructive'] {
		--cap-top: color-mix(in srgb, var(--error) 60%, white);
		--cap: var(--error);
		--cap-bottom: color-mix(in srgb, var(--error) 70%, black);
		--cap-edge: color-mix(in srgb, var(--error) 60%, black);
		--cap-ink: #fff8f4;
		--cap-emboss: rgba(0, 0, 0, 0.25);
	}
	.hw-key:disabled {
		cursor: not-allowed;
		opacity: 0.55;
		box-shadow:
			inset 0 1px 0 var(--hw-cap-gloss),
			0 1px 1px var(--hw-contact);
	}

	/* Silk-screened panel text: ink with an embossed edge, a lamp-coloured underline on hover. */
	.hw-text {
		padding: 0.25rem 0.15rem;
		color: var(--foreground);
		font-size: 0.875rem;
		font-weight: 500;
		text-decoration: underline;
		text-decoration-color: color-mix(in srgb, var(--foreground) 30%, transparent);
		text-underline-offset: 4px;
		text-shadow: 0 1px 0 var(--hw-ink-emboss);
		cursor: pointer;
	}
	@media (hover: hover) {
		.hw-text:hover {
			text-decoration-color: var(--primary);
		}
	}

	/* ── Round key: a footswitch cap seated in a recessed collar ────────── */
	.hw-round {
		display: grid;
		place-items: center;
		width: 2.75rem;
		height: 2.75rem;
		border-radius: 50%;
		background: var(--hw-well);
		box-shadow:
			inset 1px 1px 3px var(--hw-sink-dark),
			inset -1px -1px 2px var(--hw-sink-light);
		cursor: pointer;
	}
	.hw-round-cap {
		position: relative;
		display: grid;
		place-items: center;
		width: 2.125rem;
		height: 2.125rem;
		border-radius: 50%;
		border: 1px solid var(--hw-cap-edge);
		background: radial-gradient(circle at 38% 30%, var(--hw-cap-top) 0%, var(--hw-cap) 55%, var(--hw-cap-bottom) 100%);
		box-shadow:
			inset 0 1px 0 var(--hw-cap-gloss),
			2px 3px 5px -1px var(--hw-raise-dark),
			-1px -1px 3px var(--hw-raise-light);
		color: var(--foreground);
		transition:
			transform var(--motion-press) var(--motion-ease-out),
			box-shadow var(--motion-press) var(--motion-ease-out);
	}
	/* The lamp: a dot in the collar's rim, at twelve o'clock. */
	.hw-round {
		position: relative;
	}
	.hw-round::after {
		content: '';
		position: absolute;
		top: -7px;
		left: 50%;
		width: 5px;
		height: 5px;
		translate: -50% 0;
		border-radius: 50%;
		background: radial-gradient(circle at 35% 30%, var(--hw-lamp-off-core), var(--hw-lamp-off-rim));
		box-shadow: 0 1px 0 var(--hw-sink-light);
	}
	.hw-round[data-state='on']::after,
	.hw-lamp[data-state='on'],
	[data-state='on'] > .hw-lamp,
	[aria-checked='true'] > .hw-lamp {
		background: radial-gradient(circle at 38% 32%, white 0 12%, color-mix(in srgb, var(--hw-lamp) 45%, white) 32%, var(--hw-lamp) 72%);
		box-shadow:
			0 0 3px 1px color-mix(in srgb, var(--hw-lamp) 75%, transparent),
			0 0 10px 2px color-mix(in srgb, var(--hw-lamp) 35%, transparent);
	}
	.hw-round:active .hw-round-cap,
	.hw-round[data-state='on'] .hw-round-cap {
		transform: translateY(1px) scale(0.97);
		background: radial-gradient(circle at 50% 70%, var(--hw-cap-top) 0%, var(--hw-cap) 55%, var(--hw-cap-bottom) 100%);
		box-shadow:
			inset 1px 2px 4px var(--hw-sink-dark),
			inset -1px -1px 3px var(--hw-sink-light);
	}
	.hw-round[data-state='on'] .hw-round-cap {
		color: var(--primary);
	}

	/* ── Lamp ──────────────────────────────────────────────────────────── */
	.hw-lamp {
		flex: none;
		display: inline-block;
		width: 7px;
		height: 7px;
		border-radius: 50%;
		background: radial-gradient(circle at 35% 30%, var(--hw-lamp-off-core), var(--hw-lamp-off-rim));
		box-shadow:
			inset 0 0 0 1px rgba(0, 0, 0, 0.3),
			0 1px 0 var(--hw-sink-light);
	}

	/* ── Channel selector: latching buttons in a tray ───────────────────── */
	.hw-tray {
		display: inline-flex;
		gap: 4px;
		padding: 5px;
		border-radius: 14px;
		background: var(--hw-well);
		box-shadow:
			inset 2px 2px 5px var(--hw-sink-dark),
			inset -2px -2px 4px var(--hw-sink-light);
	}
	.hw-channel {
		display: inline-flex;
		align-items: center;
		gap: 0.5rem;
		min-height: 2.25rem;
		padding: 0 1rem 0 0.8rem;
		border: 1px solid var(--hw-cap-edge);
		border-radius: 10px;
		background: linear-gradient(180deg, var(--hw-cap-top), var(--hw-cap) 52%, var(--hw-cap-bottom));
		box-shadow:
			inset 0 1px 0 var(--hw-cap-gloss),
			2px 3px 5px -1px var(--hw-raise-dark),
			-1px -1px 2px var(--hw-raise-light);
		color: var(--muted-foreground);
		font-size: 0.875rem;
		font-weight: 500;
		text-shadow: 0 1px 0 var(--hw-ink-emboss);
		cursor: pointer;
		transition: transform var(--motion-press) var(--motion-ease-out);
	}
	.hw-channel[data-state='on'] {
		transform: translateY(1.5px);
		border-color: transparent;
		background: linear-gradient(180deg, var(--hw-cap-bottom), color-mix(in srgb, var(--hw-cap) 70%, var(--hw-cap-bottom)) 60%, var(--hw-cap));
		box-shadow:
			inset 2px 3px 5px var(--hw-sink-dark),
			inset -1px -1px 2px var(--hw-sink-light);
		color: var(--foreground);
	}

	/* ── Fields: recessed wells ────────────────────────────────────────── */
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
	.hw-well {
		min-height: 2.5rem;
		padding: 0 0.85rem;
		border: 1px solid var(--hw-cap-edge);
		border-radius: 11px;
		background: var(--hw-well);
		box-shadow:
			inset 2px 3px 5px var(--hw-sink-dark),
			inset -2px -2px 4px var(--hw-sink-light);
		color: var(--foreground);
		font-size: 0.875rem;
	}
	.hw-well::placeholder {
		color: color-mix(in srgb, var(--muted-foreground) 80%, transparent);
	}
	.hw-well--affix {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding-right: 0.35rem;
	}
	.hw-well--affix input {
		flex: 1;
		min-width: 0;
		background: none;
		font-family: var(--font-mono, monospace);
		letter-spacing: 0.1em;
	}
	.hw-mini {
		display: grid;
		place-items: center;
		width: 1.9rem;
		height: 1.9rem;
		border: 1px solid var(--hw-cap-edge);
		border-radius: 8px;
		background: linear-gradient(180deg, var(--hw-cap-top), var(--hw-cap) 52%, var(--hw-cap-bottom));
		box-shadow:
			inset 0 1px 0 var(--hw-cap-gloss),
			1px 2px 3px -1px var(--hw-raise-dark);
		color: var(--muted-foreground);
		cursor: pointer;
	}
	.hw-mini:active {
		transform: translateY(1px);
		box-shadow: inset 1px 1px 3px var(--hw-sink-dark);
	}
	.hw-select {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.5rem;
		min-height: 2.5rem;
		padding: 0 0.35rem 0 0.85rem;
		border: 1px solid var(--hw-cap-edge);
		border-radius: 11px;
		background: var(--hw-well);
		box-shadow:
			inset 2px 3px 5px var(--hw-sink-dark),
			inset -2px -2px 4px var(--hw-sink-light);
		color: var(--foreground);
		font-size: 0.875rem;
		text-align: left;
		cursor: pointer;
	}
	.hw-select-cap {
		display: grid;
		place-items: center;
		width: 1.9rem;
		height: 1.9rem;
		border: 1px solid var(--hw-cap-edge);
		border-radius: 8px;
		background: linear-gradient(180deg, var(--hw-cap-top), var(--hw-cap) 52%, var(--hw-cap-bottom));
		box-shadow:
			inset 0 1px 0 var(--hw-cap-gloss),
			1px 2px 3px -1px var(--hw-raise-dark);
		color: var(--muted-foreground);
	}
	.hw-select:active .hw-select-cap {
		transform: translateY(1px);
		box-shadow: inset 1px 1px 3px var(--hw-sink-dark);
	}

	/* ── Switch: a slide switch in a slot, beside its lamp ─────────────── */
	.switches {
		display: grid;
		gap: 0.9rem;
		max-width: 22rem;
	}
	.switch-row {
		display: grid;
		grid-template-columns: 1fr auto auto;
		align-items: center;
		gap: 0.75rem;
		font-size: 0.875rem;
		text-shadow: 0 1px 0 var(--hw-ink-emboss);
	}
	.hw-switch {
		position: relative;
		width: 2.9rem;
		height: 1.5rem;
		border-radius: 999px;
		background: var(--hw-well);
		box-shadow:
			inset 2px 2px 4px var(--hw-sink-dark),
			inset -1px -1px 3px var(--hw-sink-light);
		cursor: pointer;
	}
	.hw-switch[data-state='on'] {
		background: color-mix(in srgb, var(--primary) 18%, var(--hw-well));
	}
	.hw-switch-knob {
		position: absolute;
		top: 2px;
		left: 2px;
		width: calc(1.5rem - 4px);
		height: calc(1.5rem - 4px);
		border-radius: 50%;
		border: 1px solid var(--hw-cap-edge);
		background:
			repeating-linear-gradient(90deg, transparent 0 2px, rgba(0, 0, 0, 0.05) 2px 3px),
			radial-gradient(circle at 38% 30%, var(--hw-cap-top), var(--hw-cap) 55%, var(--hw-cap-bottom));
		box-shadow:
			inset 0 1px 0 var(--hw-cap-gloss),
			1px 2px 3px -1px var(--hw-raise-dark);
		transition: translate var(--motion-slide) var(--motion-ease-out);
	}
	.hw-switch[data-state='on'] .hw-switch-knob {
		translate: calc(2.9rem - 1.5rem) 0;
	}

	/* ── Fader: a ridged cap in a slot ─────────────────────────────────── */
	.fader-block {
		display: grid;
		gap: 0.75rem;
		width: 16rem;
	}
	.hw-fader {
		--fill: 50%;
		appearance: none;
		width: 100%;
		height: 1.75rem;
		background: none;
		cursor: pointer;
	}
	.hw-fader::-webkit-slider-runnable-track {
		height: 6px;
		border-radius: 3px;
		background:
			linear-gradient(90deg, color-mix(in srgb, var(--primary) 85%, white) 0 var(--fill), transparent var(--fill)),
			var(--hw-well);
		box-shadow:
			inset 1px 1px 3px var(--hw-sink-dark),
			inset -1px -1px 1px var(--hw-sink-light);
	}
	.hw-fader::-moz-range-track {
		height: 6px;
		border-radius: 3px;
		background: var(--hw-well);
		box-shadow: inset 1px 1px 3px var(--hw-sink-dark);
	}
	.hw-fader::-moz-range-progress {
		height: 6px;
		border-radius: 3px;
		background: color-mix(in srgb, var(--primary) 85%, white);
	}
	.hw-fader::-webkit-slider-thumb {
		appearance: none;
		width: 14px;
		height: 26px;
		margin-top: -10px;
		border: 1px solid var(--hw-cap-edge);
		border-radius: 4px;
		background:
			linear-gradient(90deg, transparent 6px, var(--foreground) 6px 7px, transparent 7px),
			repeating-linear-gradient(180deg, transparent 0 3px, rgba(0, 0, 0, 0.12) 3px 4px),
			linear-gradient(90deg, var(--hw-cap-bottom), var(--hw-cap-top) 40%, var(--hw-cap) 70%, var(--hw-cap-bottom));
		box-shadow:
			inset 0 1px 0 var(--hw-cap-gloss),
			2px 3px 5px -1px var(--hw-raise-dark);
	}
	.hw-fader::-moz-range-thumb {
		width: 14px;
		height: 26px;
		border: 1px solid var(--hw-cap-edge);
		border-radius: 4px;
		background: linear-gradient(90deg, var(--hw-cap-bottom), var(--hw-cap-top) 40%, var(--hw-cap) 70%, var(--hw-cap-bottom));
		box-shadow: 2px 3px 5px -1px var(--hw-raise-dark);
	}
	.eq {
		display: flex;
		gap: 1.25rem;
	}
	.eq-band {
		display: grid;
		justify-items: center;
		gap: 0.6rem;
	}
	.hw-fader--vertical {
		width: 1.75rem;
		height: 8rem;
		writing-mode: vertical-lr;
		direction: rtl;
	}
	.hw-fader--vertical::-webkit-slider-runnable-track {
		width: 6px;
		height: auto;
		background:
			linear-gradient(0deg, color-mix(in srgb, var(--primary) 85%, white) 0 var(--fill), transparent var(--fill)),
			var(--hw-well);
	}
	.hw-fader--vertical::-webkit-slider-thumb {
		width: 26px;
		height: 14px;
		margin-top: 0;
		margin-left: -10px;
		background:
			linear-gradient(180deg, transparent 6px, var(--foreground) 6px 7px, transparent 7px),
			repeating-linear-gradient(90deg, transparent 0 3px, rgba(0, 0, 0, 0.12) 3px 4px),
			linear-gradient(180deg, var(--hw-cap-top), var(--hw-cap) 60%, var(--hw-cap-bottom));
	}

	/* ── Knob: knurled bakelite with a pointer, over an engraved scale ──── */
	.knobs {
		display: flex;
		gap: 1.5rem;
	}
	.knob-block {
		display: grid;
		justify-items: center;
		gap: 0.6rem;
	}
	.hw-knob {
		position: relative;
		display: grid;
		place-items: center;
		width: 4.25rem;
		height: 4.25rem;
		border-radius: 50%;
		cursor: grab;
		touch-action: none;
	}
	.hw-knob-scale {
		position: absolute;
		inset: 0;
		border-radius: 50%;
		/* Eleven ticks over the 270° sweep, the 45° gap at the bottom left blank. */
		background: repeating-conic-gradient(from -135deg, var(--muted-foreground) 0 1.2deg, transparent 1.2deg 27deg);
		mask: radial-gradient(circle, transparent 0 58%, black 59% 68%, transparent 69%);
		-webkit-mask: radial-gradient(circle, transparent 0 58%, black 59% 68%, transparent 69%);
		clip-path: polygon(50% 50%, 0 100%, 0 0, 100% 0, 100% 100%);
	}
	.hw-knob-body {
		position: relative;
		width: 2.75rem;
		height: 2.75rem;
		border-radius: 50%;
		background:
			radial-gradient(circle at 40% 32%, var(--hw-cap-top) 0%, var(--hw-cap) 45%, var(--hw-cap-bottom) 80%),
			var(--hw-cap);
		box-shadow:
			0 0 0 3px var(--hw-cap-bottom),
			0 0 0 4px var(--hw-cap-edge),
			inset 0 1px 0 var(--hw-cap-gloss),
			3px 5px 8px -2px var(--hw-raise-dark),
			-2px -2px 5px var(--hw-raise-light);
		rotate: var(--angle);
	}
	/* The knurled skirt. */
	.hw-knob-body::before {
		content: '';
		position: absolute;
		inset: -3px;
		border-radius: 50%;
		background: repeating-conic-gradient(rgba(0, 0, 0, 0.16) 0 4deg, transparent 4deg 8deg);
		mask: radial-gradient(circle, transparent 0 calc(50% - 3px), black calc(50% - 2px));
		-webkit-mask: radial-gradient(circle, transparent 0 calc(50% - 3px), black calc(50% - 2px));
	}
	.hw-knob-pointer {
		position: absolute;
		top: 4px;
		left: 50%;
		width: 3px;
		height: 0.9rem;
		translate: -50% 0;
		border-radius: 2px;
		background: var(--foreground);
		box-shadow: 0 1px 0 var(--hw-cap-gloss);
	}
	.hw-knob:focus-visible {
		outline: 2px solid var(--ring);
		outline-offset: 2px;
	}

	/* ── Meter: an LED ladder in a slot ────────────────────────────────── */
	.meters {
		display: grid;
		gap: 1rem;
		max-width: 34rem;
	}
	.meter-row {
		display: grid;
		grid-template-columns: 13rem 1fr;
		align-items: center;
		gap: 1rem;
	}
	.hw-meter {
		position: relative;
		height: 12px;
		padding: 3px;
		border-radius: 6px;
		background: var(--hw-well);
		box-shadow:
			inset 1px 2px 3px var(--hw-sink-dark),
			inset -1px -1px 2px var(--hw-sink-light);
	}
	.hw-meter-fill {
		display: block;
		width: var(--value);
		height: 100%;
		border-radius: 3px;
		background:
			repeating-linear-gradient(90deg, transparent 0 5px, rgba(0, 0, 0, 0.16) 5px 6px),
			linear-gradient(180deg, color-mix(in srgb, var(--primary) 60%, white), var(--primary));
		box-shadow: 0 0 6px color-mix(in srgb, var(--primary) 45%, transparent);
	}
	.hw-meter--level {
		display: grid;
		grid-template-columns: repeat(20, 1fr);
		gap: 2px;
		height: 14px;
	}
	.hw-led {
		border-radius: 1.5px;
		background: color-mix(in srgb, var(--hw-lamp-off-core) 70%, var(--hw-well));
		box-shadow: inset 0 0 0 1px rgba(0, 0, 0, 0.15);
	}
	.hw-led[data-lit='true'] {
		--led: #3fa66a;
		background: linear-gradient(180deg, color-mix(in srgb, var(--led) 55%, white), var(--led));
		box-shadow: 0 0 5px color-mix(in srgb, var(--led) 55%, transparent);
	}
	.hw-led[data-lit='true'][data-zone='amber'] {
		--led: #e09a2d;
	}
	.hw-led[data-lit='true'][data-zone='red'] {
		--led: #d2462f;
	}

	/* ── Lifted surfaces ───────────────────────────────────────────────── */
	.hw-menu {
		display: grid;
		gap: 2px;
		min-width: 13rem;
		padding: 6px;
		border-radius: 12px;
		background-color: var(--card);
		box-shadow:
			inset 0 1px 0 var(--hw-cap-gloss),
			0 2px 4px var(--hw-contact),
			6px 14px 28px -10px var(--hw-raise-dark),
			-3px -3px 8px var(--hw-raise-light);
	}
	.hw-menu-row {
		display: flex;
		align-items: center;
		gap: 0.6rem;
		min-height: 2.25rem;
		padding: 0 0.7rem;
		border-radius: 8px;
		font-size: 0.875rem;
	}
	.hw-menu-row:hover {
		background: var(--hw-well);
		box-shadow:
			inset 1px 1px 3px var(--hw-sink-dark),
			inset -1px -1px 2px var(--hw-sink-light);
	}
	.hw-menu-row--danger {
		color: var(--error);
	}
	.hw-menu-rule {
		margin: 4px 6px;
		border: 0;
		border-top: 1px solid var(--hw-sink-dark);
		border-bottom: 1px solid var(--hw-sink-light);
	}
	.hw-dialog {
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
			inset 0 1px 0 var(--hw-cap-gloss),
			0 3px 6px var(--hw-contact),
			10px 22px 40px -14px var(--hw-raise-dark),
			-4px -4px 10px var(--hw-raise-light);
	}
	.hw-dialog .screw {
		width: 8px;
		height: 8px;
	}
	.hw-dialog .screw--tl,
	.hw-dialog .screw--bl {
		left: 9px;
	}
	.hw-dialog .screw--tr,
	.hw-dialog .screw--br {
		right: 9px;
	}
	.hw-dialog .screw--tl,
	.hw-dialog .screw--tr {
		top: 9px;
	}
	.hw-dialog .screw--bl,
	.hw-dialog .screw--br {
		bottom: 9px;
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
	/* Label-maker tape: raised white letters pressed into a strip of black plastic. */
	.hw-dymo {
		align-self: flex-start;
		padding: 0.3rem 0.6rem 0.25rem;
		border-radius: 2px;
		background:
			linear-gradient(180deg, rgba(255, 255, 255, 0.12), transparent 40%, rgba(0, 0, 0, 0.25)),
			#1d1b19;
		box-shadow: 1px 2px 3px rgba(0, 0, 0, 0.3);
		color: #f2efe9;
		font: 600 0.6875rem/1 var(--font-mono, monospace);
		letter-spacing: 0.12em;
		text-transform: uppercase;
		text-shadow:
			0 -1px 0 rgba(0, 0, 0, 0.6),
			0 1px 0 rgba(255, 255, 255, 0.25);
		rotate: -1.5deg;
	}

	/* Phones: each label above its control, one column. */
	@media (max-width: 640px) {
		.field-row,
		.meter-row {
			grid-template-columns: 1fr;
			gap: 0.4rem;
		}
		.screw--tl,
		.screw--tr {
			top: 8px;
		}
		.screw--bl,
		.screw--br {
			bottom: 8px;
		}
	}
</style>
