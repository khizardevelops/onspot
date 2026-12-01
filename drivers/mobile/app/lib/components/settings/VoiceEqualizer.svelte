<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	import Slider from '#lib/components/ui/Slider.svelte';
	import type { VoiceTuning } from '#lib/languages/index.js';
	import { tuningResponseDb, type TuningBand } from '#lib/utils/audioEffects.js';

	interface Props {
		tuning: VoiceTuning;
		/** Where the voice's profile places each band; faders sit at these frequencies. */
		bands: TuningBand[];
		/** The voice preview is playing, so a change is heard at once: the curve's fill shows at full strength. */
		playing?: boolean;
		onchange: (key: keyof VoiceTuning, value: number) => void;
	}

	let { tuning, bands, playing = false, onchange }: Props = $props();
	const uid = $props.id();
	const gradientId = `eq-area-${uid}`;

	/** Fader travel in dB, matching `sanitizeTunings`. */
	const RANGE = 12;
	/**
	 * Plotted speech band. Narrow enough that the presence and treble faders
	 * keep their labels apart at phone width; Piper renders at 22.05 kHz.
	 */
	const F_MIN = 100;
	const F_MAX = 8000;
	const SAMPLES = 120;
	const VIEW_W = 1000;
	const VIEW_H = 240;
	const GRID_DB = [12, 6, -6, -12];
	const GRID_HZ = [200, 500, 1000, 2000, 5000];

	const BAND_LABELS: Record<TuningBand['key'], string> = {
		bassDb: 'Bass',
		bodyDb: 'Body',
		presenceDb: 'Presence',
		trebleDb: 'Treble'
	};

	const frequencies = Float32Array.from(
		{ length: SAMPLES },
		(_, index) => F_MIN * Math.pow(F_MAX / F_MIN, index / (SAMPLES - 1))
	);

	/** 0–1 position of a frequency on the log axis. */
	function xFor(frequency: number): number {
		return Math.log(frequency / F_MIN) / Math.log(F_MAX / F_MIN);
	}

	/** ±RANGE fills the plot exactly, so a peaking band's crest meets its thumb. */
	function yFor(db: number): number {
		const clamped = Math.max(-RANGE * 1.4, Math.min(RANGE * 1.4, db));
		return (VIEW_H / 2) * (1 - clamped / RANGE);
	}

	const curve = $derived.by(() => {
		const response = tuningResponseDb(bands, tuning, frequencies);
		const line = Array.from(response, (db, index) => {
			const x = (index / (SAMPLES - 1)) * VIEW_W;
			return `${index === 0 ? 'M' : 'L'}${x.toFixed(1)},${yFor(db).toFixed(1)}`;
		}).join(' ');
		return { line, area: `${line} L${VIEW_W},${VIEW_H / 2} L0,${VIEW_H / 2} Z` };
	});

	/**
	 * Where each band's mark sits: on the drawn curve at the band's frequency.
	 * A shelf (bass, treble) reaches only about half its gain at its corner
	 * frequency, so a mark at the fader's own value floated above the curve.
	 */
	const pointDb = $derived(
		Object.fromEntries(
			bands.map((band) => [band.key, tuningResponseDb(bands, tuning, Float32Array.of(band.frequency))[0]])
		) as Record<TuningBand['key'], number>
	);

	function formatDb(value: number): string {
		if (value === 0) return '0 dB';
		return `${value > 0 ? '+' : '−'}${Math.abs(value)} dB`;
	}

	function formatHz(frequency: number): string {
		return frequency >= 1000 ? `${+(frequency / 1000).toFixed(1)} kHz` : `${frequency} Hz`;
	}

	function update(key: keyof VoiceTuning, next: number): void {
		if (next !== tuning[key]) onchange(key, next);
	}

	/** Double-clicking a fader's thumb (Ark's `thumb` part) returns that band to 0 dB. */
	function resetOnThumb(event: MouseEvent, key: keyof VoiceTuning): void {
		if ((event.target as HTMLElement).closest('[data-scope="slider"][data-part="thumb"]')) update(key, 0);
	}
</script>

