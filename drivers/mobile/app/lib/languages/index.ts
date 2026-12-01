// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * Supported-language registry (driver view).
 *
 * The single source of truth for the language catalog is the Rust core:
 * `crates/onspot-language/assets/catalog.json`. This file and `voices.ts`
 * consume the generated `./catalog.generated.ts` (rebuild with
 * `bun run catalog:export`); nothing here hand-writes capability facts.
 *
 * Rules carried from the model lab (see .agents/handoff):
 * - No model is listed as approved until a human has tested its output and the
 *   evidence file exists under `docs/`.
 * - A language with `approval.status !== 'approved'` is not shown to users of
 *   production builds (see `OFFERED_LANGUAGES`; dev builds show only candidates
 *   an explicit opt-in list names, so they can be tested).
 * - Nothing here is hosted by the app. Every entry is a download descriptor;
 *   the bytes are fetched from the public model hosts by the user's device.
 */

import {
	LANGUAGES as CATALOG_LANGUAGES,
	INSTRUCTION_LANGUAGES as CATALOG_INSTRUCTION_LANGUAGES,
	DEFAULT_LANGUAGE_ID as CATALOG_DEFAULT_LANGUAGE_ID,
	VOICES_BY_LANGUAGE
} from './catalog.generated';

export interface LanguageApproval {
	status: 'approved' | 'candidate';
	/** What kind of test approved this entry. */
	by: string;
	/** Date of the test (ISO day). */
	at: string;
	/** Tracked evidence, relative to the repo root. */
	evidence: string;
}

/**
 * Optional studio-style tone fixes for a local voice, applied to its PCM
 * before its level is evened out with every other voice's
 * (`utils/audioEffects.ts`). All values are deliberately declarative so a
 * voice can be tuned without touching the DSP code.
 *
 * The learner can nudge the bands and the volume further in Settings →
 * Advanced; that tuning is stored per voice (`VoiceTuning`) and layered on
 * top of these approved defaults.
 */
export interface AudioProcessingProfile {
	/** Low-shelf used to add or remove weight. */
	lowShelf: { frequency: number; gainDb: number };
	/** Peaking band in the low mids, where a voice sounds warm or boxy. */
	body: { frequency: number; gainDb: number; q: number };
	/** Peaking band around speech presence. */
	presence: { frequency: number; gainDb: number; q: number };
	/** High-shelf EQ used to restore consonants that the voice dulls. */
	highShelf: { frequency: number; gainDb: number };
	/** Compressor that evens out the voice's own dynamics; `null` skips compression. */
	dynamics: { threshold: number; knee: number; ratio: number; attack: number; release: number } | null;
}

/** Per-voice learner adjustments, layered on top of the approved profile. */
export interface VoiceTuning {
	/** Louder or softer than the shared loudness every voice is brought to, in dB. */
	volumeDb: number;
	bassDb: number;
	bodyDb: number;
	presenceDb: number;
	trebleDb: number;
}

export const NEUTRAL_TUNING: VoiceTuning = {
	volumeDb: 0,
	bassDb: 0,
	bodyDb: 0,
	presenceDb: 0,
	trebleDb: 0
};

export function isNeutralTuning(tuning: VoiceTuning): boolean {
	return (
		tuning.volumeDb === 0 &&
		tuning.bassDb === 0 &&
		tuning.bodyDb === 0 &&
		tuning.presenceDb === 0 &&
		tuning.trebleDb === 0
	);
}

/** The Whisper weights as each STT engine needs them (see `src/lib/speech/stt/`). */
export interface SttModels {
	/** ggml file from whisper.cpp's Hugging Face repo, for the native desktop/Android engine. */
	whisperCpp: { file: string; url: string; sha256: string; bytes: number };
	/** Transformers.js repo, for the browser engine. */
	transformers: { repo: string; dtype: string; bytes: number };
}

/**
 * Whisper-small. Every language uses these multilingual weights; only the
 * decoder language changes, so a model downloaded for one language serves all.
 */
const WHISPER_SMALL: SttModels = {
	// q5_1: same accuracy as the q4 ONNX build in 190 MB (docs/benchmarks/stt.md).
	whisperCpp: {
		file: 'ggml-small-q5_1.bin',
		url: 'https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin',
		sha256: 'ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb',
		bytes: 190_085_487
	},
	transformers: { repo: 'onnx-community/whisper-small', dtype: 'q4', bytes: 299_000_000 }
};

export interface LanguageStt {
	models: SttModels;
	/** Language name Whisper expects, e.g. `french`. */
	decoderLanguage: string;
	/** ISO 639-1 code, e.g. `fr`. */
	code: string;
	approval: LanguageApproval;
}

