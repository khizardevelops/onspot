// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * On-device voice helpers and the shared speech-model facts.
 *
 * The catalog facts themselves (every voice, the Supertonic shared model, the
 * Piper base, the Japanese dictionary) are generated from the Rust core into
 * `./catalog.generated.ts`; this file re-exports them and adds the small
 * behavioural helpers the adapters and stores read (`voiceAssets`,
 * `voiceModelUrl`, `voiceById`, …).
 */
import type { LanguageVoice, PiperPlusVoice, PiperVoice, VoiceEngine } from './index';
import {
	ALL_VOICES,
	JAPANESE_G2P_BYTES,
	JAPANESE_G2P_SHA256,
	JAPANESE_G2P_TRANSFER_BYTES,
	JAPANESE_G2P_URL,
	PIPER_VOICES_BASE,
	SUPERTONIC_MODEL_FILES,
	SUPERTONIC_SPEED,
	SUPERTONIC_STEPS,
	VOICES_BY_LANGUAGE
} from './catalog.generated';

/** Which part of the sherpa-onnx Supertonic config a file is. */
export type SupertonicFileRole =
	| 'durationPredictor'
	| 'textEncoder'
	| 'vectorEstimator'
	| 'vocoder'
	| 'ttsJson'
	| 'unicodeIndexer'
	| 'voiceStyle';

export interface SupertonicModelFile {
	role: SupertonicFileRole;
	/** File name inside the model folder. */
	name: string;
	url: string;
	bytes: number;
	/**
	 * Checked after every fetch: a damaged copy (an interrupted download kept in
	 * the cache) makes the runtime throw a bare C++ exception instead of speaking.
	 */
	sha256: string;
}

/** The model's files. Every Supertonic voice shares them: one download serves all 31 languages. */
export const SUPERTONIC_MODEL_BYTES = SUPERTONIC_MODEL_FILES.reduce((total, file) => total + file.bytes, 0);

export { SUPERTONIC_MODEL_FILES, SUPERTONIC_STEPS, SUPERTONIC_SPEED };
export { PIPER_VOICES_BASE };
export { JAPANESE_G2P_BYTES, JAPANESE_G2P_TRANSFER_BYTES, JAPANESE_G2P_URL, JAPANESE_G2P_SHA256 };
export { VOICES_BY_LANGUAGE, ALL_VOICES };

/** The weights URL of a Piper or piper-plus voice (the piper-plus entry stores a full URL). */
export function voiceModelUrl(voice: PiperVoice | PiperPlusVoice): string {
	return voice.engine === 'piper-plus' ? voice.voicePath : `${PIPER_VOICES_BASE}${voice.voicePath}`;
}

/** One cached download a voice needs. */
export interface VoiceAsset {
	url: string;
	/** What it occupies on the device. */
	bytes: number;
	/** What it costs to download (smaller when the host compresses it). */
	transferBytes: number;
}

/**
 * Every cached download a voice needs before it can speak offline. Downloads
 * shared by several voices keep the same URL in each list (the Japanese
 * dictionary, the Supertonic model), so a caller can count them once. This is
 * the one place the adapters that fetch the bytes and the store that checks
 * the cache both read, so they cannot disagree.
 *
 * @param voice The voice.
 * @returns Its downloads.
 */
export function voiceAssets(voice: LanguageVoice): VoiceAsset[] {
	if (voice.engine === 'supertonic') {
		return SUPERTONIC_MODEL_FILES.map((file) => ({ url: file.url, bytes: file.bytes, transferBytes: file.bytes }));
	}

	if (voice.engine === 'piper') {
		return [{ url: voiceModelUrl(voice), bytes: voice.downloadBytes, transferBytes: voice.downloadBytes }];
	}

	const modelBytes = Math.max(0, voice.downloadBytes - JAPANESE_G2P_BYTES);
	return [
		{ url: voiceModelUrl(voice), bytes: modelBytes, transferBytes: modelBytes },
		{ url: JAPANESE_G2P_URL, bytes: JAPANESE_G2P_BYTES, transferBytes: JAPANESE_G2P_TRANSFER_BYTES }
	];
}

/** How the voice library in Settings describes a model, above the voices it groups. */
export interface VoiceModelInfo {
	name: string;
	/** One sentence a learner can choose by. */
	summary: string;
	/** Technical facts: sample rate, voice count, origin, licence. */
	details: string;
}

