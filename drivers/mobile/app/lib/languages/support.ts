// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * Whether the speech engines a learner configured can handle the languages
 * they selected: the language they study (recognised, then read back) and the
 * language they are taught in (spoken in explanations). Each problem is put in
 * words a learner can act on, naming the engine and the language.
 *
 * The cloud-language facts come from the Rust catalog's `tts.cloud` flags
 * (providers' own documentation); a custom OpenAI-compatible server's
 * languages cannot be known, so nothing is claimed about it.
 */
import { explanationVoicesFor, getInstructionLanguage, getLanguage, voicesFor } from './index';
import {
	ELEVENLABS_LANGUAGES,
	OPENAI_SPEECH_LANGUAGES,
	STT_LANGUAGES
} from './catalog.generated';

/** The step a problem affects. */
export type LanguageSupportStep = 'speech-to-text' | 'text-to-speech';

export interface LanguageSupportIssue {
	step: LanguageSupportStep;
	message: string;
}

/** The parts of the learner's settings that decide which engines run. */
export interface SpeechConfiguration {
	targetLanguage: string;
	instructionLanguage: string;
	sttMode: 'local' | 'cloud';
	ttsMode: 'local' | 'cloud';
	ttsCloudProvider: 'elevenlabs' | 'openai';
	elevenLabsModel: string;
	ttsApiBaseUrl: string;
}

const STT_LANGUAGE_SET = new Set(STT_LANGUAGES);
const ELEVENLABS_LANGUAGE_SET = new Set(ELEVENLABS_LANGUAGES);
const OPENAI_SPEECH_LANGUAGE_SET = new Set(OPENAI_SPEECH_LANGUAGES);

/** The ElevenLabs models onspot offers, by API id. */
const ELEVENLABS_MODEL_NAMES: Readonly<Record<string, string>> = {
	eleven_multilingual_v2: 'Multilingual v2',
	eleven_turbo_v2_5: 'Turbo v2.5',
	eleven_flash_v2_5: 'Flash v2.5'
};

const OPENAI_HOST = 'api.openai.com';

/** Whether the OpenAI-compatible endpoint is OpenAI itself (only then are its languages known). */
function isOpenAiItself(baseUrl: string): boolean {
	try {
		return new URL(baseUrl).hostname === OPENAI_HOST;
	} catch {
		return false;
	}
}

/**
 * Which configured cloud voice cannot speak a language, as a sentence, or null
 * when it can (or its languages are unknown).
 *
 * @param config The learner's speech settings.
 * @param code The language, ISO 639-1.
 * @param languageName Its English name.
 * @param purpose What the voice would read, e.g. "read-back".
 */
function cloudVoiceProblem(config: SpeechConfiguration, code: string, languageName: string, purpose: string): string | null {
	if (config.ttsCloudProvider === 'elevenlabs') {
		if (ELEVENLABS_LANGUAGE_SET.has(code)) return null;

		const alternative = OPENAI_SPEECH_LANGUAGE_SET.has(code)
			? 'Use the OpenAI speech API, or on-device voices where they speak it.'
			: 'Choose on-device voices where they speak it.';
		const modelName = ELEVENLABS_MODEL_NAMES[config.elevenLabsModel] ?? 'ElevenLabs';
		return `ElevenLabs ${modelName} does not speak ${languageName}, so ${purpose} would sound wrong. ${alternative}`;
	}

	if (!isOpenAiItself(config.ttsApiBaseUrl) || OPENAI_SPEECH_LANGUAGE_SET.has(code)) return null;
	return `OpenAI's speech API does not speak ${languageName}, so ${purpose} would sound wrong. Choose on-device voices where they speak it.`;
}

/**
 * Everything the configured engines cannot do with the selected languages.
 *
 * @param config The learner's speech settings.
 * @returns One issue per problem; empty when every engine handles both languages.
 */
export function languageSupportIssues(config: SpeechConfiguration): LanguageSupportIssue[] {
	const issues: LanguageSupportIssue[] = [];
	const target = getLanguage(config.targetLanguage);
	if (!target) return issues;
	const instruction = getInstructionLanguage(config.instructionLanguage);

	// Recognising the learner's speech in the target language.
	if (!STT_LANGUAGE_SET.has(target.id)) {
		const engine = config.sttMode === 'local' ? 'Whisper on this device' : "Groq's Whisper";
		issues.push({ step: 'speech-to-text', message: `${engine} does not recognise ${target.name}.` });
	}

	// Reading the target language back.
	if (config.ttsMode === 'local') {
		if (voicesFor(target.id).length === 0) {
			issues.push({
				step: 'text-to-speech',
				message: `No on-device voice speaks ${target.name}. Choose Cloud for text-to-speech.`
			});
		}
	} else {
		const problem = cloudVoiceProblem(config, target.id, target.name, 'read-back');
		if (problem) issues.push({ step: 'text-to-speech', message: problem });
	}

	// Speaking explanations in the language of instruction.
	if (config.ttsMode === 'local') {
		if (explanationVoicesFor(instruction.id).length === 0) {
			issues.push({
				step: 'text-to-speech',
				message: `No on-device voice speaks ${instruction.name}, so explanations are not read aloud on this device. Cloud text-to-speech can read them.`
			});
		}
	} else {
		const problem = cloudVoiceProblem(config, instruction.id, instruction.name, `explanations in ${instruction.name}`);
		if (problem) issues.push({ step: 'text-to-speech', message: problem });
	}

	return issues;
}