{#snippet fader(key: keyof VoiceTuning, label: string, detail: string)}
	{@const value = tuning[key]}
	<div class="eq-row">
		<span class="eq-name">
			<span class="name">{label}</span>
			<span class="hz">{detail}</span>
		</span>
		<!-- A ±dB fader reads from its 0 dB detent: the fill runs from the middle, and a tick marks 0. -->
		<div class="eq-fader" role="presentation" ondblclick={(event) => resetOnThumb(event, key)}>
			<Slider
				label={`${label} adjustment`}
				min={-RANGE}
				max={RANGE}
				step={1}
				origin="center"
				markers={[0]}
				{value}
				valueText={formatDb}
				onValueChange={(next) => update(key, next)}
			/>
		</div>
		<span class="eq-value" class:changed={value !== 0}>{formatDb(value)}</span>
	</div>
{/snippet}

<div class="eq" class:playing>
	<div class="eq-body">
		<div class="eq-axis" aria-hidden="true">
			<span style="top: 0">+{RANGE}</span>
			<span style="top: 50%">0</span>
			<span style="top: 100%">−{RANGE}</span>
		</div>

		<div class="eq-plot">
			<div class="eq-stage">
				<svg
					class="eq-graph"
					viewBox="0 0 {VIEW_W} {VIEW_H}"
					preserveAspectRatio="none"
					aria-hidden="true"
				>
					<defs>
						<linearGradient id={gradientId} x1="0" y1="0" x2="0" y2="1">
							<stop offset="0%" stop-color="var(--brand)" stop-opacity="0.32" />
							<stop offset="50%" stop-color="var(--brand)" stop-opacity="0.04" />
							<stop offset="100%" stop-color="var(--brand)" stop-opacity="0.32" />
						</linearGradient>
					</defs>
					{#each GRID_HZ as frequency (frequency)}
						<line
							class="grid"
							x1={xFor(frequency) * VIEW_W}
							x2={xFor(frequency) * VIEW_W}
							y1="0"
							y2={VIEW_H}
						/>
					{/each}
					{#each GRID_DB as db (db)}
						<line class="grid" x1="0" x2={VIEW_W} y1={yFor(db)} y2={yFor(db)} />
					{/each}
					<line class="zero" x1="0" x2={VIEW_W} y1={VIEW_H / 2} y2={VIEW_H / 2} />
					<path class="area" d={curve.area} fill="url(#{gradientId})" />
					<path class="line" d={curve.line} />
				</svg>
				<!-- Each band's gain, marked where its fader acts on the curve. -->
				{#each bands as band (band.key)}
					<span
						class="eq-point"
						class:changed={tuning[band.key] !== 0}
						style="left: {xFor(band.frequency) * 100}%; top: {(yFor(pointDb[band.key]) / VIEW_H) * 100}%"
						aria-hidden="true"
					></span>
				{/each}
			</div>
			<div class="eq-ticks" aria-hidden="true">
				{#each bands as band (band.key)}
					<span style="left: {xFor(band.frequency) * 100}%">{BAND_LABELS[band.key]}</span>
				{/each}
			</div>
		</div>
	</div>

	<div class="eq-faders">
		{#each bands as band (band.key)}
			{@render fader(band.key, BAND_LABELS[band.key], formatHz(band.frequency))}
		{/each}
		<hr class="fader-rule" />
		{@render fader('volumeDb', 'Volume', 'Output')}
	</div>
</div>

<style>
	/* Drawn straight on the panel it opens in: the graph and faders are the only things on it. */
	.eq {
		--eq-stage: 120px;
		position: relative;
		padding: 4px 0 0;
	}

	.eq-body {
		display: grid;
		grid-template-columns: 30px minmax(0, 1fr);
	}

	/* dB axis sits beside the stage, aligned to its top/middle/bottom. */
	.eq-axis {
		position: relative;
		height: var(--eq-stage);
		font-family: var(--font-mono);
		font-size: 0.75rem;
		color: var(--faint);
	}
	.eq-axis span {
		position: absolute;
		right: 6px;
		translate: 0 -50%;
		line-height: 1;
	}

	.eq-plot {
		min-width: 0;
	}
	.eq-stage {
		position: relative;
		height: var(--eq-stage);
	}
	.eq-ticks {
		position: relative;
		height: 22px;
	}
	.eq-ticks span {
		position: absolute;
		top: 6px;
		translate: -50% 0;
		white-space: nowrap;
		font-size: 0.75rem;
		font-weight: 500;
		color: var(--muted-foreground);
	}

	.eq-graph {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		overflow: visible;
		pointer-events: none;
	}
	.eq-graph .grid {
		stroke: var(--border);
		stroke-width: 1;
		stroke-dasharray: 2 4;
		vector-effect: non-scaling-stroke;
	}
	.eq-graph .zero {
		stroke: var(--border-strong);
		stroke-width: 1;
		vector-effect: non-scaling-stroke;
	}
	.eq-graph .line {
		fill: none;
		stroke: var(--brand);
		stroke-width: 2.5;
		stroke-linecap: round;
		stroke-linejoin: round;
		vector-effect: non-scaling-stroke;
	}
	.eq-graph .area {
		opacity: 0.6;
		transition: opacity var(--motion-slide) var(--motion-ease-out);
	}
	.eq.playing .eq-graph .area {
		opacity: 1;
	}
	.eq-point {
		position: absolute;
		width: 10px;
		height: 10px;
		translate: -50% -50%;
		border-radius: 50%;
		background: var(--card);
		/* No transition: a point follows its slider at once (`top` would also lay out on every frame). */
		border: 2px solid var(--border-strong);
	}
	.eq-point.changed {
		border-color: var(--brand);
	}

	.eq-faders {
		display: flex;
		flex-direction: column;
		gap: 2px;
		margin-top: 10px;
		padding-left: 8px;
	}
	/* Sets the volume fader apart from the bands above it. */
	.fader-rule {
		margin: 0.25rem 0;
		border: 0;
		border-top: 1px solid var(--border);
	}
	.eq-row {
		display: grid;
		grid-template-columns: 76px minmax(0, 1fr) 56px;
		align-items: center;
		gap: 8px;
	}
	.eq-name {
		display: flex;
		flex-direction: column;
		line-height: 1.2;
	}
	.eq-name .name {
		font-size: 0.75rem;
		font-weight: 500;
		color: var(--foreground);
	}
	.eq-name .hz {
		font-size: 0.75rem;
		color: var(--faint);
	}
	.eq-value {
		text-align: right;
		white-space: nowrap;
		font-family: var(--font-mono);
		font-size: 0.75rem;
		font-weight: 500;
		font-variant-numeric: tabular-nums;
		color: var(--muted-foreground);
	}
	.eq-value.changed {
		color: var(--foreground);
	}

	.eq-fader {
		min-width: 0;
		user-select: none;
	}

	@media (max-width: 520px) {
		.eq {
			--eq-stage: 100px;
		}
		.eq-body {
			grid-template-columns: 22px minmax(0, 1fr);
		}
		.eq-row {
			grid-template-columns: 58px minmax(0, 1fr) 48px;
		}
		.eq-name .hz {
			display: none;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.eq-graph .area {
			transition-duration: 1ms;
		}
	}
</style>
