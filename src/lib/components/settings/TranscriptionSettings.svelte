<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	import { appSettings } from '#lib/stores/settings.js';
	import { languageData } from '#lib/stores/languageData.js';
	import { groqApiKey } from '#lib/stores/secrets.js';
	import { getLanguage } from '#lib/languages/index.js';
	import { localSttModel } from '#lib/speech/stt/service.js';
	import { formatBytes } from '#lib/utils/bytes.js';
	import SettingRow from '#lib/components/settings/SettingRow.svelte';
	import SecretInput from '#lib/components/settings/SecretInput.svelte';
	import { ExternalLink } from '@lucide/svelte';

	/** Groq's speech-to-text model, named as Groq's model list names it. */
	const GROQ_WHISPER_MODEL = 'whisper-large-v3-turbo';

	const language = $derived(getLanguage($appSettings.targetLanguage));
	const local = $derived($appSettings.sttMode === 'local' && language?.local.stt !== false);
	const model = $derived(language && local ? localSttModel(language.id) : null);
	/** The LLM uses this same key when Groq is its cloud provider. */
	const sharedGroqKey = $derived(
		$appSettings.correctionMode === 'cloud' && $appSettings.llmProvider === 'groq'
	);
</script>

{#if local}
	<!-- The model's repository id and size are figures, in the meta face; its plain name is the label. -->
	<SettingRow
		label="Whisper small"
		hint={$languageData.installed.stt ? 'Installed on this device' : 'Included in the install below'}
	>
		{#if model}
			<span class="meta flex flex-col @md/field-group:items-end">
				<span>{model.label}</span>
				<span>{formatBytes(model.bytes)}</span>
			</span>
		{/if}
	</SettingRow>
{:else}
	<SettingRow
		label="Groq API key"
		for="sttGroqKey"
		hint={sharedGroqKey ? 'The LLM uses this key too while Groq is its provider' : undefined}
	>
		<SecretInput id="sttGroqKey" label="Groq API key" bind:value={$groqApiKey} />
		{#snippet below()}
			<p class="ink-link settings-links mt-2 items-center text-muted-foreground @md/field-group:justify-end">
				<span class="meta">{GROQ_WHISPER_MODEL}</span>
				<a href="https://console.groq.com/keys" target="_blank" rel="noreferrer" class="ink-link settings-link">
					Groq API keys <ExternalLink class="size-3" aria-hidden="true" />
				</a>
			</p>
		{/snippet}
	</SettingRow>
{/if}
