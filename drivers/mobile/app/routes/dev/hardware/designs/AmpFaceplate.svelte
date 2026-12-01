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
		scalePosition,
		stepKnob,
		type EqBand
	} from '../specimen.js';

	/*
	 * Design C, amp faceplate. Each group of controls is mounted on a plate of
	 * brushed aluminium (black anodised at night) screwed to the paper, with its
	 * legends printed on the plate: chicken-head knobs, chrome bat toggles, a
	 * rotary channel selector, black keys in chrome bezels, dark glass display
	 * windows and an analogue VU meter. The knobs and toggles are SVG so their
	 * shape turns while the light on them stays where the lamp is.
	 */
	const uid = $props.id();

	let currentPage = $state('settings');
	let channel = $state('learning');
	let source = $state('cloud');
	let switches = $state({ reminders: true, partOfSpeech: false });
	let knobs = $state<Record<EqBand | 'scale', number>>({ bass: 35, mid: 60, treble: 75, scale: 29 });

	const SWITCH_ROWS = [
		{ key: 'reminders', label: 'Daily reminder' },
		{ key: 'partOfSpeech', label: 'Part of speech' }
	] as const;
	const KNOBS = [...EQ_BANDS, 'scale'] as const;

	/** The rotary selector's positions: Learning at 10 o'clock, Usage at 12, Data at 2. */
	const SELECTOR_ANGLES: Record<string, number> = { learning: -45, usage: 0, data: 45 };

	/** A chicken-head knob: a round boss with a tapered pointer, about the shaft at (0, 0). */
	const CHICKEN_HEAD =
		'M 0 -44 C 4 -44 7 -38 9 -30 L 15 -12 C 19 -8 22 -2 22 5 C 22 18 12 26 0 26 C -12 26 -22 18 -22 5 C -22 -2 -19 -8 -15 -12 L -9 -30 C -7 -38 -4 -44 0 -44 Z';

	/** The VU needle swings 100°, from -50° to +50°, about a pivot at the foot of the face. */
	function needleAngle(percent: number): number {
		return -50 + percent;
	}
	const VU_PIVOT = { x: 80, y: 88 };
	const VU_SCALE_RADIUS = 62;
	const VU_TICKS = Array.from({ length: 11 }, (_, index) => index * 10);
	/** The printed figures, at the reading they mark. */
	const VU_FIGURES = [
		{ at: 0, text: '−20' },
		{ at: 20, text: '−10' },
		{ at: 40, text: '−5' },
		{ at: 70, text: '0' },
		{ at: 100, text: '+3' }
	];
	/** The point on the dial at a reading and distance from the pivot. */
	function dialPoint(percent: number, radius: number): { x: number; y: number } {
		const angle = (needleAngle(percent) * Math.PI) / 180;
		return { x: VU_PIVOT.x + radius * Math.sin(angle), y: VU_PIVOT.y - radius * Math.cos(angle) };
	}
	/** An arc of the scale between two readings. */
	function dialArc(from: number, to: number, radius: number): string {
		const start = dialPoint(from, radius);
		const end = dialPoint(to, radius);
		return `M ${start.x} ${start.y} A ${radius} ${radius} 0 0 1 ${end.x} ${end.y}`;
	}
</script>

