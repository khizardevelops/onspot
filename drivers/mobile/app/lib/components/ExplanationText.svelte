<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->

<script lang="ts">
	/**
	 * The spoken explanation as text, with its learner highlights (the mistake
	 * as said, the correct form, keywords worth remembering), then the follow-up
	 * question. The question's translation stays hidden until the learner asks
	 * for it, so they try to understand it in the target language first.
	 * Highlighted spans are in the target language, so they carry its `lang` and
	 * the serif face the app uses for target-language text. The question's words
	 * show their meanings and can be selected like a transcript's.
	 */
	import { untrack, type ComponentProps } from 'svelte';
	import { separateFollowUp } from '#lib/adapters/llm/index.js';
	import { directionForText, layoutLength } from '#lib/utils/words.js';
	import { fitFontSize, type FitTextOptions } from '#lib/utils/fitText.js';
	import Button from '#lib/components/ui/Button.svelte';
	import Collapsible from '#lib/components/ui/Collapsible.svelte';
	import { Loader2, Pause, Volume2 } from '@lucide/svelte';
	import Transcript from './Transcript.svelte';

	/** Playback of the follow-up question on its own, so it can be heard again without the whole explanation. */
	interface FollowUpAudio {
		playing: boolean;
		loading: boolean;
		onToggle: () => void;
	}

	/** Where the question's word meanings come from, as `Transcript` takes them. */
	type QuestionMeanings = Pick<
		ComponentProps<typeof Transcript>,
		'glosses' | 'requestGlosses' | 'requestPhrase' | 'showPos'
	>;

	interface Props {
		/** Explanation markup (see `adapters/llm/explanation.ts`); an older take's `<ask>` question is left out of it. */
		markup: string;
		/** The follow-up question in the target language (see `followUpQuestion`), or empty. */
		question: string;
		/** The question in the language of instruction, revealed on request; empty when there is none. */
		translation: string;
		/** BCP 47 locale of the target language, e.g. `fr`. */
		targetLocale: string;
		/** Name of the language of instruction, e.g. `English`, for the reveal button. */
		instructionLanguage: string;
		followUpAudio?: FollowUpAudio;
		/** Hover meanings and selection translations for the question; without them it is plain text. */
		questionMeanings?: QuestionMeanings;
		/** Starts with the question's translation shown (Settings → Text size's sample card). */
		translationShown?: boolean;
		class?: string;
	}

	let {
		markup,
		question,
		translation,
		targetLocale,
		instructionLanguage,
		followUpAudio,
		questionMeanings,
		translationShown = false,
		class: className = ''
	}: Props = $props();

	const followUpButtonLabel = $derived.by(() => {
		if (followUpAudio?.loading) return 'Preparing the follow-up question';
		return followUpAudio?.playing ? 'Pause the follow-up question' : 'Play the follow-up question';
	});

	const explanation = $derived(separateFollowUp(markup));
	const questionDirection = $derived(directionForText(question));

	let showTranslation = $state(untrack(() => translationShown));
	const translationId = $props.id();

	/*
	 * Dynamic font size for the follow-up question. Short prompts read large
	 * (up to 1.46× = 22px at the base 15px); long prompts shrink toward the
	 * floor (0.8× = 12px). A container-width measurement is not available
	 * without a ref, so we approximate at 480px (a card at desktop widths).
	 */
	const FOLLOW_UP_FIT: FitTextOptions = {
		min: 12,
		max: 22,
		targetHeight: 90,
		advance: 0.5,
		lineHeight: 1.6
	} as const;
	const FOLLOW_UP_CONTAINER_PX = 480;
	const followUpFontPx = $derived(layoutLength(question) > 0
		? fitFontSize(layoutLength(question), FOLLOW_UP_CONTAINER_PX, FOLLOW_UP_FIT)
		: FOLLOW_UP_FIT.max);
	/** Scale relative to the card's base 15px explanation size. */
	const followUpFontScale = $derived(followUpFontPx / 15);
</script>