/**
 * How a voice turns text into speech. All three run in the lazy on-device
 * voice worker (`speech/tts/local/`).
 *   piper       rhasspy Piper VITS on onnxruntime-web; eSpeak G2P (the voice config names
 *               the eSpeak voice)
 *   piper-plus  piper-plus VITS on onnxruntime-web; OpenJTalk (jpreprocess) G2P compiled to
 *               WASM, with pitch-accent prosody features — Japanese
 *   supertonic  Supertonic 3 on the prebuilt sherpa-onnx runtime; one shared model speaks
 *               31 languages with its own text front end
 */
export type VoiceEngine = 'piper' | 'piper-plus' | 'supertonic';

/** What every on-device voice has, whatever its engine. */
interface VoiceCommon {
	id: string;
	name: string;
	downloadSize: string;
	/**
	 * Approximate download size in bytes, used for the combined progress bar.
	 * Includes what the voice shares with others (a phonemizer, the Supertonic model).
	 */
	downloadBytes: number;
	/** Path inside `rhasspy/piper-voices` of a short recording, to audition the voice without downloading it. */
	samplePath?: string;
	/** `null` leaves the raw model output untouched. */
	processing: AudioProcessingProfile | null;
	approval: LanguageApproval;
}

export interface PiperVoice extends VoiceCommon {
	engine: 'piper';
	/** Path inside `rhasspy/piper-voices`. */
	voicePath: string;
}

export interface PiperPlusVoice extends VoiceCommon {
	engine: 'piper-plus';
	/** The ONNX file's full URL (its `config.json` sits beside it). */
	voicePath: string;
	/** The `language_id_map` key the voice is driven with, e.g. `ja`. */
	modelLanguage: string;
}

export interface SupertonicVoice extends VoiceCommon {
	engine: 'supertonic';
	/** The language Supertonic speaks it in (its `lang` option), e.g. `fr`. */
	language: string;
	/** The preset voice style, as its speaker id in `voice.bin` (0–9). */
	style: number;
}

/** An on-device voice; `engine` says which fields it has. */
export type LanguageVoice = PiperVoice | PiperPlusVoice | SupertonicVoice;

/**
 * How much of a language language models have read, judged by its share of
 * the web: `high` from 1 % of Common Crawl's pages, `medium` from 0.1 %, `low`
 * below. The less text, the weaker a smaller model is at it, so onspot gives
 * less-resourced languages only its strongest models (`automaticModels`).
 */
export type LanguageResourceLevel = 'high' | 'medium' | 'low';

/** From this share of Common Crawl's pages (percent), a language is well resourced. */
const WELL_RESOURCED_WEB_PERCENT = 1;

/** Below this share, a language is low resourced. */
const LOW_RESOURCED_WEB_PERCENT = 0.1;

/**
 * The resource level of a language with this share of the web.
 *
 * @param webTextPercent The language's share of Common Crawl's pages, in percent.
 * @returns `high`, `medium` or `low`.
 */
export function resourceLevelOf(webTextPercent: number): LanguageResourceLevel {
	if (webTextPercent >= WELL_RESOURCED_WEB_PERCENT) return 'high';
	if (webTextPercent >= LOW_RESOURCED_WEB_PERCENT) return 'medium';
	return 'low';
}

/**
 * How the language is written, which decides how transcripts are split into
 * clickable words and sentences.
 *   spaced    words are separated by spaces (French, Persian)
 *   unspaced  no spaces between words; split with `Intl.Segmenter` (Japanese)
 */
export type WritingSystem = 'spaced' | 'unspaced';

/** The text direction target-language content is laid out in. */
export type TextDirection = 'ltr' | 'rtl';

/**
 * Which engines this language can use on the device. Cloud-only languages keep
 * the same cloud pipeline but do not expose a local STT/TTS download, usually
 * because no local model has passed the human quality gates yet.
 */
export interface LanguageLocalEngines {
	stt: boolean;
	tts: boolean;
	/** The local OpenAI-compatible correction server. */
	correction: boolean;
}

