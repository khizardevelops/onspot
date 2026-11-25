<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * One limit of one service: what is left, a gauge that empties as it is
	 * used, and where the figures came from. The gauge is a pencil line; it
	 * only takes a status colour once the limit runs low.
	 */
	import type { UsageMeter } from '#lib/usage/types.js';
	import { formatAgo, formatAmount, formatReset } from '#lib/usage/format.js';
	import Progress from '#lib/components/ui/Progress.svelte';

	interface Props {
		meter: UsageMeter;
		/** Provider name, for "Live from Groq". */
		provider: string;
		now: number;
	}

	let { meter, provider, now }: Props = $props();

	/** Below these shares left, the gauge and its figure turn amber, then red. */
	const LOW_SHARE = 0.25;
	const CRITICAL_SHARE = 0.1;

	const GAUGE_COLOR = {
		plenty: 'var(--muted-foreground)',
		low: 'var(--warn)',
		critical: 'var(--error)'
	} as const;

	const remaining = $derived(Math.max(0, meter.limit - meter.used));
	const remainingShare = $derived(meter.limit > 0 ? remaining / meter.limit : 0);
	const remainingText = $derived(formatAmount(remaining, meter.unit));
	const limitText = $derived(formatAmount(meter.limit, meter.unit));

	const level = $derived.by(() => {
		if (remainingShare < CRITICAL_SHARE) return 'critical';
		if (remainingShare < LOW_SHARE) return 'low';
		return 'plenty';
	});

	/**
	 * Where the figures came from, when it is not the device's own count: the
	 * service's note already explains counting, so repeating it under every
	 * meter would only bury the readings that come from the provider.
	 */
	const provenance = $derived.by(() => {
		const seen = meter.observedAt ? `, ${formatAgo(meter.observedAt, now)}` : '';
		if (meter.usedSource === 'account') return `From your ${provider} account${seen}`;
		if (meter.usedSource === 'live') return `Live from ${provider}${seen}`;
		if (meter.usedSource === 'reported') return `Reported by ${provider} when it refused a call${seen}`;
		return meter.limitSource === 'reported' ? `Limit reported by ${provider}` : null;
	});

	const timing = $derived(
		meter.resetsAt && meter.used > 0 ? `Refills ${formatReset(meter.resetsAt, now)}` : meter.span
	);
	const caption = $derived(provenance ? `${provenance} · ${timing}` : timing);
</script>

<div class="usage-meter" data-level={level}>
	<p class="meter-label">{meter.label}</p>
	<p class="meter-figures">
		<span class="meter-remaining">{remainingText}</span> of {limitText} left
	</p>
	<Progress
		class="meter-gauge"
		value={remainingShare * 100}
		height="4px"
		color={GAUGE_COLOR[level]}
		aria-label={`${meter.label}: ${remainingText} of ${limitText} left`}
	/>
	<p class="meter-caption">{caption}</p>
</div>

<style>
	/* Label and figures share a line; the figures keep to the right edge, so each meter's numbers line up. */
	.usage-meter {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		align-items: baseline;
		column-gap: 0.75rem;
	}

	.meter-label {
		font-size: 0.875rem;
		line-height: 1.25rem;
		font-weight: 500;
	}

	.meter-figures {
		color: var(--muted-foreground);
		font-family: var(--font-mono);
		font-size: 0.75rem;
		line-height: 1rem;
		font-variant-numeric: tabular-nums;
		text-align: right;
	}
	.meter-remaining {
		color: var(--foreground);
		font-size: 0.8125rem;
		font-weight: 500;
	}
	.usage-meter[data-level='low'] .meter-remaining {
		color: var(--warn);
	}
	.usage-meter[data-level='critical'] .meter-remaining {
		color: var(--error);
	}

	.usage-meter > :global(.meter-gauge) {
		grid-column: 1 / -1;
		margin-top: 0.375rem;
	}

	.meter-caption {
		grid-column: 1 / -1;
		margin-top: 0.25rem;
		color: var(--muted-foreground);
		font-size: 0.75rem;
		line-height: 1rem;
	}
	.meter-caption::first-letter {
		text-transform: uppercase;
	}
</style>
