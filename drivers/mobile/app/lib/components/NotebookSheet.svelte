<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * A page's one primary sheet: a ruled exercise-book page cut from the
	 * attempt card's stock, held to the desk by the masking tape. The tape is
	 * the app's signature, so a page has one of these at most. History writes
	 * its index on it; Insights its notes.
	 *
	 * What goes on it sits on the rules: give every line `line-height:
	 * var(--rule-gap)` and keep vertical space in whole rules. With `margin`,
	 * the sheet draws an exercise book's red margin line and leaves the column
	 * left of it to the page: lay the content out on two columns,
	 * `var(--sheet-margin)` and the rest, `var(--sheet-margin-gap)` apart, or
	 * start a block of text past the line with `.sheet-text`.
	 *
	 * The plain things every sheet says (a heading, a line of note, a row of
	 * keys) have classes here: `.sheet-heading`, `.sheet-note`, `.sheet-actions`.
	 */
	import type { Snippet } from 'svelte';

	interface Props {
		/** Draw the red margin line and leave the column left of it to the page (dates, take numbers). */
		margin?: boolean;
		/** Classes for the sheet's width and place on the page. */
		class?: string;
		children: Snippet;
	}

	let { margin = false, class: className = '', children }: Props = $props();
</script>

<div class="notebook-sheet {className}" class:has-margin={margin}>
	<span class="masking-tape" aria-hidden="true"></span>
	{@render children()}
</div>

<style>
	/*
	 * The attempt card's index-card stock and rules (AttemptCard.svelte), copied
	 * because that card is not to change: warm card, a fine hairline, edges a
	 * little darker with age, faint blue lines and a red rule.
	 */
	.notebook-sheet {
		--index-card: #fffdf7;
		--index-hairline: rgb(120 100 70 / 0.14);
		--index-edge: rgb(139 100 50 / 0.07);
		--index-rule: rgb(110 140 185 / 0.17);
		--index-red-rule: rgb(214 88 80 / 0.5);
		--index-highlight: transparent;
		/* One ruled line, as on the attempt card. */
		--rule-gap: 1.75rem;
		/* Each rule is drawn this far above its line's foot, just under the letters, so text sits on it. */
		--rule-lift: 5px;
		--sheet-padding-inline: 1.5rem;
		/* No margin column unless asked for. */
		--sheet-margin: 0px;
		--sheet-margin-gap: 0px;

		position: relative;
		/* A blank rule above the first line and below the last, as on a fresh page. */
		padding: var(--rule-gap) var(--sheet-padding-inline);
		border-radius: 6px;
		background-color: var(--index-card);
		background-image:
			repeating-linear-gradient(
				to bottom,
				transparent 0 calc(var(--rule-gap) - 1px),
				var(--index-rule) calc(var(--rule-gap) - 1px) var(--rule-gap)
			),
			var(--paper-key, none);
		background-size: auto, var(--paper-key-size, cover);
		background-position: 0 calc(-1 * var(--rule-lift)), 0 0;
		background-blend-mode: normal, var(--key-blend);
		box-shadow:
			inset 0 1px 0 var(--index-highlight),
			inset 0 0 0 1px var(--index-hairline),
			inset 0 0 36px var(--index-edge),
			var(--shadow-sheet);
	}

	:global([data-theme='dark']) .notebook-sheet {
		/* Clearly above the dark paper, with a lit top edge where a shadow cannot show. */
		--index-card: #2b2721;
		--index-hairline: rgb(255 240 215 / 0.13);
		--index-edge: rgb(0 0 0 / 0.45);
		--index-rule: rgb(170 190 225 / 0.11);
		--index-red-rule: rgb(232 120 108 / 0.55);
		--index-highlight: rgb(255 245 225 / 0.1);
	}

	/* The margin column is the page's: the text starts past the red line. */
	.has-margin {
		--sheet-margin: 7rem;
		--sheet-margin-gap: 1rem;
		padding-left: 0;
	}

	.has-margin::before {
		content: '';
		position: absolute;
		top: 0;
		bottom: 0;
		left: var(--sheet-margin);
		width: 1.5px;
		background-color: var(--index-red-rule);
		pointer-events: none;
	}

	/* Text that starts past the red margin line. */
	.notebook-sheet :global(.sheet-text) {
		padding-left: calc(var(--sheet-margin) + var(--sheet-margin-gap));
	}

	/* A sheet's own heading ("No sessions yet"), written in the reading face. */
	.notebook-sheet :global(.sheet-heading) {
		font-family: var(--font-serif);
		font-size: 1rem;
		font-weight: 500;
		line-height: var(--rule-gap);
	}

	/* A line of note under it: loading, a message, what to do next. */
	.notebook-sheet :global(.sheet-note) {
		color: var(--muted-foreground);
		font-size: 0.875rem;
		line-height: var(--rule-gap);
		text-wrap: pretty;
	}

	/* Keys take two rules; two wrapped rows of touch-sized keys take three. */
	.notebook-sheet :global(.sheet-actions) {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.75rem 0.5rem;
		min-height: calc(2 * var(--rule-gap));
	}

	/* A phone keeps the red line near the edge; dates move onto their own lines. */
	@media (max-width: 639.98px) {
		.notebook-sheet {
			--sheet-padding-inline: 1rem;
		}

		.has-margin {
			--sheet-margin: 1.25rem;
			--sheet-margin-gap: 0.75rem;
		}
	}
</style>