<div class="min-w-0">
	{#if explanation.parts.length > 0}
		<p class="explanation-text {className}" data-text-section="explanation" dir="auto">
			{#each explanation.parts as part, position (position)}
				{#if part.highlight}<mark class="learner-highlight" data-highlight={part.highlight} lang={targetLocale} dir={directionForText(part.text)}>{part.text}</mark>{:else}{part.text}{/if}
			{/each}
		</p>
	{/if}

	{#if question}
		<!-- Corner marks (⛶) frame the follow-up, setting it apart from the explanation above it. -->
		<div class="follow-up" class:after-explanation={explanation.parts.length > 0} data-text-section="followUp"
			style:--follow-up-font-scale={followUpFontScale}>
			<div class="flex min-h-6 flex-wrap items-center justify-center gap-x-1.5 gap-y-1">
				<div class="flex items-center gap-1">
					{#if followUpAudio}
						<Button
							variant="text"
							class="track-play"
							aria-label={followUpButtonLabel}
							title={followUpButtonLabel}
							aria-busy={followUpAudio.loading}
							onclick={followUpAudio.onToggle}
						>
							{#snippet icon()}
								{#if followUpAudio.loading}<Loader2 size={15} class="animate-spin" />{:else if followUpAudio.playing}<Pause size={15} />{:else}<Volume2 size={15} />{/if}
							{/snippet}
						</Button>
					{/if}
					<p class="follow-up-label">Follow-up</p>
				</div>
				<!-- Beside the label it belongs to, centred with it. -->
				{#if translation}
					<span class="follow-up-dot" aria-hidden="true">·</span>
					<button type="button" class="pencil-link" aria-expanded={showTranslation} aria-controls={translationId} onclick={() => (showTranslation = !showTranslation)}>
						{showTranslation ? `Hide ${instructionLanguage}` : `Show ${instructionLanguage}`}
					</button>
				{/if}
			</div>
			<p
				class="follow-up-question {className}"
				class:rtl={questionDirection === 'rtl'}
				dir={questionDirection}
				lang={targetLocale}
			>
				{#if questionMeanings}<Transcript text={question} {...questionMeanings} />{:else}{question}{/if}
			</p>
			{#if translation}
				<Collapsible open={showTranslation} id={translationId}>
					<p class="follow-up-translation {className}" dir="auto">{translation}</p>
				</Collapsible>
			{/if}
		</div>
	{/if}
</div>

<style>
	/* Each at the card's explanation size times the learner's own size for it (Settings → Text size). */
	.explanation-text {
		font-size: calc(1em * var(--text-scale-explanation, 1));
	}
	.follow-up-question,
	.follow-up-translation {
		/* Combines the learner's text-size preference with the length-based dynamic scale.
		   --follow-up-font-scale: shorter question → larger; longer → smaller (12–22px range). */
		font-size: calc(1em * var(--text-scale-follow-up, 1) * var(--follow-up-font-scale, 1));
	}
	/* The translation is a gloss of the question, not a second question: smaller, under it. */
	.follow-up-translation {
		font-size: calc(1em * var(--text-scale-follow-up, 1) * var(--follow-up-font-scale, 1) * var(--follow-up-gloss-ratio));
		--follow-up-gloss-ratio: 0.78;
	}

	/* Ink stays the foreground colour on every tint, so contrast never depends on the highlight. */
	.learner-highlight {
		padding: 0 0.2em;
		border-radius: 0.3em;
		background: transparent;
		color: var(--foreground);
		font-family: var(--font-serif);
		box-decoration-break: clone;
		-webkit-box-decoration-break: clone;
	}

	/*
	 * An Arabic-script word keeps the Arabic-script face (`--font-arabic-script`)
	 * and an upright style with room for its dots; the face also backs every UI
	 * stack, so a word is never shaped from two fonts.
	 */
	.learner-highlight[dir='rtl'] {
		font-family: var(--font-arabic-script);
		line-height: 1.75;
	}

	/*
	 * A phrase in the other direction from its paragraph (French in an Urdu
	 * explanation, Persian in an English one) moves to the next line whole. As
	 * an inline run it wrapped from one line's left end to the next line's right
	 * end, so "je" sat on one line and "parle français ici" on the next, with
	 * Urdu words between the halves of one struck phrase. A phrase longer than
	 * the line still wraps, inside its own box.
	 */
	.explanation-text:dir(rtl) .learner-highlight:dir(ltr),
	.explanation-text:dir(ltr) .learner-highlight:dir(rtl) {
		display: inline-block;
		max-width: 100%;
		text-indent: 0;
	}

	/* What the learner said wrongly, marked like a correction's original in the Feedback panel. */
	.learner-highlight[data-highlight='wrong'] {
		background: var(--error-soft);
		text-decoration: line-through;
		text-decoration-color: var(--error);
		text-decoration-thickness: 1.5px;
	}

	.learner-highlight[data-highlight='right'] {
		background: var(--good-soft);
		font-weight: 600;
	}

	.learner-highlight[data-highlight='key'] {
		background: var(--brand-soft);
		font-weight: 600;
	}

	/*
	 * The follow-up is the learner's next prompt: framed by four corner marks,
	 * like a viewfinder (⛶), joined by a faint dotted line, in the
	 * target-language face. Marks and dots are background lines, so they take
	 * no room; the dots stop short of the corners, which stay the accent.
	 * Everything inside is centred, like a prompt card.
	 */
	.follow-up {
		text-align: center;
		--mark: color-mix(in srgb, var(--brand) 60%, transparent);
		--mark-arm: 12px;
		--mark-stroke: 1.5px;
		--dot: color-mix(in srgb, var(--brand) 32%, transparent);
		--dot-gap: 4px;
		--dot-span: calc(100% - 2 * (var(--mark-arm) + var(--dot-gap)));
		--dots-across: repeating-linear-gradient(to right, var(--dot) 0 1.5px, transparent 1.5px 5px);
		--dots-down: repeating-linear-gradient(to bottom, var(--dot) 0 1.5px, transparent 1.5px 5px);
		padding: 0.5rem 0.75rem 0.625rem;
		background:
			var(--dots-across) top center / var(--dot-span) 1px,
			var(--dots-across) bottom center / var(--dot-span) 1px,
			var(--dots-down) left center / 1px var(--dot-span),
			var(--dots-down) right center / 1px var(--dot-span),
			linear-gradient(var(--mark), var(--mark)) top left / var(--mark-arm) var(--mark-stroke),
			linear-gradient(var(--mark), var(--mark)) top left / var(--mark-stroke) var(--mark-arm),
			linear-gradient(var(--mark), var(--mark)) top right / var(--mark-arm) var(--mark-stroke),
			linear-gradient(var(--mark), var(--mark)) top right / var(--mark-stroke) var(--mark-arm),
			linear-gradient(var(--mark), var(--mark)) bottom left / var(--mark-arm) var(--mark-stroke),
			linear-gradient(var(--mark), var(--mark)) bottom left / var(--mark-stroke) var(--mark-arm),
			linear-gradient(var(--mark), var(--mark)) bottom right / var(--mark-arm) var(--mark-stroke),
			linear-gradient(var(--mark), var(--mark)) bottom right / var(--mark-stroke) var(--mark-arm);
		background-repeat: no-repeat;
	}
	.follow-up.after-explanation {
		margin-top: 0.75rem;
	}
	.follow-up-dot {
		color: var(--faint);
	}
	.follow-up-label {
		font-size: 0.6875rem;
		font-weight: 600;
		letter-spacing: 0.12em;
		text-transform: uppercase;
		color: color-mix(in srgb, var(--foreground) 62%, var(--muted-foreground));
	}
	.follow-up-question.rtl {
		font-family: var(--font-arabic-script);
		font-style: normal;
	}

	.follow-up-question {
		font-family: var(--font-serif);
		font-style: italic;
		color: var(--foreground);
	}
	.follow-up-translation {
		padding-top: 0.25rem;
		color: color-mix(in srgb, var(--foreground) 62%, var(--muted-foreground));
	}
	/* The translation's frame: a pixel all round and a line's room under it, the spacing the card was drawn with. */
	.follow-up :global(.ui-collapsible) {
		border: 1px solid transparent;
	}
	.follow-up :global(.ui-collapsible-content) {
		padding-bottom: 0.625rem;
	}
</style>