export interface LanguageDefinition {
	/** ISO 639-1 code, stored in settings and used as the DB key. */
	id: string;
	/** BCP 47 locale for `Intl.Segmenter` and similar APIs. */
	locale: string;
	writing: WritingSystem;
	/** Text direction for the target language's own text. */
	direction: TextDirection;
	/** The Unicode scripts its letters are written in, as `\p{Script=…}` names them. */
	scripts: readonly string[];
	/** English name, e.g. `French`. */
	name: string;
	/** Endonym shown under the English name, e.g. `Français`. */
	nativeName: string;
	/** Share of the web in this language, in percent of pages (Common Crawl CC-MAIN-2026-43). */
	webTextPercent: number;
	approval: LanguageApproval;
	stt: LanguageStt;
	/** The voice a new learner hears (its voices are listed in `./voices.ts`); empty when it has none. */
	defaultVoice: string;
	/** Short sentence in the target language used by the Settings voice preview. */
	preview: string;
	/** The local engines offered for this language (cloud-only languages disable all three). */
	local: LanguageLocalEngines;
}

/**
 * Every language a learner can study, expanded from the Rust core catalog.
 * The hand-authored facts live in `crates/onspot-language/assets/catalog.json`;
 * this file only re-exports what the generator produced.
 */
export const LANGUAGES: readonly LanguageDefinition[] = CATALOG_LANGUAGES;

/** The Unicode scripts a known language is written in (`\p{Script=…}` names), or undefined for an unknown code. */
export function writingScriptsOf(languageId: string): readonly string[] | undefined {
	return CATALOG_LANGUAGES.find((language) => language.id === languageId)?.scripts;
}

/** A known language's ISO 639-1 code from the English name the prompts use ("Persian" → `fa`). */
export function languageIdByName(name: string): string | undefined {
	return CATALOG_LANGUAGES.find((language) => language.name === name)?.id;
}

/**
 * A language the app teaches in: the learner reads and hears explanations,
 * translations and word meanings in it. The model writes it, so any language
 * it writes well can be offered; the target language is never one of them for
 * its own learners.
 */
export interface InstructionLanguage {
	/** ISO 639-1 code, stored in settings. */
	id: string;
	/** English name, as the prompts name it, e.g. `Spanish`. */
	name: string;
	/** Endonym, e.g. `Español`. */
	nativeName: string;
	/** Share of the web in this language, in percent of pages (Common Crawl CC-MAIN-2026-43). */
	webTextPercent: number;
}

/** Every known language can be taught in: the model writes it; explanations are spoken by its voices, or the cloud. */
export const INSTRUCTION_LANGUAGES: readonly InstructionLanguage[] = CATALOG_INSTRUCTION_LANGUAGES;

export const DEFAULT_INSTRUCTION_LANGUAGE_ID = 'en';

/** An instruction language by id; English for an unknown one. */
export function getInstructionLanguage(id: string | null | undefined): InstructionLanguage {
	return INSTRUCTION_LANGUAGES.find((language) => language.id === id) ?? INSTRUCTION_LANGUAGES[0];
}

/** The languages a learner of `target` can be taught in: any but the one they study. */
export function instructionLanguagesFor(target: LanguageDefinition): readonly InstructionLanguage[] {
	return INSTRUCTION_LANGUAGES.filter((language) => language.id !== target.id);
}

/**
 * The language a learner is taught in until they choose: English, or, for
 * learners of English, the language with the most text on the web after it
 * (nobody is taught a language in that same language).
 *
 * @param targetId The studied language's id.
 */
export function defaultInstructionLanguageFor(targetId: string): string {
	if (targetId !== DEFAULT_INSTRUCTION_LANGUAGE_ID) return DEFAULT_INSTRUCTION_LANGUAGE_ID;
	const others = INSTRUCTION_LANGUAGES.filter((language) => language.id !== targetId);
	return others.reduce((most, language) => (language.webTextPercent > most.webTextPercent ? language : most)).id;
}

/**
 * The on-device voices that can read the instruction-language half of an
 * explanation: every voice that speaks the language, from the shared table
 * (`./voices.ts`). An explanation is read by two voices, this one and the
 * learner's target voice for the target-language words in it. A language with
 * no voices gets explanation audio from cloud speech only.
 *
 * @param instructionLanguageId An `INSTRUCTION_LANGUAGES` id.
 * @returns Its voices; empty when there are none.
 */
export function explanationVoicesFor(instructionLanguageId: string): readonly LanguageVoice[] {
	return VOICES_BY_LANGUAGE[instructionLanguageId] ?? [];
}

/** One of an instruction language's voices, by id. */
export function getExplanationVoice(
	instructionLanguageId: string,
	voiceId: string | null | undefined
): LanguageVoice | undefined {
	return explanationVoicesFor(instructionLanguageId).find((voice) => voice.id === voiceId);
}

/** Human-approved languages. */
export const APPROVED_LANGUAGES: readonly LanguageDefinition[] = LANGUAGES.filter(
	(language) => language.approval.status === 'approved'
);

