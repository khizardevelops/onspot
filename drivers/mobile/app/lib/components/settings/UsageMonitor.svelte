<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * Settings → Usage: how much of each cloud service's limit or credit is
	 * left, per model or per account as the provider counts it. Each service
	 * leads with its bottom line in takes ("Enough for about 80 more takes
	 * today"), then the meters behind it.
	 */
	import {
		accountsLoadingStore as accountsLoading,
		accountsReadAtStore as accountsReadAt,
		refreshAccountUsageFn as refreshAccountUsage,
		usageClockStore as usageClock,
		usageServicesStore as usageServices,
		type ModelUsage,
		type ServiceUsage,
		type UsageView
	} from '#lib/usage/view.js';
	import { formatAgo } from '#lib/usage/format.js';
	import SettingsSection from '#lib/components/settings/SettingsSection.svelte';
	import SettingSelect from '#lib/components/settings/SettingSelect.svelte';
	import UsageMeterRow from '#lib/components/settings/UsageMeterRow.svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import { AlertTriangle, ExternalLink, Loader2, RefreshCw } from '@lucide/svelte';

	interface Props {
		/** True while the Usage tab is showing; account figures are re-read then. */
		visible: boolean;
	}

	let { visible }: Props = $props();

	/** How the provider counts, after the capability; a device has no limits to explain. */
	const SCOPE_NOTE: Record<ServiceUsage['scope'], string | null> = {
		model: 'limits per model',
		account: 'limits per account',
		local: null
	};

	const hasCloudService = $derived($usageServices.some((service) => service.scope !== 'local'));

	/**
	 * The model each per-model service shows, by capability. A service shows
	 * the model in use until the learner picks another, and goes back to the
	 * model in use whenever Settings switches to a different one.
	 */
	let pickedModels = $state<Record<string, string>>({});
	/** The model in use per capability when last seen; not reactive, only compared. */
	const lastInUse: Record<string, string> = {};

	function modelInUse(service: ServiceUsage): ModelUsage | undefined {
		return service.models.find((model) => model.inUse);
	}

	$effect(() => {
		for (const service of $usageServices) {
			const inUse = modelInUse(service)?.model ?? '';
			const previous = lastInUse[service.capability];
			if (previous !== undefined && previous !== inUse) delete pickedModels[service.capability];
			lastInUse[service.capability] = inUse;
		}
	});

	function shownModel(service: ServiceUsage): ModelUsage | null {
		if (service.models.length === 0) return null;

		const picked = service.models.find((model) => model.model === pickedModels[service.capability]);
		return picked ?? modelInUse(service) ?? service.models[0];
	}

	function pickModel(service: ServiceUsage, model: string): void {
		pickedModels[service.capability] = model;
	}

	/** The model picker's choices; the open list marks the models the current setup uses. */
	function modelOptions(service: ServiceUsage) {
		return service.models.map((model) => ({
			value: model.model,
			label: model.label,
			description: model.inUse ? 'In use' : undefined
		}));
	}

	/** A stable element id from a capability name ("Speech-to-text" → "speech-to-text"). */
	function slugOf(capability: string): string {
		return capability.toLowerCase().replace(/[^a-z0-9]+/g, '-');
	}

	$effect(() => {
		if (visible) void refreshAccountUsage();
	});
</script>

<SettingsSection id="usage" title="Usage and limits">
	<div class="usage-intro">
		<p>
			What each cloud service has left, as its provider counts it.
			{#if $accountsReadAt}Account figures updated {formatAgo($accountsReadAt, $usageClock)}.{/if}
		</p>
		{#if hasCloudService}
			<Button class="small-button shrink-0" disabled={$accountsLoading} onclick={() => void refreshAccountUsage(true)}>
				{#snippet icon()}{#if $accountsLoading}<Loader2 size={16} class="animate-spin" />{:else}<RefreshCw size={16} />{/if}{/snippet}
				Refresh
			</Button>
		{/if}
	</div>

	{#each $usageServices as service (service.capability)}
		{@const shown = shownModel(service)}
		{@const view: UsageView = shown ?? service}
		{@const slug = slugOf(service.capability)}
		{@const scopeNote = SCOPE_NOTE[service.scope]}
		<article class="usage-service" aria-labelledby={`usage-${slug}`}>
			<div class="service-heading">
				<div class="min-w-0">
					<p class="service-capability">{service.capability}{#if scopeNote}{` · ${scopeNote}`}{/if}</p>
					<h3 id={`usage-${slug}`}>
						{service.provider} <span class="service-subject">· {service.subject}</span>
					</h3>
				</div>
				{#if service.models.length > 1 && shown}
					<SettingSelect
						id={`usage-model-${slug}`}
						label={`${service.capability}: showing limits for`}
						options={modelOptions(service)}
						value={shown.model}
						onchange={(model) => pickModel(service, model)}
					/>
				{/if}
			</div>

			{#if shown}
				<p class="meta mt-1">{shown.model}{#if !shown.inUse}{' · not in use'}{/if}</p>
			{/if}

			{#if service.loading}
				<p class="service-line text-muted-foreground"><Loader2 class="size-3.5 animate-spin" /> Reading usage…</p>
			{/if}

			{#if service.error}
				<p class="service-line text-[var(--error)]">
					<AlertTriangle class="mt-0.5 size-3.5 shrink-0" /><span class="break-words">{service.error}</span>
				</p>
			{/if}

			{#if view.estimate}
				<p class="usage-estimate">{view.estimate}</p>
			{/if}

			{#if service.balance}
				<p class="usage-balance">{service.balance}</p>
			{/if}

			{#if view.meters.length > 0}
				<div class="usage-meters">
					{#each view.meters as meter (meter.label)}
						<UsageMeterRow {meter} provider={service.provider} now={$usageClock} />
					{/each}
				</div>
			{/if}

			{#each view.notes as note (note)}
				<p class="usage-note">{note}</p>
			{/each}

			{#if service.dashboard}
				<a class="ink-link settings-link usage-link" href={service.dashboard.url} target="_blank" rel="noreferrer">
					{service.dashboard.label} <ExternalLink size={14} aria-hidden="true" />
				</a>
			{/if}
		</article>
	{/each}
</SettingsSection>

<style>
	/* The intro and Refresh share one row at every width: the button never stretches across a phone. */
	.usage-intro {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
		gap: 0.75rem;
		padding-block: 1rem;
		border-bottom: 1px solid var(--border);
		color: var(--muted-foreground);
		font-size: 0.8125rem;
		line-height: 1.25rem;
		text-wrap: pretty;
	}

	.usage-service {
		padding-block: 1rem;
		border-bottom: 1px solid var(--border);
	}
	.usage-service:last-child {
		border-bottom: 0;
	}

	/* The service on the left, the model picker on the right; the picker drops under it on a phone. */
	.service-heading {
		display: flex;
		flex-wrap: wrap;
		align-items: flex-end;
		justify-content: space-between;
		gap: 0.5rem 1rem;
	}
	.service-capability {
		color: var(--muted-foreground);
		font-size: 0.8125rem;
		line-height: 1.25rem;
	}
	/* neo's theme styles bare headings outside any layer; restore ours. */
	h3 {
		margin: 0;
		font-size: 0.875rem;
		line-height: 1.25rem;
		font-weight: 500;
		overflow-wrap: anywhere;
	}
	.service-subject {
		color: var(--muted-foreground);
		font-weight: 400;
	}

	.service-line {
		display: flex;
		align-items: flex-start;
		gap: 0.375rem;
		margin-top: 0.75rem;
		font-size: 0.8125rem;
		line-height: 1.25rem;
	}

	/* The bottom line in takes: the first thing a learner reads about a service. */
	.usage-estimate {
		margin-top: 0.75rem;
		color: var(--foreground);
		font-size: 0.875rem;
		line-height: 1.375rem;
		text-wrap: pretty;
	}
	.usage-balance {
		margin-top: 0.75rem;
		font-family: var(--font-mono);
		font-size: 0.8125rem;
		font-weight: 500;
		font-variant-numeric: tabular-nums;
	}

	.usage-meters {
		display: grid;
		gap: 0.75rem;
		margin-top: 1rem;
	}

	.usage-note {
		margin-top: 0.75rem;
		color: var(--muted-foreground);
		font-size: 0.8125rem;
		line-height: 1.25rem;
	}
	.usage-link {
		margin-top: 0.75rem;
		font-size: 0.8125rem;
	}
</style>
