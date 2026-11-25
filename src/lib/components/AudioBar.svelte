<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * The transport for the take's track that is playing: play or pause, which
	 * track it is, where in it, the speed and the loop. It sits at the foot of
	 * the take's card, so its keys are the card's own flat keys, not a coloured
	 * disc, and it keeps to one line on a phone.
	 */
	import {
		audioPlayer,
		seek,
		toggleLoop,
		togglePlay
	} from '#lib/stores/audio.js';
	import { formatClock } from '#lib/utils/clock.js';
	import Button from '#lib/components/ui/Button.svelte';
	import { Toggle } from '@ark-ui/svelte/toggle';
	import { Loader2, Pause, Play, Repeat } from '@lucide/svelte';
	import PlaybackSpeed from './PlaybackSpeed.svelte';
	import Slider from './ui/Slider.svelte';

	interface Props {
		attemptId: string;
	}

	let { attemptId }: Props = $props();

	const active = $derived($audioPlayer.track?.attemptId === attemptId);

	const KIND_LABEL: Record<string, string> = {
		said: 'You said',
		corrected: 'Correct version',
		explanation: 'Explanation',
		followUp: 'Follow-up question',
		recording: 'Your recording',
		correction: 'Correction audio',
		segment: 'Sentence'
	};

</script>

{#if active && $audioPlayer.track}
	{@const track = $audioPlayer.track}
	<!-- No aria-live here: the clock below changes several times a second. -->
	<div class="audio-bar flex items-center gap-x-3 border-t pt-3">
		<Button
			variant="text"
			class="audio-play"
			aria-label={$audioPlayer.loading ? 'Preparing audio' : $audioPlayer.playing ? 'Pause' : 'Play'}
			aria-busy={$audioPlayer.loading}
			disabled={$audioPlayer.loading}
			onclick={togglePlay}
		>
			{#snippet icon()}
				{#if $audioPlayer.loading}
					<Loader2 size={16} class="animate-spin" />
				{:else if $audioPlayer.playing}
					<Pause size={16} />
				{:else}
					<Play size={16} />
				{/if}
			{/snippet}
		</Button>

		<!-- Phones: the card's section already says which track this is; screen readers still hear it. -->
		<span class="shrink-0 text-xs font-medium max-sm:sr-only">
			{track.kind === 'segment' && track.segmentIndex !== undefined
				? `Sentence ${track.segmentIndex + 1}`
				: (KIND_LABEL[track.kind] ?? 'Audio')}
		</span>

		<!-- Until the track's length is known there is nowhere to seek to: the slider waits, disabled, on a 1 s scale. -->
		<Slider
			variant="seek"
			class="min-w-16 flex-1"
			label="Seek"
			min={0}
			max={$audioPlayer.duration || 1}
			step={0.01}
			value={$audioPlayer.currentTime}
			valueText={formatClock}
			disabled={!$audioPlayer.duration}
			onValueChange={seek}
		/>
		<span class="meta shrink-0">
			{formatClock($audioPlayer.currentTime)} / {formatClock($audioPlayer.duration)}
		</span>

		<div class="flex shrink-0 items-center gap-0.5">
			<PlaybackSpeed />
			<!-- Drawn like the speed key beside it, not as one of the card's flat keys. -->
			<Toggle.Root
				aria-label="Loop"
				class="grid size-7 place-items-center rounded border border-transparent {$audioPlayer.loop
					? 'bg-[var(--well)] text-foreground'
					: 'text-muted-foreground hover:bg-[var(--control-hover)]'}"
				bind:pressed={() => $audioPlayer.loop, toggleLoop}
			>
				<Repeat size={14} />
			</Toggle.Root>
		</div>
	</div>
{/if}

<style>
	/* The card's own flat key, as its tracks' play keys are drawn. */
	.audio-bar :global(.ui-button.audio-play) {
		flex-shrink: 0;
		width: 28px;
		height: 28px;
		padding: 0;
		color: var(--brand);
	}
	/* A fingertip needs more than the 28px a pointer does. */
	@media (pointer: coarse) {
		.audio-bar :global(.ui-button.audio-play) {
			width: var(--touch-target);
			height: var(--touch-target);
		}
	}
</style>
