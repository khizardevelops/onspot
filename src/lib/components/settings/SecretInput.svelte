<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * An API key or a password: Ark UI's PasswordInput in onspot's text field,
	 * hidden until its reveal key is pressed. The reveal key keeps the focus in
	 * the field (Ark), is named for screen readers and says whether the key is
	 * showing (`aria-pressed`). Keys are typed in a monospace face, character by
	 * character, and never offered to the browser's password manager.
	 */
	import { PasswordInput } from '@ark-ui/svelte/password-input';
	import { Eye, EyeOff } from '@lucide/svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import TextField from '#lib/components/ui/TextField.svelte';
	import { CONTROL_WIDTH_CLASS } from './SettingRow.svelte';

	interface Props {
		id: string;
		value: string;
		placeholder?: string;
		/** Accessible name of the reveal toggle's subject, e.g. "Groq API key". */
		label: string;
		/** Id of a message under the field that describes a problem with the key; marks the field invalid. */
		errorId?: string;
	}

	let { id, value = $bindable(), placeholder = 'Paste your key', label, errorId }: Props = $props();

	let visible = $state(false);
</script>

<PasswordInput.Root
	class="secret-input {CONTROL_WIDTH_CLASS}"
	ids={{ input: id }}
	bind:visible
	ignorePasswordManagers
	invalid={errorId !== undefined}
	translations={{ visibilityTrigger: () => `Show ${label}` }}
>
	<TextField {id}>
		{#snippet control()}
			<PasswordInput.Input bind:value {placeholder} autocomplete="off" aria-describedby={errorId} />
		{/snippet}
		{#snippet after()}
			<PasswordInput.VisibilityTrigger>
				{#snippet asChild(triggerProps)}
					<Button {...triggerProps()} variant="text" lamp aria-pressed={visible}>
						{#snippet icon()}
							<PasswordInput.Indicator>
								<EyeOff size={16} />
								{#snippet fallback()}<Eye size={16} />{/snippet}
							</PasswordInput.Indicator>
						{/snippet}
					</Button>
				{/snippet}
			</PasswordInput.VisibilityTrigger>
		{/snippet}
	</TextField>
</PasswordInput.Root>

<style>
	/* The root is Ark's element, so these reach it by its class; the input inherits the face. */
	:global(.secret-input) {
		font-family: var(--font-mono);
		font-size: 0.8125rem;
	}
	:global(.secret-input input::placeholder) {
		font-family: var(--font-sans);
	}
</style>
