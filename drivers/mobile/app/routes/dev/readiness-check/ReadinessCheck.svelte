<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * Development readout for L3: asks the Rust core for the offline-support
	 * verdict of French and Persian and renders the same badge text the
	 * Processing section shows. Mounted only in dev, on /dev/readiness-check/;
	 * the production bundle contains none of it.
	 */
	import { onMount } from 'svelte';
	import { getCoreClient } from '#lib/core-client/client.js';
	import { languageReadinessCore } from '#lib/core-client/language.js';
	import type { OfflineReadiness } from '#lib/core-client/bindings/OfflineReadiness.js';

	type Row = { code: string; name: string; readiness: OfflineReadiness | null };

	let rows = $state<Row[]>([
		{ code: 'fr', name: 'French', readiness: null },
		{ code: 'fa', name: 'Persian', readiness: null }
	]);
	let status = $state<'idle' | 'running' | 'pass' | 'fail' | 'skipped'>('idle');
	let detail = $state('');

	/** The badge text for a verdict, mirroring ProcessingSection. */
	function badgeFor(readiness: OfflineReadiness): string {
		if (readiness.stt.status === 'ready' && readiness.tts.status === 'ready') return 'Offline complete';
		if (readiness.stt.status === 'blocked') return 'Missing: local STT model';
		return 'Missing: local read-back';
	}

	onMount(() => {
		if (!import.meta.env.DEV) {
			status = 'skipped';
			return;
		}
		status = 'running';

		void (async () => {
			try {
				await getCoreClient();
				for (const row of rows) {
					row.readiness = await languageReadinessCore(row.code);
				}
				const french = rows.find((row) => row.code === 'fr')?.readiness;
				const persian = rows.find((row) => row.code === 'fa')?.readiness;
				if (!french || !persian) throw new Error('a verdict was not returned');

				const frenchOk = french.stt.status === 'ready' && french.tts.status === 'ready';
				const persianOk = persian.stt.status === 'blocked' && !persian.complete;
				if (!frenchOk || !persianOk) {
					throw new Error(
						`unexpected verdicts: fr=${badgeFor(french)} fa=${badgeFor(persian)}`
					);
				}
				status = 'pass';
				detail = `fr: ${badgeFor(french)} · fa: ${badgeFor(persian)}`;
			} catch (error) {
				status = 'fail';
				detail = error instanceof Error ? error.message : String(error);
			}
		})();
	});
</script>

<aside data-readiness-check={status} data-readiness-detail={detail}>
	<strong>offline readiness</strong>
	{#each rows as row}
		<p>
			{row.code} · {row.name} ·
			{#if row.readiness}
				<span data-badge={row.code}>{badgeFor(row.readiness)}</span>
			{:else}
				checking…
			{/if}
		</p>
	{/each}
	<p>{detail}</p>
</aside>