export const VOICE_MODELS: Readonly<Record<VoiceEngine, VoiceModelInfo>> = {
	supertonic: {
		name: 'Supertonic 3',
		summary: 'Natural, expressive voices. One download serves all ten voices, in every language Supertonic speaks.',
		details: '44 kHz · 10 voices · 31 languages · Supertone, OpenRAIL-M licence'
	},
	piper: {
		name: 'Piper',
		summary: 'Light, steady voices. Each voice is its own download; most have a short sample to hear first.',
		details: '22 kHz (Tom: 44 kHz) · rhasspy/piper-voices'
	},
	'piper-plus': {
		name: 'piper-plus',
		summary: 'Japanese voices with natural pitch accent. Each voice is its own download and shares one Japanese dictionary.',
		details: '22 kHz · OpenJTalk pronunciation · piper-plus 0.7.0'
	}
};

/**
 * One sentence per language a voice can speak, roughly "Hello, today we will
 * practise speaking together.", for trying a voice in Settings and for the
 * dev voice check.
 */
export const VOICE_SAMPLE_SENTENCES: Readonly<Record<string, string>> = {
	ar: 'مرحبا، سنتدرب اليوم على التحدث معا.',
	bn: 'হ্যালো, আজ আমরা একসাথে কথা বলার অনুশীলন করব।',
	bg: 'Здравейте, днес ще се упражняваме да говорим заедно.',
	cs: 'Dobrý den, dnes si spolu procvičíme mluvení.',
	da: 'Hej, i dag øver vi os i at tale sammen.',
	de: 'Hallo, heute üben wir gemeinsam das Sprechen.',
	el: 'Γεια σας, σήμερα θα εξασκηθούμε στην ομιλία μαζί.',
	en: 'Hello, today we will practise speaking together.',
	es: 'Hola, hoy vamos a practicar la conversación juntos.',
	et: 'Tere, täna harjutame koos rääkimist.',
	fa: 'سلام، امروز با هم صحبت کردن را تمرین می‌کنیم.',
	fi: 'Hei, tänään harjoittelemme puhumista yhdessä.',
	fr: "Bonjour, aujourd'hui nous allons nous entraîner à parler ensemble.",
	hi: 'नमस्ते, आज हम साथ में बोलने का अभ्यास करेंगे।',
	hr: 'Bok, danas ćemo zajedno vježbati govor.',
	hu: 'Szia, ma együtt gyakoroljuk a beszédet.',
	id: 'Halo, hari ini kita akan berlatih berbicara bersama.',
	it: 'Ciao, oggi ci eserciteremo a parlare insieme.',
	ja: 'こんにちは。今日は一緒に話す練習をしましょう。',
	ko: '안녕하세요, 오늘은 함께 말하기 연습을 해요.',
	lt: 'Labas, šiandien kartu mokysimės kalbėti.',
	lv: 'Sveiki, šodien mēs kopā vingrināsimies runāt.',
	nl: 'Hallo, vandaag gaan we samen spreken oefenen.',
	pl: 'Cześć, dzisiaj razem poćwiczymy mówienie.',
	pt: 'Olá, hoje vamos praticar a conversação juntos.',
	ro: 'Bună, astăzi vom exersa vorbitul împreună.',
	ru: 'Здравствуйте, сегодня мы вместе потренируемся говорить.',
	sk: 'Dobrý deň, dnes si spolu precvičíme rozprávanie.',
	sl: 'Pozdravljeni, danes bomo skupaj vadili govorjenje.',
	sv: 'Hej, i dag övar vi på att prata tillsammans.',
	tr: 'Merhaba, bugün birlikte konuşma pratiği yapacağız.',
	uk: 'Привіт, сьогодні ми разом потренуємося говорити.',
	ur: 'السلام علیکم، آج ہم مل کر بات چیت کی مشق کریں گے۔',
	vi: 'Xin chào, hôm nay chúng ta sẽ cùng nhau luyện nói.',
	zh: '你好，今天我们一起练习说话。'
};

/** Any on-device voice by its id (ids are unique across languages). */
export function voiceById(voiceId: string): LanguageVoice | undefined {
	return ALL_VOICES.find((voice) => voice.id === voiceId);
}

/** The language an on-device voice speaks (ISO 639-1), or undefined for an unknown or cloud voice. */
export function languageOfVoice(voiceId: string): string | undefined {
	return Object.keys(VOICES_BY_LANGUAGE).find((code) => VOICES_BY_LANGUAGE[code].some((voice) => voice.id === voiceId));
}

/**
 * The settings, beyond its id, that decide how a voice sounds, for audio
 * cache keys: a clip made with other settings must never be replayed (the
 * 3-step Supertonic clips sounded broken). Empty for voices that have none,
 * so their stored clips stay valid.
 *
 * @param voiceId Any on-device voice.
 * @returns e.g. `steps8-speed1.05`, or an empty string.
 */
export function voiceRendition(voiceId: string): string {
	return voiceById(voiceId)?.engine === 'supertonic' ? `steps${SUPERTONIC_STEPS}-speed${SUPERTONIC_SPEED}` : '';
}