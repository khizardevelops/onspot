<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * A key that opens the platform's file picker, on Ark UI's FileUpload: the
	 * file input is hidden, the key is onspot's `Button`, and `onpick` gets the
	 * one file chosen, if it is of an accepted type.
	 *
	 *   <FileButton accept="application/json,.json" onpick={restore} loading={restoring}>
	 *     {#snippet icon()}<Upload size={16} />{/snippet}
	 *     Restore .json
	 *   </FileButton>
	 *
	 * Every other prop is Button's (variant, relief, loading, icon, class, aria-*).
	 */
	import type { ComponentProps } from 'svelte';
	import { FileUpload, useFileUpload } from '@ark-ui/svelte/file-upload';
	import Button from './Button.svelte';

	interface Props extends ComponentProps<typeof Button> {
		/** The picker's file types, as the input's `accept` attribute lists them. */
		accept: string;
		/** Called with the chosen file. */
		onpick: (file: File) => void;
	}

	let { accept, onpick, disabled = false, children, ...buttonProps }: Props = $props();

	const fileUpload = useFileUpload(() => ({
		accept,
		maxFiles: 1,
		disabled: !!disabled,
		onFileAccept({ files }) {
			const [file] = files;
			if (!file) return;

			onpick(file);
			// Forget the pick, so choosing the same file again (after a failed restore) counts as a new one.
			queueMicrotask(() => fileUpload().clearFiles());
		}
	}));
</script>

<FileUpload.RootProvider value={fileUpload}>
	{#snippet asChild(rootProps)}
		<div {...rootProps()} class="file-button">
			<FileUpload.Trigger>
				{#snippet asChild(triggerProps)}
					<!-- `children` passed as is: a key without a label is drawn icon-only. -->
					<Button {...triggerProps(buttonProps)} {disabled} {children} />
				{/snippet}
			</FileUpload.Trigger>
			<FileUpload.HiddenInput />
		</div>
	{/snippet}
</FileUpload.RootProvider>

<style>
	/* Ark's root only holds the key and the hidden input: the key sits in its row as if it stood alone. */
	.file-button {
		display: contents;
	}
</style>