/**
 * Languages the app offers. Approval-gated: every approved language is shown.
 * Dev builds also include any candidate explicitly listed here (marked as a
 * candidate) so the human listening test / transcript review that approval
 * needs can run in the real app (docs/architecture/languages.md, step 5).
 */
const DEV_CANDIDATE_LANGUAGE_IDS = new Set<string>([]);

export const OFFERED_LANGUAGES: readonly LanguageDefinition[] = LANGUAGES.filter(
	(language) =>
		language.approval.status === 'approved' ||
		(import.meta.env.DEV && DEV_CANDIDATE_LANGUAGE_IDS.has(language.id))
);

export function isCandidate(language: LanguageDefinition): boolean {
	return language.approval.status !== 'approved';
}

/** How much of a language's speech loop is available without a cloud provider. */
export type LanguageSupportTier = 'full' | 'hybrid' | 'online';

/** The dropdown sections, in the order they are shown. */
export const LANGUAGE_SUPPORT_GROUPS = [
	{
		id: 'full',
		label: 'Full support',
		description: 'Reviewed recognition and voices; the whole loop works offline.'
	},
	{
		id: 'hybrid',
		label: 'Offline + online support',
		description: 'On-device models are available; some reviews are still pending.'
	},
	{
		id: 'online',
		label: 'Only online support',
		description: 'Recognition and correction need a cloud provider; read-back may still be on this device.'
	}
] as const satisfies readonly { id: LanguageSupportTier; label: string; description: string }[];

/**
 * The support tier is a classification, not an entitlement: every language
 * here stays selectable. It only says how much of the loop is reviewed and
 * available on the device today.
 */
export function languageSupportTier(language: LanguageDefinition): LanguageSupportTier {
	const languageApproved = language.approval.status === 'approved';
	const sttApproved = language.stt.approval.status === 'approved';
	const defaultVoice = VOICES_BY_LANGUAGE[language.id]?.find(
		(voice) => voice.id === language.defaultVoice
	);
	const voiceApproved = defaultVoice?.approval.status === 'approved';
	const fullyLocal = language.local.stt && language.local.tts && language.local.correction;
	if (fullyLocal && languageApproved && sttApproved && voiceApproved) return 'full';
	if (language.local.stt) return 'hybrid';
	return 'online';
}

/** The dropdown group label for a language, or an empty string for an unknown tier. */
export function languageSupportGroup(language: LanguageDefinition): string {
	const tier = languageSupportTier(language);
	return LANGUAGE_SUPPORT_GROUPS.find((group) => group.id === tier)?.label ?? '';
}

/** The labels in display order, for a grouped select. */
export const LANGUAGE_SUPPORT_GROUP_ORDER: readonly string[] = LANGUAGE_SUPPORT_GROUPS.map(
	(group) => group.label
);

export const DEFAULT_LANGUAGE_ID: string = CATALOG_DEFAULT_LANGUAGE_ID;

export function getLanguage(id: string | null | undefined): LanguageDefinition | undefined {
	if (!id) return undefined;
	return OFFERED_LANGUAGES.find((language) => language.id === id);
}

export function requireLanguage(id: string | null | undefined): LanguageDefinition {
	// The fallback is the default language, not whichever sorts first.
	const language = getLanguage(id) ?? getLanguage(DEFAULT_LANGUAGE_ID) ?? OFFERED_LANGUAGES[0];
	if (!language) throw new Error('No languages are configured.');
	return language;
}

/**
 * The on-device voices that read back a target language: the language's
 * voices in the shared table, when the app offers it and lets it speak on the
 * device (`local.tts`; Persian's voices only read explanations for now).
 *
 * @param languageId A `LANGUAGES` id.
 * @returns Its voices; empty for an unknown or cloud-only language.
 */
export function voicesFor(languageId: string | null | undefined): readonly LanguageVoice[] {
	const language = getLanguage(languageId);
	if (!language?.local.tts) return [];
	return VOICES_BY_LANGUAGE[language.id] ?? [];
}

/** One of a target language's voices, by id (see `voicesFor`). */
export function getVoice(
	languageId: string | null | undefined,
	voiceId: string | null | undefined
): LanguageVoice | undefined {
	return voicesFor(languageId).find((voice) => voice.id === voiceId);
}

/** The language's default voice (the listening-test winner), or its first voice. */
export function defaultVoiceOf(language: LanguageDefinition): LanguageVoice | undefined {
	const voices = voicesFor(language.id);
	return voices.find((voice) => voice.id === language.defaultVoice) ?? voices[0];
}