{#snippet screws()}
	<span class="screw screw--tl" aria-hidden="true"></span>
	<span class="screw screw--tr" aria-hidden="true"></span>
	<span class="screw screw--bl" aria-hidden="true"></span>
	<span class="screw screw--br" aria-hidden="true"></span>
{/snippet}

{#snippet chickenHead(id: string, angle: number)}
	<svg class="chicken" viewBox="-50 -50 100 100" aria-hidden="true">
		<defs>
			<path id="{id}-shape" d={CHICKEN_HEAD} />
			<clipPath id="{id}-clip"><use href="#{id}-shape" transform="rotate({angle})" /></clipPath>
			<radialGradient id="{id}-body" cx="-12" cy="-18" r="62" gradientUnits="userSpaceOnUse">
				<stop offset="0" stop-color="#5d5751" />
				<stop offset="0.4" stop-color="#26221f" />
				<stop offset="1" stop-color="#090807" />
			</radialGradient>
			<radialGradient id="{id}-glint" cx="-9" cy="-10" r="16" gradientUnits="userSpaceOnUse">
				<stop offset="0" stop-color="#fff" stop-opacity="0.38" />
				<stop offset="1" stop-color="#fff" stop-opacity="0" />
			</radialGradient>
			<filter id="{id}-shadow" x="-40%" y="-40%" width="180%" height="180%">
				<feDropShadow dx="2.5" dy="4.5" stdDeviation="2.6" flood-color="#000" flood-opacity="0.5" />
			</filter>
		</defs>
		<g filter="url(#{id}-shadow)">
			<use href="#{id}-shape" transform="rotate({angle})" fill="url(#{id}-body)" />
		</g>
		<rect x="-50" y="-50" width="100" height="100" fill="url(#{id}-glint)" clip-path="url(#{id}-clip)" />
		<use href="#{id}-shape" transform="rotate({angle})" fill="none" stroke="rgb(255 255 255 / 0.14)" stroke-width="0.7" />
		<line x1="0" y1="-40" x2="0" y2="-17" stroke="#efe7d6" stroke-width="2.6" stroke-linecap="round" transform="rotate({angle})" />
	</svg>
{/snippet}

<div class="specimen">
	<div class="plates">
		<section class="plate plate--wide">
			{@render screws()}
			<h2 class="legend">Navigation</h2>
			<div class="row custom-selection">
				{#each NAV_KEYS as key (key.id)}
					<button class="foot-key" aria-label={key.label} data-state={currentPage === key.id ? 'on' : 'off'} onclick={() => (currentPage = key.id)}>
						<span class="jewel" aria-hidden="true"></span>
						<span class="foot-key-bezel" aria-hidden="true"></span>
						<span class="foot-key-cap"><key.icon size={15} strokeWidth={2} /></span>
					</button>
				{/each}
			</div>
		</section>

		<section class="plate plate--wide">
			{@render screws()}
			<h2 class="legend">Push keys</h2>
			<div class="row">
				<button class="key"><span class="cap">Test connection</span></button>
				<button class="key" data-variant="primary"><span class="cap">Save changes</span></button>
				<button class="key" data-variant="destructive"><span class="cap">Delete session</span></button>
				<button class="key" disabled><span class="cap">Download</span></button>
				<button class="print-key">Hide changes</button>
			</div>
		</section>

		<section class="plate">
			{@render screws()}
			<h2 class="legend">Channel</h2>
			<div class="selector custom-selection" role="tablist" aria-label="Settings">
				{#each CHANNELS as item (item.id)}
					<button
						class="selector-position selector-position--{item.id}"
						role="tab"
						aria-selected={channel === item.id}
						data-state={channel === item.id ? 'on' : 'off'}
						onclick={() => (channel = item.id)}
					>
						{item.label}
					</button>
				{/each}
				<span class="selector-ticks" aria-hidden="true"></span>
				<span class="selector-knob">{@render chickenHead(`${uid}-selector`, SELECTOR_ANGLES[channel])}</span>
			</div>
		</section>

		<section class="plate">
			{@render screws()}
			<h2 class="legend">Speech-to-text</h2>
			<div class="key-pair custom-selection" role="radiogroup" aria-label="Speech-to-text">
				{#each ['local', 'cloud'] as option (option)}
					<button class="latch" role="radio" aria-checked={source === option} data-state={source === option ? 'on' : 'off'} onclick={() => (source = option)}>
						<span class="jewel" aria-hidden="true"></span>
						<span class="key"><span class="cap">{option === 'local' ? 'Local' : 'Cloud'}</span></span>
					</button>
				{/each}
			</div>
		</section>

		<section class="plate plate--wide">
			{@render screws()}
			<h2 class="legend">Fields</h2>
			<div class="fields">
				<label class="field-row">
					<span class="field-label">Session name</span>
					<input class="window" placeholder="Job interview practice" />
				</label>
				<div class="field-row">
					<span class="field-label">Studying</span>
					<button class="window window--select">
						<span>French (Français)</span>
						<ChevronDown size={15} />
					</button>
				</div>
				<label class="field-row">
					<span class="field-label">Groq key</span>
					<span class="window window--affix">
						<input type="password" value="gsk_example_key" aria-label="Groq key" />
						<button class="window-button" aria-label="Show the key"><Eye size={15} /></button>
					</span>
				</label>
			</div>
		</section>

		<section class="plate">
			{@render screws()}
			<h2 class="legend">Switches</h2>
			<div class="toggles">
				{#each SWITCH_ROWS as item (item.key)}
					{@const on = switches[item.key]}
					<div class="toggle-block">
						<span class="toggle-print toggle-print--on">On</span>
						<button
							class="bat"
							role="switch"
							aria-checked={on}
							aria-label={item.label}
							data-state={on ? 'on' : 'off'}
							onclick={() => (switches[item.key] = !on)}
						>
							<svg viewBox="-20 -40 40 80" aria-hidden="true">
								<defs>
									<linearGradient id="{uid}-{item.key}-nut" x1="0" y1="0" x2="1" y2="1">
										<stop offset="0" stop-color="#fbfaf6" />
										<stop offset="0.45" stop-color="#b9b4aa" />
										<stop offset="0.55" stop-color="#8e887d" />
										<stop offset="1" stop-color="#e4e0d8" />
									</linearGradient>
									<linearGradient id="{uid}-{item.key}-lever" x1="0" y1="0" x2="1" y2="0">
										<stop offset="0" stop-color="#6f695f" />
										<stop offset="0.3" stop-color="#f6f4ee" />
										<stop offset="0.55" stop-color="#bdb7ac" />
										<stop offset="1" stop-color="#5b564e" />
									</linearGradient>
									<radialGradient id="{uid}-{item.key}-ball" cx="0.38" cy="0.32" r="0.7">
										<stop offset="0" stop-color="#ffffff" />
										<stop offset="0.35" stop-color="#d8d3c9" />
										<stop offset="1" stop-color="#5f5a52" />
									</radialGradient>
									<filter id="{uid}-{item.key}-shadow" x="-60%" y="-30%" width="220%" height="160%">
										<feDropShadow dx="2" dy="3" stdDeviation="1.6" flood-color="#000" flood-opacity="0.45" />
									</filter>
								</defs>
								<g filter="url(#{uid}-{item.key}-shadow)">
									<polygon points="0,-12 10.4,-6 10.4,6 0,12 -10.4,6 -10.4,-6" fill="url(#{uid}-{item.key}-nut)" stroke="rgb(0 0 0 / 0.35)" stroke-width="0.6" />
									<circle r="6.5" fill="url(#{uid}-{item.key}-ball)" />
									{#if on}
										<path d="M -2.6 0 L -3.6 -27 L 3.6 -27 L 2.6 0 Z" fill="url(#{uid}-{item.key}-lever)" />
										<circle cy="-29" r="4.6" fill="url(#{uid}-{item.key}-ball)" />
									{:else}
										<path d="M -2.6 0 L -3.6 27 L 3.6 27 L 2.6 0 Z" fill="url(#{uid}-{item.key}-lever)" />
										<circle cy="29" r="4.6" fill="url(#{uid}-{item.key}-ball)" />
									{/if}
								</g>
							</svg>
						</button>
						<span class="toggle-print toggle-print--off">Off</span>
						<span class="jewel" data-state={on ? 'on' : 'off'} aria-hidden="true"></span>
						<span class="toggle-name">{item.label}</span>
					</div>
				{/each}
			</div>
		</section>

		<section class="plate plate--wide">
			{@render screws()}
			<h2 class="legend">Tone</h2>
			<div class="knobs">
				{#each KNOBS as name (name)}
					<div class="knob-block">
						<div class="knob-area">
							{#each KNOB_NUMBERS as number (number)}
								{@const position = scalePosition(number, 47)}
								<span class="knob-number" style:left={position.left} style:top={position.top} aria-hidden="true">{number}</span>
							{/each}
							<div
								class="knob"
								role="slider"
								tabindex="0"
								aria-label={name}
								aria-valuemin={0}
								aria-valuemax={100}
								aria-valuenow={knobs[name]}
								onpointerdown={(event) => dragKnob(event, () => knobs[name], (value) => (knobs[name] = value))}
								onkeydown={(event) => stepKnob(event, () => knobs[name], (value) => (knobs[name] = value))}
							>
								{@render chickenHead(`${uid}-${name}`, knobAngle(knobs[name]))}
							</div>
						</div>
						<span class="legend legend--under">{name}</span>
					</div>
				{/each}
			</div>
		</section>

		<section class="plate plate--wide">
			{@render screws()}
			<h2 class="legend">Meters</h2>
			<div class="meters">
				<div class="vu" role="meter" aria-label="Groq speech this hour" aria-valuenow={USAGE_PERCENT} aria-valuemin={0} aria-valuemax={100}>
					<svg viewBox="0 0 160 92" aria-hidden="true">
						<defs>
							<linearGradient id="{uid}-vu-face" x1="0" y1="0" x2="0" y2="1">
								<stop offset="0" stop-color="#f7edcf" />
								<stop offset="1" stop-color="#e6d6ad" />
							</linearGradient>
							<radialGradient id="{uid}-vu-glow" cx="0.5" cy="1" r="0.9">
								<stop offset="0" stop-color="#fff6d8" stop-opacity="0.9" />
								<stop offset="1" stop-color="#fff6d8" stop-opacity="0" />
							</radialGradient>
							<linearGradient id="{uid}-vu-glass" x1="0" y1="0" x2="0" y2="1">
								<stop offset="0" stop-color="#fff" stop-opacity="0.35" />
								<stop offset="0.45" stop-color="#fff" stop-opacity="0.06" />
								<stop offset="0.46" stop-color="#fff" stop-opacity="0" />
							</linearGradient>
							<filter id="{uid}-vu-needle-shadow" x="-50%" y="-10%" width="200%" height="120%">
								<feDropShadow dx="1.5" dy="1.5" stdDeviation="0.8" flood-color="#000" flood-opacity="0.35" />
							</filter>
						</defs>
						<rect x="4" y="4" width="152" height="84" rx="4" fill="url(#{uid}-vu-face)" />
						<rect x="4" y="4" width="152" height="84" rx="4" fill="url(#{uid}-vu-glow)" />
						<path d={dialArc(0, 100, VU_SCALE_RADIUS)} fill="none" stroke="#2b2620" stroke-width="0.9" />
						<path d={dialArc(80, 100, VU_SCALE_RADIUS + 2.5)} fill="none" stroke="#c0392b" stroke-width="4" />
						{#each VU_TICKS as tick (tick)}
							{@const inner = dialPoint(tick, VU_SCALE_RADIUS)}
							{@const outer = dialPoint(tick, VU_SCALE_RADIUS + (tick % 20 === 0 ? 8 : 5))}
							<line
								x1={inner.x}
								y1={inner.y}
								x2={outer.x}
								y2={outer.y}
								stroke={tick >= 80 ? '#c0392b' : '#2b2620'}
								stroke-width={tick % 20 === 0 ? 1.3 : 0.8}
							/>
						{/each}
						{#each VU_FIGURES as figure (figure.at)}
							{@const point = dialPoint(figure.at, VU_SCALE_RADIUS + 14)}
							<text x={point.x} y={point.y + 2} text-anchor="middle" class="vu-scale" class:vu-scale--red={figure.at >= 80}>{figure.text}</text>
						{/each}
						<text x={VU_PIVOT.x} y="66" text-anchor="middle" class="vu-mark">VU</text>
						<g filter="url(#{uid}-vu-needle-shadow)">
							<line x1={VU_PIVOT.x} y1={VU_PIVOT.y} x2={VU_PIVOT.x} y2={VU_PIVOT.y - VU_SCALE_RADIUS - 4} stroke="#1b1815" stroke-width="1.2" stroke-linecap="round" transform="rotate({needleAngle(USAGE_PERCENT)} {VU_PIVOT.x} {VU_PIVOT.y})" />
						</g>
						<circle cx={VU_PIVOT.x} cy={VU_PIVOT.y} r="7" fill="#1b1815" />
						<rect x="4" y="4" width="152" height="84" rx="4" fill="url(#{uid}-vu-glass)" />
					</svg>
					<span class="legend legend--under">Groq this hour</span>
				</div>
				<div class="ladder-block">
					<div class="meter-window" role="progressbar" aria-label="Downloading Whisper small" aria-valuenow={DOWNLOAD_PERCENT} aria-valuemin={0} aria-valuemax={100}>
						{#each Array.from({ length: METER_SEGMENTS }, (_, i) => i) as segment (segment)}
							<span class="led" data-lit={ledLit(segment, DOWNLOAD_PERCENT)}></span>
						{/each}
					</div>
					<span class="legend legend--under">Downloading Whisper small</span>
				</div>
			</div>
		</section>

		<section class="plate plate--wide plate--dark">
			{@render screws()}
			<h2 class="legend">Lifted surfaces</h2>
			<div class="row row--surfaces">
				<div class="menu-plate" role="menu" aria-label="Session actions">
					<div class="menu-row" role="menuitem">Rename session</div>
					<div class="menu-row" role="menuitemradio" aria-checked="true"><span class="jewel" data-state="on" aria-hidden="true"></span>Exam</div>
					<div class="menu-row" role="menuitemradio" aria-checked="false"><span class="jewel" aria-hidden="true"></span>Casual</div>
					<hr class="menu-rule" />
					<div class="menu-row menu-row--danger" role="menuitem">Delete session</div>
				</div>
				<div class="dialog-plate" role="dialog" aria-label="Delete this session?">
					{@render screws()}
					<h3 class="dialog-title">Delete this session?</h3>
					<p class="dialog-text">Its takes, recordings and feedback go. This cannot be undone.</p>
					<div class="row row--end">
						<button class="key"><span class="cap">Keep</span></button>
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
	 * Plates: brushed aluminium by day, black anodised at night, with their
	 * legends printed in ink of the opposite tone. Keys and knobs are black
	 * bakelite; bezels, nuts and levers chrome.
	 */
	.specimen {
		--plate-top: #eeece6;
		--plate: #dcd9d1;
		--plate-low: #c9c5bb;
		--plate-ink: #1e1b17;
		--plate-print-shadow: rgb(255 255 255 / 0.5);
		--chrome-hi: #ffffff;
		--chrome-mid: #bdb8ae;
		--chrome-lo: #6e695f;
		--bakelite-top: #4a4540;
		--bakelite: #211e1b;
		--bakelite-low: #0c0b0a;
		--cast: rgb(40 30 15 / 0.35);
		--contact: rgb(30 20 10 / 0.5);
		--lamp: var(--primary);
		--glass-off: #3a2e2b;

		--chrome:
			var(--tex-brushed) 0 0 / 240px 30px,
			conic-gradient(from 215deg, var(--chrome-hi), var(--chrome-mid) 14%, var(--chrome-hi) 27%, var(--chrome-lo) 42%, var(--chrome-mid) 55%, var(--chrome-hi) 68%, var(--chrome-lo) 84%, var(--chrome-hi));
		--chrome-blend: overlay, normal;
	}
	:global([data-theme='dark']) .specimen,
	.plate--dark {
		--plate-top: #2f2c28;
		--plate: #1f1d1a;
		--plate-low: #151311;
		--plate-ink: #ece4d3;
		--plate-print-shadow: rgb(0 0 0 / 0.6);
		--chrome-hi: #e8e4dc;
		--chrome-mid: #8d877c;
		--chrome-lo: #3f3b35;
		--cast: rgb(0 0 0 / 0.6);
		--contact: rgb(0 0 0 / 0.75);
	}

	/* ── Plates screwed to the paper ───────────────────────────────────── */
	.plates {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 22rem), 1fr));
		gap: 1.6rem;
		max-width: 62rem;
		margin-inline: auto;
	}
	.plate {
		position: relative;
		min-width: 0;
		padding: 1.6rem 1.75rem 1.75rem;
		border-radius: 6px;
		background:
			var(--tex-brushed) 0 0 / 600px 75px,
			linear-gradient(180deg, var(--plate-top), var(--plate) 40%, var(--plate-low));
		background-blend-mode: overlay, normal;
		box-shadow:
			inset 0 1px 0 rgb(255 255 255 / 0.65),
			inset 0 -1px 0 rgb(0 0 0 / 0.2),
			inset 1px 0 0 rgb(255 255 255 / 0.25),
			inset -1px 0 0 rgb(0 0 0 / 0.12),
			0 1px 1px var(--contact),
			0 8px 16px -8px var(--cast),
			0 18px 30px -18px var(--cast);
		color: var(--plate-ink);
	}
	:global([data-theme='dark']) .plate,
	.plate--dark {
		box-shadow:
			inset 0 1px 0 rgb(255 255 255 / 0.12),
			inset 0 -1px 0 rgb(0 0 0 / 0.5),
			0 1px 1px var(--contact),
			0 8px 16px -8px var(--cast),
			0 18px 30px -18px var(--cast);
	}
	.plate--wide {
		grid-column: 1 / -1;
	}
	.screw {
		position: absolute;
		width: 9px;
		height: 9px;
		border-radius: 50%;
		background:
			linear-gradient(var(--screw-turn, 30deg), transparent 40%, rgb(0 0 0 / 0.6) 42% 58%, transparent 60%),
			radial-gradient(circle at 35% 30%, rgb(255 255 255 / 0.85) 0 14%, transparent 45%),
			var(--chrome);
		background-blend-mode: normal, normal, var(--chrome-blend);
		box-shadow:
			0 0 0 1.5px rgb(0 0 0 / 0.22),
			0 1px 0 1.5px rgb(255 255 255 / 0.3),
			1px 1px 2px var(--contact);
	}
	.screw--tl {
		--screw-turn: 35deg;
		top: 8px;
		left: 8px;
	}
	.screw--tr {
		--screw-turn: 105deg;
		top: 8px;
		right: 8px;
	}
	.screw--bl {
		--screw-turn: 70deg;
		bottom: 8px;
		left: 8px;
	}
	.screw--br {
		--screw-turn: 150deg;
		right: 8px;
		bottom: 8px;
	}
	/* Legends screen-printed on the plate: bold, tracked capitals. */
	.legend {
		margin-bottom: 1.1rem;
		color: var(--plate-ink);
		font: 700 0.6875rem/1 'Inter', sans-serif;
		letter-spacing: 0.2em;
		text-transform: uppercase;
		text-shadow: 0 1px 0 var(--plate-print-shadow);
	}
	.legend--under {
		margin: 0.5rem 0 0;
		font-size: 0.625rem;
		text-align: center;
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

	/*
	 * ── Jewel lamp ───────────────────────────────────────────────────────
	 * A faceted jewel in a chrome bezel, as amps have beside their switches.
	 */
	.jewel {
		position: relative;
		flex: none;
		display: inline-block;
		width: 12px;
		height: 12px;
		border-radius: 50%;
		background: var(--chrome);
		background-blend-mode: var(--chrome-blend);
		box-shadow:
			0 1px 1.5px var(--contact),
			0 0 0 0.5px rgb(0 0 0 / 0.4);
	}
	.jewel::after {
		content: '';
		position: absolute;
		inset: 2.5px;
		border-radius: 50%;
		background:
			radial-gradient(circle at 35% 30%, rgb(255 255 255 / 0.6) 0 15%, transparent 35%),
			repeating-conic-gradient(from 15deg, rgb(255 255 255 / 0.1) 0 30deg, rgb(0 0 0 / 0.22) 30deg 60deg),
			radial-gradient(circle at 50% 60%, color-mix(in srgb, var(--lamp) 25%, var(--glass-off)), var(--glass-off));
		box-shadow: inset 0 1px 1px rgb(0 0 0 / 0.6);
	}
	.jewel[data-state='on']::after,
	[data-state='on'] > .jewel::after,
	[aria-checked='true'] > .jewel::after {
		background:
			radial-gradient(circle at 35% 30%, #fff 0 18%, transparent 40%),
			repeating-conic-gradient(from 15deg, rgb(255 255 255 / 0.3) 0 30deg, rgb(0 0 0 / 0.08) 30deg 60deg),
			radial-gradient(circle, color-mix(in srgb, var(--lamp) 40%, white), var(--lamp) 70%);
		box-shadow:
			0 0 4px 1px color-mix(in srgb, var(--lamp) 85%, transparent),
			0 0 14px 4px color-mix(in srgb, var(--lamp) 40%, transparent);
	}

	/*
	 * ── Key ──────────────────────────────────────────────────────────────
	 * A chrome bezel set in the plate; in it a black bakelite cap on its side
	 * wall, printed in cream. Pressed, the cap sinks into the bezel.
	 */
	.key {
		--wall: 3px;
		--cap-top: var(--bakelite-top);
		--cap: var(--bakelite);
		--cap-low: var(--bakelite-low);
		--cap-wall: #050403;
		--cap-ink: #efe7d6;

		display: inline-grid;
		padding: 3px 3px calc(3px + var(--wall));
		border-radius: 7px;
		background: var(--chrome);
		background-blend-mode: var(--chrome-blend);
		box-shadow:
			inset 0 1px 0 rgb(255 255 255 / 0.7),
			inset 0 -1px 1px rgb(0 0 0 / 0.4),
			0 1px 1px var(--contact),
			0 3px 6px -2px var(--cast);
		cursor: pointer;
	}
	.key .cap {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-height: 2rem;
		padding: 0 0.95rem;
		border-radius: 4px;
		background:
			linear-gradient(180deg, rgb(255 255 255 / 0.2), transparent 30%),
			var(--tex-grain) 0 0 / 96px,
			linear-gradient(180deg, var(--cap-top), var(--cap) 45%, var(--cap-low));
		background-blend-mode: normal, overlay, normal;
		box-shadow:
			inset 0 1px 0 rgb(255 255 255 / 0.22),
			inset 0 -1px 0 rgb(0 0 0 / 0.6),
			0 var(--wall) 0 var(--cap-wall),
			0 calc(var(--wall) + 1px) 3px rgb(0 0 0 / 0.5);
		color: var(--cap-ink);
		font: 600 0.6875rem/1 'Inter', sans-serif;
		letter-spacing: 0.12em;
		text-transform: uppercase;
		text-shadow: 0 -1px 0 rgb(0 0 0 / 0.6);
		transition:
			transform var(--motion-press) var(--motion-ease-out),
			box-shadow var(--motion-press) var(--motion-ease-out);
	}
	@media (hover: hover) {
		.key:hover:not(:disabled) .cap {
			--cap-top: color-mix(in srgb, var(--bakelite-top) 80%, white);
		}
	}
	.key:active:not(:disabled) .cap,
	[data-state='on'] > .key .cap {
		transform: translateY(var(--wall));
		box-shadow:
			inset 0 1px 0 rgb(255 255 255 / 0.12),
			inset 0 2px 4px rgb(0 0 0 / 0.5),
			0 0 0 var(--cap-wall),
			0 1px 1px rgb(0 0 0 / 0.5);
	}
	.key[data-variant='primary'],
	.key[data-variant='destructive'] {
		--enamel: var(--primary);
		--cap-top: color-mix(in srgb, var(--enamel) 60%, white);
		--cap: var(--enamel);
		--cap-low: color-mix(in srgb, var(--enamel) 70%, black);
		--cap-wall: color-mix(in srgb, var(--enamel) 45%, black);
		--cap-ink: var(--primary-foreground);
	}
	.key[data-variant='destructive'] {
		--enamel: var(--error);
		--cap-ink: #fff7f2;
	}
	.key:disabled {
		cursor: not-allowed;
	}
	.key:disabled .cap {
		opacity: 0.5;
		transform: translateY(var(--wall));
		box-shadow: inset 0 1px 0 rgb(255 255 255 / 0.1);
	}
	.print-key {
		padding: 0.25rem 0.1rem;
		color: var(--plate-ink);
		font: 700 0.6875rem/1 'Inter', sans-serif;
		letter-spacing: 0.16em;
		text-transform: uppercase;
		text-decoration: underline;
		text-decoration-thickness: 1.5px;
		text-underline-offset: 5px;
		text-shadow: 0 1px 0 var(--plate-print-shadow);
		cursor: pointer;
	}

	/* ── Footswitch keys: black domes in chrome rings, jewel above ─────── */
	.foot-key {
		position: relative;
		display: grid;
		place-items: center;
		width: 2.75rem;
		height: 2.75rem;
		margin-top: 0.9rem;
		border-radius: 50%;
		cursor: pointer;
	}
	.foot-key > .jewel {
		position: absolute;
		top: -17px;
		left: 50%;
		translate: -50% 0;
	}
	.foot-key-bezel {
		position: absolute;
		inset: 0;
		border-radius: 50%;
		background: var(--chrome);
		background-blend-mode: var(--chrome-blend);
		box-shadow:
			inset 0 1px 0 rgb(255 255 255 / 0.8),
			inset 0 -1px 1px rgb(0 0 0 / 0.45),
			0 1px 1px var(--contact),
			2px 4px 6px -2px var(--cast);
	}
	.foot-key-bezel::after {
		content: '';
		position: absolute;
		inset: 4px;
		border-radius: 50%;
		background: #050403;
		box-shadow: inset 0 2px 3px rgb(0 0 0 / 0.9);
	}
	.foot-key-cap {
		position: relative;
		display: grid;
		place-items: center;
		width: 1.95rem;
		height: 1.95rem;
		border-radius: 50%;
		background:
			radial-gradient(circle at 36% 28%, rgb(255 255 255 / 0.45) 0 7%, transparent 32%),
			var(--tex-grain) 0 0 / 96px,
			radial-gradient(circle at 40% 30%, var(--bakelite-top), var(--bakelite) 55%, var(--bakelite-low));
		background-blend-mode: normal, overlay, normal;
		box-shadow: 0 2px 0 #050403;
		color: #efe7d6;
		transform: translateY(-1px);
		transition: transform var(--motion-press) var(--motion-ease-out);
	}
	.foot-key:active .foot-key-cap,
	.foot-key[data-state='on'] .foot-key-cap {
		transform: translateY(1px) scale(0.96);
		box-shadow: none;
	}
	.foot-key[data-state='on'] .foot-key-cap {
		color: color-mix(in srgb, var(--lamp) 60%, white);
	}

	/*
	 * ── Rotary channel selector ──────────────────────────────────────────
	 * A chicken-head on a printed arc: Learning, Usage and Data are the
	 * switch's positions (each label is a key), and the knob points at the
	 * chosen one.
	 */
	.selector {
		position: relative;
		width: 15rem;
		height: 8.5rem;
		margin-inline: auto;
	}
	.selector-position {
		position: absolute;
		padding: 0.25rem 0.4rem;
		color: var(--plate-ink);
		font: 700 0.625rem/1 'Inter', sans-serif;
		letter-spacing: 0.16em;
		text-transform: uppercase;
		text-shadow: 0 1px 0 var(--plate-print-shadow);
		opacity: 0.6;
		cursor: pointer;
	}
	.selector-position[data-state='on'] {
		opacity: 1;
	}
	.selector-position--learning {
		top: 1.6rem;
		left: 0;
	}
	.selector-position--usage {
		top: 0;
		left: 50%;
		translate: -50% 0;
	}
	.selector-position--data {
		top: 1.6rem;
		right: 0.6rem;
	}
	.selector-ticks {
		position: absolute;
		top: 1.15rem;
		left: 50%;
		width: 7.2rem;
		height: 7.2rem;
		translate: -50% 0;
		border-radius: 50%;
		background: conic-gradient(
			from -47deg,
			var(--plate-ink) 0 4deg,
			transparent 4deg 45deg,
			var(--plate-ink) 45deg 49deg,
			transparent 49deg 90deg,
			var(--plate-ink) 90deg 94deg,
			transparent 94deg
		);
		mask: radial-gradient(circle, transparent 0 60%, #000 61% 70%, transparent 71%);
		opacity: 0.8;
	}
	.selector-knob {
		position: absolute;
		top: 1.9rem;
		left: 50%;
		width: 5.7rem;
		height: 5.7rem;
		translate: -50% 0;
		pointer-events: none;
	}
	.chicken {
		width: 100%;
		height: 100%;
		overflow: visible;
	}

	/* ── Latching pair ─────────────────────────────────────────────────── */
	.key-pair {
		display: flex;
		justify-content: center;
		gap: 1.4rem;
		padding-top: 0.6rem;
	}
	.latch {
		display: grid;
		justify-items: center;
		gap: 0.6rem;
		cursor: pointer;
	}

	/*
	 * ── Display windows ──────────────────────────────────────────────────
	 * Dark glass set into the plate: a chamfered frame, the glass's sheen
	 * across its upper half, cream text behind it.
	 */
	.fields {
		display: grid;
		gap: 0.9rem;
		max-width: 36rem;
	}
	.field-row {
		display: grid;
		grid-template-columns: 9rem 1fr;
		align-items: center;
		gap: 1rem;
	}
	.field-label {
		color: var(--plate-ink);
		font: 700 0.625rem/1 'Inter', sans-serif;
		letter-spacing: 0.16em;
		text-transform: uppercase;
		text-shadow: 0 1px 0 var(--plate-print-shadow);
	}
	.window {
		width: 100%;
		min-width: 0;
		min-height: 2.5rem;
		padding: 0 0.85rem;
		border-radius: 5px;
		background:
			linear-gradient(180deg, rgb(255 255 255 / 0.09), rgb(255 255 255 / 0.02) 48%, transparent 50%),
			var(--tex-grain) 0 0 / 96px,
			#13110f;
		background-blend-mode: normal, overlay, normal;
		box-shadow:
			inset 0 2px 4px rgb(0 0 0 / 0.9),
			inset 0 0 0 1px rgb(0 0 0 / 0.8),
			0 1px 0 rgb(255 255 255 / 0.45),
			0 -1px 0 rgb(0 0 0 / 0.15);
		color: #efe6d2;
		caret-color: var(--lamp);
		font-size: 0.875rem;
	}
	.window::placeholder {
		color: rgb(239 230 210 / 0.4);
	}
	.window--select,
	.window--affix {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.5rem;
		text-align: left;
		cursor: pointer;
	}
	.window--affix input {
		flex: 1;
		min-width: 0;
		background: none;
		font-family: var(--font-mono, monospace);
		letter-spacing: 0.1em;
	}
	.window-button {
		color: rgb(239 230 210 / 0.65);
		cursor: pointer;
	}

	/*
	 * ── Bat toggles ──────────────────────────────────────────────────────
	 * Chrome levers on hex nuts, ON and OFF printed above and below, the
	 * jewel beside lit while on.
	 */
	.toggles {
		display: flex;
		justify-content: center;
		gap: 2.5rem;
	}
	.toggle-block {
		display: grid;
		grid-template-columns: auto auto;
		grid-template-areas:
			'on .'
			'bat jewel'
			'off .'
			'name name';
		align-items: center;
		justify-items: center;
		gap: 0.2rem 0.6rem;
	}
	.toggle-print {
		color: var(--plate-ink);
		font: 700 0.5625rem/1 'Inter', sans-serif;
		letter-spacing: 0.16em;
		text-transform: uppercase;
		text-shadow: 0 1px 0 var(--plate-print-shadow);
	}
	.toggle-print--on {
		grid-area: on;
	}
	.toggle-print--off {
		grid-area: off;
	}
	.toggle-block .jewel {
		grid-area: jewel;
	}
	.toggle-name {
		grid-area: name;
		margin-top: 0.4rem;
		color: var(--plate-ink);
		font: 700 0.5625rem/1 'Inter', sans-serif;
		letter-spacing: 0.14em;
		text-transform: uppercase;
		opacity: 0.75;
	}
	.bat {
		grid-area: bat;
		width: 2.5rem;
		height: 5rem;
		cursor: pointer;
	}
	.bat svg {
		width: 100%;
		height: 100%;
		overflow: visible;
	}

	/* ── Chicken-head knobs over printed scales ────────────────────────── */
	.knobs {
		display: flex;
		flex-wrap: wrap;
		justify-content: space-around;
		gap: 1rem;
	}
	.knob-block {
		display: grid;
		justify-items: center;
	}
	.knob-area {
		position: relative;
		width: 7rem;
		height: 7rem;
	}
	.knob-number {
		position: absolute;
		translate: -50% -50%;
		color: var(--plate-ink);
		font: 700 0.5625rem/1 'Inter', sans-serif;
		text-shadow: 0 1px 0 var(--plate-print-shadow);
	}
	.knob {
		position: absolute;
		inset: 1rem;
		border-radius: 50%;
		cursor: grab;
		touch-action: none;
	}
	.knob:focus-visible {
		outline: 2px solid var(--ring);
		outline-offset: 2px;
	}

	/* ── Meters ─────────────────────────────────────────────────────────── */
	.meters {
		display: flex;
		flex-wrap: wrap;
		align-items: flex-end;
		gap: 2rem;
	}
	.vu {
		display: grid;
		justify-items: center;
	}
	.vu svg {
		width: 13rem;
		border-radius: 6px;
		background: #0f0d0b;
		padding: 5px;
		box-shadow:
			inset 0 1px 0 rgb(255 255 255 / 0.15),
			0 1px 0 rgb(255 255 255 / 0.5),
			0 0 0 1px rgb(0 0 0 / 0.5),
			0 4px 8px -3px var(--cast);
	}
	.vu-mark {
		fill: #2b2620;
		font: 700 11px 'Inter', sans-serif;
		letter-spacing: 0.1em;
	}
	.vu-scale {
		fill: #2b2620;
		font: 600 6px 'Inter', sans-serif;
	}
	.vu-scale--red {
		fill: #c0392b;
	}
	.ladder-block {
		display: grid;
		flex: 1;
		min-width: 14rem;
	}
	.meter-window {
		position: relative;
		display: grid;
		grid-template-columns: repeat(20, 1fr);
		gap: 3px;
		padding: 5px 6px;
		border-radius: 4px;
		background: #100e0c;
		box-shadow:
			inset 0 2px 3px rgb(0 0 0 / 0.85),
			0 1px 0 rgb(255 255 255 / 0.45),
			0 0 0 1px rgb(0 0 0 / 0.5);
	}
	.meter-window::after {
		content: '';
		position: absolute;
		inset: 1px;
		border-radius: 3px;
		background: linear-gradient(180deg, rgb(255 255 255 / 0.1), rgb(255 255 255 / 0.02) 50%, transparent 52%);
		pointer-events: none;
	}
	.led {
		--led: #f0a43a;
		height: 7px;
		border-radius: 1.5px;
		background:
			linear-gradient(180deg, rgb(255 255 255 / 0.12), transparent 60%),
			color-mix(in srgb, var(--led) 20%, #0d0b09);
	}
	.led[data-lit='true'] {
		background:
			radial-gradient(70% 90% at 50% 40%, color-mix(in srgb, var(--led) 30%, white), transparent 75%),
			var(--led);
		box-shadow:
			0 0 4px color-mix(in srgb, var(--led) 85%, transparent),
			0 0 9px color-mix(in srgb, var(--led) 40%, transparent);
	}

	/* ── Lifted surfaces: a black plate for menus, a plate for dialogs ──── */
	.menu-plate {
		display: grid;
		gap: 1px;
		min-width: 13rem;
		padding: 6px;
		border-radius: 6px;
		background:
			var(--tex-brushed) 0 0 / 600px 75px,
			linear-gradient(180deg, #2c2925, #1a1816);
		background-blend-mode: overlay, normal;
		box-shadow:
			inset 0 1px 0 rgb(255 255 255 / 0.12),
			0 1px 2px rgb(0 0 0 / 0.6),
			0 14px 28px -10px rgb(0 0 0 / 0.6);
		color: #ece4d3;
	}
	.menu-row {
		display: flex;
		align-items: center;
		gap: 0.6rem;
		min-height: 2.25rem;
		padding: 0 0.7rem;
		border-radius: 4px;
		font-size: 0.875rem;
	}
	.menu-row:hover {
		background: rgb(255 255 255 / 0.07);
		box-shadow: inset 0 1px 2px rgb(0 0 0 / 0.5);
	}
	.menu-row--danger {
		color: #f19a85;
	}
	.menu-rule {
		margin: 4px 6px;
		border: 0;
		border-top: 1px solid rgb(0 0 0 / 0.6);
		border-bottom: 1px solid rgb(255 255 255 / 0.08);
	}
	.dialog-plate {
		position: relative;
		display: grid;
		gap: 0.75rem;
		width: min(100%, 22rem);
		padding: 1.75rem 1.75rem 1.5rem;
		border-radius: 6px;
		background:
			var(--tex-brushed) 0 0 / 600px 75px,
			linear-gradient(180deg, #eeece6, #dcd9d1 40%, #c9c5bb);
		background-blend-mode: overlay, normal;
		box-shadow:
			inset 0 1px 0 rgb(255 255 255 / 0.65),
			0 3px 6px rgb(0 0 0 / 0.35),
			0 22px 40px -14px rgb(0 0 0 / 0.55);
		color: #1e1b17;
		--plate-ink: #1e1b17;
		--plate-print-shadow: rgb(255 255 255 / 0.5);
		--chrome-hi: #ffffff;
		--chrome-mid: #bdb8ae;
		--chrome-lo: #6e695f;
	}
	.dialog-title {
		font: 700 0.875rem/1.2 'Inter', sans-serif;
		letter-spacing: 0.14em;
		text-transform: uppercase;
	}
	.dialog-text {
		font-size: 0.875rem;
		opacity: 0.8;
	}
	.dymo {
		align-self: flex-start;
		padding: 0.35rem 0.7rem 0.3rem;
		background:
			linear-gradient(180deg, rgb(255 255 255 / 0.16), transparent 35%, transparent 70%, rgb(0 0 0 / 0.3)),
			var(--tex-grain) 0 0 / 96px,
			#8e1f1a;
		background-blend-mode: normal, overlay, normal;
		clip-path: polygon(3px 0, 100% 0, calc(100% - 3px) 100%, 0 100%);
		filter: drop-shadow(1px 2px 1.5px rgb(0 0 0 / 0.35));
		color: #fbf4ea;
		font: 700 0.6875rem/1 var(--font-mono, monospace);
		letter-spacing: 0.14em;
		text-transform: uppercase;
		text-shadow:
			0 -1px 0 rgb(255 255 255 / 0.35),
			0 1px 1px rgb(0 0 0 / 0.9);
		rotate: -1.5deg;
	}

	@media (max-width: 640px) {
		.field-row {
			grid-template-columns: 1fr;
			gap: 0.4rem;
		}
		.toggles {
			gap: 1.5rem;
		}
	}
</style>
