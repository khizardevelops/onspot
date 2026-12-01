// SPDX-License-Identifier: AGPL-3.0-or-later
//
// GENERATED FILE — do not edit by hand.
//
// The hand-authored source of truth is the Rust catalog:
//   crates/onspot-language/assets/catalog.json
// Rebuild with:  bun run catalog:export
import type { InstructionLanguage, LanguageDefinition, LanguageVoice } from './index';
import type { SupertonicFileRole, SupertonicModelFile } from './voices';

/** Every language onspot knows, expanded by the Rust core. */
export const LANGUAGES: readonly LanguageDefinition[] = [
	{
		"id": "ar",
		"locale": "ar",
		"writing": "spaced",
		"direction": "rtl",
		"scripts": [
			"Arabic"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Arabic",
		"nativeName": "العربية",
		"webTextPercent": 0.67,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "arabic",
			"code": "ar",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "supertonic-ar-f1",
		"preview": "مرحبا، سنتدرب اليوم على التحدث معا."
	},
	{
		"id": "bn",
		"locale": "bn",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Bengali"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Bengali",
		"nativeName": "বাংলা",
		"webTextPercent": 0.11,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "bengali",
			"code": "bn",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "piper-bn-google-medium",
		"preview": "হ্যালো, আজ আমরা একসাথে কথা বলার অনুশীলন করব।"
	},
	{
		"id": "bg",
		"locale": "bg",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Cyrillic"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Bulgarian",
		"nativeName": "Български",
		"webTextPercent": 0.24,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "bulgarian",
			"code": "bg",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "supertonic-bg-f1",
		"preview": "Здравейте, днес ще се упражняваме да говорим заедно."
	},
	{
		"id": "zh",
		"locale": "zh",
		"writing": "unspaced",
		"direction": "ltr",
		"scripts": [
			"Han"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Chinese (Simplified)",
		"nativeName": "简体中文",
		"webTextPercent": 4.37,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "chinese",
			"code": "zh",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "piper-zh-huayan-medium",
		"preview": "你好，今天我们一起练习说话。"
	},
	{
		"id": "hr",
		"locale": "hr",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Latin"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Croatian",
		"nativeName": "Hrvatski",
		"webTextPercent": 0.22,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "croatian",
			"code": "hr",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "supertonic-hr-f1",
		"preview": "Bok, danas ćemo zajedno vježbati govor."
	},
	{
		"id": "cs",
		"locale": "cs",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Latin"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Czech",
		"nativeName": "Čeština",
		"webTextPercent": 1.15,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "czech",
			"code": "cs",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "supertonic-cs-f1",
		"preview": "Dobrý den, dnes si spolu procvičíme mluvení."
	},
	{
		"id": "da",
		"locale": "da",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Latin"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Danish",
		"nativeName": "Dansk",
		"webTextPercent": 0.52,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "danish",
			"code": "da",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "supertonic-da-f1",
		"preview": "Hej, i dag øver vi os i at tale sammen."
	},
	{
		"id": "nl",
		"locale": "nl",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Latin"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Dutch",
		"nativeName": "Nederlands",
		"webTextPercent": 1.75,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "dutch",
			"code": "nl",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "supertonic-nl-f1",
		"preview": "Hallo, vandaag gaan we samen spreken oefenen."
	},
	{
		"id": "en",
		"locale": "en",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Latin"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "English",
		"nativeName": "English",
		"webTextPercent": 42.56,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "english",
			"code": "en",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "supertonic-en-f1",
		"preview": "Hello, today we will practise speaking together."
	},
	{
		"id": "et",
		"locale": "et",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Latin"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Estonian",
		"nativeName": "Eesti",
		"webTextPercent": 0.15,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "estonian",
			"code": "et",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "supertonic-et-f1",
		"preview": "Tere, täna harjutame koos rääkimist."
	},
	{
		"id": "fi",
		"locale": "fi",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Latin"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Finnish",
		"nativeName": "Suomi",
		"webTextPercent": 0.38,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "finnish",
			"code": "fi",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "supertonic-fi-f1",
		"preview": "Hei, tänään harjoittelemme puhumista yhdessä."
	},
	{
		"id": "fr",
		"locale": "fr",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Latin"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "French",
		"nativeName": "Français",
		"webTextPercent": 4.76,
		"approval": {
			"status": "approved",
			"by": "Human WER review + listening test (model lab)",
			"at": "2026-09-13",
			"evidence": "docs/benchmarks/stt.md, docs/benchmarks/tts.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "french",
			"code": "fr",
			"approval": {
				"status": "approved",
				"by": "Human transcript review (aggregate WER 5.5%)",
				"at": "2026-09-13",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "piper-tom-medium",
		"preview": "Bonjour ! Voici un aperçu de la voix qui vous accompagnera pendant vos séances d'oral, avec la prononciation et le rythme corrigés après chaque prise."
	},
	{
		"id": "de",
		"locale": "de",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Latin"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "German",
		"nativeName": "Deutsch",
		"webTextPercent": 5.77,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "german",
			"code": "de",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "supertonic-de-f1",
		"preview": "Hallo, heute üben wir gemeinsam das Sprechen."
	},
	{
		"id": "el",
		"locale": "el",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Greek"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Greek",
		"nativeName": "Ελληνικά",
		"webTextPercent": 0.51,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "greek",
			"code": "el",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "supertonic-el-f1",
		"preview": "Γεια σας, σήμερα θα εξασκηθούμε στην ομιλία μαζί."
	},
	{
		"id": "hi",
		"locale": "hi",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Devanagari"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Hindi",
		"nativeName": "हिन्दी",
		"webTextPercent": 0.21,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "hindi",
			"code": "hi",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "supertonic-hi-f1",
		"preview": "नमस्ते, आज हम साथ में बोलने का अभ्यास करेंगे।"
	},
	{
		"id": "hu",
		"locale": "hu",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Latin"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Hungarian",
		"nativeName": "Magyar",
		"webTextPercent": 0.53,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "hungarian",
			"code": "hu",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "supertonic-hu-f1",
		"preview": "Szia, ma együtt gyakoroljuk a beszédet."
	},
	{
		"id": "id",
		"locale": "id",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Latin"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Indonesian",
		"nativeName": "Bahasa Indonesia",
		"webTextPercent": 1.06,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "indonesian",
			"code": "id",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "supertonic-id-f1",
		"preview": "Halo, hari ini kita akan berlatih berbicara bersama."
	},
	{
		"id": "it",
		"locale": "it",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Latin"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Italian",
		"nativeName": "Italiano",
		"webTextPercent": 2.58,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "italian",
			"code": "it",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "supertonic-it-f1",
		"preview": "Ciao, oggi ci eserciteremo a parlare insieme."
	},
	{
		"id": "ja",
		"locale": "ja",
		"writing": "unspaced",
		"direction": "ltr",
		"scripts": [
			"Han",
			"Hiragana",
			"Katakana"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Japanese",
		"nativeName": "日本語",
		"webTextPercent": 4.89,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "japanese",
			"code": "ja",
			"approval": {
				"status": "candidate",
				"by": "Not yet tested — needs a human listening test / transcript review",
				"at": "2026-09-25",
				"evidence": "docs/benchmarks/tts.md, docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "piper-plus-css10-ja",
		"preview": "こんにちは。これから一緒に話す練習をする声です。毎回の録音のあとで、発音とリズムを直した文を読み上げます。"
	},
	{
		"id": "ko",
		"locale": "ko",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Hangul",
			"Han"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Korean",
		"nativeName": "한국어",
		"webTextPercent": 0.88,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "korean",
			"code": "ko",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "supertonic-ko-f1",
		"preview": "안녕하세요, 오늘은 함께 말하기 연습을 해요."
	},
	{
		"id": "lv",
		"locale": "lv",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Latin"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Latvian",
		"nativeName": "Latviešu",
		"webTextPercent": 0.09,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "latvian",
			"code": "lv",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "supertonic-lv-f1",
		"preview": "Sveiki, šodien mēs kopā vingrināsimies runāt."
	},
	{
		"id": "lt",
		"locale": "lt",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Latin"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Lithuanian",
		"nativeName": "Lietuvių",
		"webTextPercent": 0.17,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "lithuanian",
			"code": "lt",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "supertonic-lt-f1",
		"preview": "Labas, šiandien kartu mokysimės kalbėti."
	},
	{
		"id": "fa",
		"locale": "fa",
		"writing": "spaced",
		"direction": "rtl",
		"scripts": [
			"Arabic"
		],
		"local": {
			"stt": false,
			"tts": true,
			"correction": false
		},
		"name": "Persian",
		"nativeName": "فارسی",
		"webTextPercent": 0.62,
		"approval": {
			"status": "approved",
			"by": "Requested by the user; Groq Whisper + cloud LLM, read-back by a cloud voice or Piper's Persian voices",
			"at": "2026-11-08",
			"evidence": "docs/architecture/languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "persian",
			"code": "fa",
			"approval": {
				"status": "approved",
				"by": "Groq whisper-large-v3-turbo (language fa); no local model offered",
				"at": "2026-11-08",
				"evidence": "docs/architecture/languages.md"
			}
		},
		"defaultVoice": "piper-fa-amir-medium",
		"preview": "سلام! این نمونهٔ صدای همراه شماست. بعد از هر تمرین، جملهٔ اصلاحشده را با لحن طبیعی برایتان میخوانم."
	},
	{
		"id": "pl",
		"locale": "pl",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Latin"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Polish",
		"nativeName": "Polski",
		"webTextPercent": 1.89,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "polish",
			"code": "pl",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "supertonic-pl-f1",
		"preview": "Cześć, dzisiaj razem poćwiczymy mówienie."
	},
	{
		"id": "pt",
		"locale": "pt",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Latin"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Portuguese",
		"nativeName": "Português",
		"webTextPercent": 2.47,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "portuguese",
			"code": "pt",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "supertonic-pt-f1",
		"preview": "Olá, hoje vamos praticar a conversação juntos."
	},
	{
		"id": "ro",
		"locale": "ro",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Latin"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Romanian",
		"nativeName": "Română",
		"webTextPercent": 0.58,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "romanian",
			"code": "ro",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "supertonic-ro-f1",
		"preview": "Bună, astăzi vom exersa vorbitul împreună."
	},
	{
		"id": "ru",
		"locale": "ru",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Cyrillic"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Russian",
		"nativeName": "Русский",
		"webTextPercent": 6.3,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "russian",
			"code": "ru",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "supertonic-ru-f1",
		"preview": "Здравствуйте, сегодня мы вместе потренируемся говорить."
	},
	{
		"id": "sk",
		"locale": "sk",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Latin"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Slovak",
		"nativeName": "Slovenčina",
		"webTextPercent": 0.4,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "slovak",
			"code": "sk",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "supertonic-sk-f1",
		"preview": "Dobrý deň, dnes si spolu precvičíme rozprávanie."
	},
	{
		"id": "sl",
		"locale": "sl",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Latin"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Slovenian",
		"nativeName": "Slovenščina",
		"webTextPercent": 0.16,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "slovenian",
			"code": "sl",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "supertonic-sl-f1",
		"preview": "Pozdravljeni, danes bomo skupaj vadili govorjenje."
	},
	{
		"id": "es",
		"locale": "es",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Latin"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Spanish",
		"nativeName": "Español",
		"webTextPercent": 4.74,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "spanish",
			"code": "es",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "supertonic-es-f1",
		"preview": "Hola, hoy vamos a practicar la conversación juntos."
	},
	{
		"id": "sv",
		"locale": "sv",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Latin"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Swedish",
		"nativeName": "Svenska",
		"webTextPercent": 0.71,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "swedish",
			"code": "sv",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "supertonic-sv-f1",
		"preview": "Hej, i dag övar vi på att prata tillsammans."
	},
	{
		"id": "tr",
		"locale": "tr",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Latin"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Turkish",
		"nativeName": "Türkçe",
		"webTextPercent": 1.14,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "turkish",
			"code": "tr",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "supertonic-tr-f1",
		"preview": "Merhaba, bugün birlikte konuşma pratiği yapacağız."
	},
	{
		"id": "uk",
		"locale": "uk",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Cyrillic"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Ukrainian",
		"nativeName": "Українська",
		"webTextPercent": 0.79,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "ukrainian",
			"code": "uk",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "supertonic-uk-f1",
		"preview": "Привіт, сьогодні ми разом потренуємося говорити."
	},
	{
		"id": "ur",
		"locale": "ur",
		"writing": "spaced",
		"direction": "rtl",
		"scripts": [
			"Arabic"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Urdu",
		"nativeName": "اردو",
		"webTextPercent": 0.03,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "urdu",
			"code": "ur",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "piper-ur-fasih-medium",
		"preview": "السلام علیکم، آج ہم مل کر بات چیت کی مشق کریں گے۔"
	},
	{
		"id": "vi",
		"locale": "vi",
		"writing": "spaced",
		"direction": "ltr",
		"scripts": [
			"Latin"
		],
		"local": {
			"stt": true,
			"tts": true,
			"correction": true
		},
		"name": "Vietnamese",
		"nativeName": "Tiếng Việt",
		"webTextPercent": 0.98,
		"approval": {
			"status": "approved",
			"by": "Offered at the user's request with every language the on-device voices speak (2026-11-08). Speech recognition and voices not yet reviewed for this language",
			"at": "2026-11-08",
			"evidence": "docs/architecture/supported-languages.md"
		},
		"stt": {
			"models": {
				"whisperCpp": {
					"file": "ggml-small-q5_1.bin",
					"url": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
					"sha256": "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
					"bytes": 190085487
				},
				"transformers": {
					"repo": "onnx-community/whisper-small",
					"dtype": "q4",
					"bytes": 299000000
				}
			},
			"decoderLanguage": "vietnamese",
			"code": "vi",
			"approval": {
				"status": "candidate",
				"by": "Whisper lists this language; its accuracy on learner speech is not measured",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/stt.md"
			}
		},
		"defaultVoice": "supertonic-vi-f1",
		"preview": "Xin chào, hôm nay chúng ta sẽ cùng nhau luyện nói."
	}
];

/** The languages explanations are taught in. */
export const INSTRUCTION_LANGUAGES: readonly InstructionLanguage[] = [
	{
		"id": "en",
		"name": "English",
		"nativeName": "English",
		"webTextPercent": 42.56
	},
	{
		"id": "ar",
		"name": "Arabic",
		"nativeName": "العربية",
		"webTextPercent": 0.67
	},
	{
		"id": "bn",
		"name": "Bengali",
		"nativeName": "বাংলা",
		"webTextPercent": 0.11
	},
	{
		"id": "bg",
		"name": "Bulgarian",
		"nativeName": "Български",
		"webTextPercent": 0.24
	},
	{
		"id": "zh",
		"name": "Chinese (Simplified)",
		"nativeName": "简体中文",
		"webTextPercent": 4.37
	},
	{
		"id": "hr",
		"name": "Croatian",
		"nativeName": "Hrvatski",
		"webTextPercent": 0.22
	},
	{
		"id": "cs",
		"name": "Czech",
		"nativeName": "Čeština",
		"webTextPercent": 1.15
	},
	{
		"id": "da",
		"name": "Danish",
		"nativeName": "Dansk",
		"webTextPercent": 0.52
	},
	{
		"id": "nl",
		"name": "Dutch",
		"nativeName": "Nederlands",
		"webTextPercent": 1.75
	},
	{
		"id": "et",
		"name": "Estonian",
		"nativeName": "Eesti",
		"webTextPercent": 0.15
	},
	{
		"id": "fi",
		"name": "Finnish",
		"nativeName": "Suomi",
		"webTextPercent": 0.38
	},
	{
		"id": "fr",
		"name": "French",
		"nativeName": "Français",
		"webTextPercent": 4.76
	},
	{
		"id": "de",
		"name": "German",
		"nativeName": "Deutsch",
		"webTextPercent": 5.77
	},
	{
		"id": "el",
		"name": "Greek",
		"nativeName": "Ελληνικά",
		"webTextPercent": 0.51
	},
	{
		"id": "hi",
		"name": "Hindi",
		"nativeName": "हिन्दी",
		"webTextPercent": 0.21
	},
	{
		"id": "hu",
		"name": "Hungarian",
		"nativeName": "Magyar",
		"webTextPercent": 0.53
	},
	{
		"id": "id",
		"name": "Indonesian",
		"nativeName": "Bahasa Indonesia",
		"webTextPercent": 1.06
	},
	{
		"id": "it",
		"name": "Italian",
		"nativeName": "Italiano",
		"webTextPercent": 2.58
	},
	{
		"id": "ja",
		"name": "Japanese",
		"nativeName": "日本語",
		"webTextPercent": 4.89
	},
	{
		"id": "ko",
		"name": "Korean",
		"nativeName": "한국어",
		"webTextPercent": 0.88
	},
	{
		"id": "lv",
		"name": "Latvian",
		"nativeName": "Latviešu",
		"webTextPercent": 0.09
	},
	{
		"id": "lt",
		"name": "Lithuanian",
		"nativeName": "Lietuvių",
		"webTextPercent": 0.17
	},
	{
		"id": "fa",
		"name": "Persian",
		"nativeName": "فارسی",
		"webTextPercent": 0.62
	},
	{
		"id": "pl",
		"name": "Polish",
		"nativeName": "Polski",
		"webTextPercent": 1.89
	},
	{
		"id": "pt",
		"name": "Portuguese",
		"nativeName": "Português",
		"webTextPercent": 2.47
	},
	{
		"id": "ro",
		"name": "Romanian",
		"nativeName": "Română",
		"webTextPercent": 0.58
	},
	{
		"id": "ru",
		"name": "Russian",
		"nativeName": "Русский",
		"webTextPercent": 6.3
	},
	{
		"id": "sk",
		"name": "Slovak",
		"nativeName": "Slovenčina",
		"webTextPercent": 0.4
	},
	{
		"id": "sl",
		"name": "Slovenian",
		"nativeName": "Slovenščina",
		"webTextPercent": 0.16
	},
	{
		"id": "es",
		"name": "Spanish",
		"nativeName": "Español",
		"webTextPercent": 4.74
	},
	{
		"id": "sv",
		"name": "Swedish",
		"nativeName": "Svenska",
		"webTextPercent": 0.71
	},
	{
		"id": "tr",
		"name": "Turkish",
		"nativeName": "Türkçe",
		"webTextPercent": 1.14
	},
	{
		"id": "uk",
		"name": "Ukrainian",
		"nativeName": "Українська",
		"webTextPercent": 0.79
	},
	{
		"id": "ur",
		"name": "Urdu",
		"nativeName": "اردو",
		"webTextPercent": 0.03
	},
	{
		"id": "vi",
		"name": "Vietnamese",
		"nativeName": "Tiếng Việt",
		"webTextPercent": 0.98
	}
];

/** The default study language. */
export const DEFAULT_LANGUAGE_ID: string = "fr";

/** Every on-device voice, by the language it speaks. */
export const VOICES_BY_LANGUAGE: Readonly<Record<string, readonly LanguageVoice[]>> = {
	"ar": [
		{
			"id": "supertonic-ar-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ar",
			"style": 0
		},
		{
			"id": "supertonic-ar-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ar",
			"style": 1
		},
		{
			"id": "supertonic-ar-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ar",
			"style": 2
		},
		{
			"id": "supertonic-ar-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ar",
			"style": 3
		},
		{
			"id": "supertonic-ar-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ar",
			"style": 4
		},
		{
			"id": "supertonic-ar-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ar",
			"style": 5
		},
		{
			"id": "supertonic-ar-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ar",
			"style": 6
		},
		{
			"id": "supertonic-ar-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ar",
			"style": 7
		},
		{
			"id": "supertonic-ar-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ar",
			"style": 8
		},
		{
			"id": "supertonic-ar-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ar",
			"style": 9
		}
	],
	"bg": [
		{
			"id": "supertonic-bg-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "bg",
			"style": 0
		},
		{
			"id": "supertonic-bg-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "bg",
			"style": 1
		},
		{
			"id": "supertonic-bg-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "bg",
			"style": 2
		},
		{
			"id": "supertonic-bg-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "bg",
			"style": 3
		},
		{
			"id": "supertonic-bg-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "bg",
			"style": 4
		},
		{
			"id": "supertonic-bg-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "bg",
			"style": 5
		},
		{
			"id": "supertonic-bg-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "bg",
			"style": 6
		},
		{
			"id": "supertonic-bg-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "bg",
			"style": 7
		},
		{
			"id": "supertonic-bg-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "bg",
			"style": 8
		},
		{
			"id": "supertonic-bg-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "bg",
			"style": 9
		}
	],
	"bn": [
		{
			"id": "piper-bn-google-medium",
			"name": "Piper Google (Bangladesh)",
			"engine": "piper",
			"downloadSize": "~77 MB · 22 kHz",
			"downloadBytes": 76782515,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Not yet tested — the learner auditions the samples in Settings and picks one",
				"at": "2026-11-01",
				"evidence": "docs/benchmarks/tts.md"
			},
			"voicePath": "bn/bn_BD/google/medium/bn_BD-google-medium.onnx",
			"samplePath": "bn/bn_BD/google/medium/samples/speaker_0.mp3"
		}
	],
	"cs": [
		{
			"id": "supertonic-cs-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "cs",
			"style": 0
		},
		{
			"id": "supertonic-cs-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "cs",
			"style": 1
		},
		{
			"id": "supertonic-cs-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "cs",
			"style": 2
		},
		{
			"id": "supertonic-cs-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "cs",
			"style": 3
		},
		{
			"id": "supertonic-cs-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "cs",
			"style": 4
		},
		{
			"id": "supertonic-cs-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "cs",
			"style": 5
		},
		{
			"id": "supertonic-cs-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "cs",
			"style": 6
		},
		{
			"id": "supertonic-cs-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "cs",
			"style": 7
		},
		{
			"id": "supertonic-cs-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "cs",
			"style": 8
		},
		{
			"id": "supertonic-cs-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "cs",
			"style": 9
		}
	],
	"da": [
		{
			"id": "supertonic-da-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "da",
			"style": 0
		},
		{
			"id": "supertonic-da-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "da",
			"style": 1
		},
		{
			"id": "supertonic-da-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "da",
			"style": 2
		},
		{
			"id": "supertonic-da-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "da",
			"style": 3
		},
		{
			"id": "supertonic-da-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "da",
			"style": 4
		},
		{
			"id": "supertonic-da-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "da",
			"style": 5
		},
		{
			"id": "supertonic-da-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "da",
			"style": 6
		},
		{
			"id": "supertonic-da-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "da",
			"style": 7
		},
		{
			"id": "supertonic-da-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "da",
			"style": 8
		},
		{
			"id": "supertonic-da-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "da",
			"style": 9
		}
	],
	"de": [
		{
			"id": "supertonic-de-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "de",
			"style": 0
		},
		{
			"id": "supertonic-de-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "de",
			"style": 1
		},
		{
			"id": "supertonic-de-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "de",
			"style": 2
		},
		{
			"id": "supertonic-de-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "de",
			"style": 3
		},
		{
			"id": "supertonic-de-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "de",
			"style": 4
		},
		{
			"id": "supertonic-de-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "de",
			"style": 5
		},
		{
			"id": "supertonic-de-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "de",
			"style": 6
		},
		{
			"id": "supertonic-de-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "de",
			"style": 7
		},
		{
			"id": "supertonic-de-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "de",
			"style": 8
		},
		{
			"id": "supertonic-de-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "de",
			"style": 9
		}
	],
	"el": [
		{
			"id": "supertonic-el-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "el",
			"style": 0
		},
		{
			"id": "supertonic-el-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "el",
			"style": 1
		},
		{
			"id": "supertonic-el-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "el",
			"style": 2
		},
		{
			"id": "supertonic-el-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "el",
			"style": 3
		},
		{
			"id": "supertonic-el-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "el",
			"style": 4
		},
		{
			"id": "supertonic-el-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "el",
			"style": 5
		},
		{
			"id": "supertonic-el-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "el",
			"style": 6
		},
		{
			"id": "supertonic-el-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "el",
			"style": 7
		},
		{
			"id": "supertonic-el-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "el",
			"style": 8
		},
		{
			"id": "supertonic-el-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "el",
			"style": 9
		}
	],
	"en": [
		{
			"id": "piper-en-ryan-medium",
			"name": "Piper Ryan (M, US)",
			"engine": "piper",
			"downloadSize": "~63 MB · 22 kHz",
			"downloadBytes": 63221984,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Not yet tested — the learner auditions the samples in Settings and picks one",
				"at": "2026-11-01",
				"evidence": "docs/benchmarks/tts.md"
			},
			"voicePath": "en/en_US/ryan/medium/en_US-ryan-medium.onnx",
			"samplePath": "en/en_US/ryan/medium/samples/speaker_0.mp3"
		},
		{
			"id": "piper-en-lessac-medium",
			"name": "Piper Lessac (F, US)",
			"engine": "piper",
			"downloadSize": "~63 MB · 22 kHz",
			"downloadBytes": 63201294,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Not yet tested — the learner auditions the samples in Settings and picks one",
				"at": "2026-11-01",
				"evidence": "docs/benchmarks/tts.md"
			},
			"voicePath": "en/en_US/lessac/medium/en_US-lessac-medium.onnx",
			"samplePath": "en/en_US/lessac/medium/samples/speaker_0.mp3"
		},
		{
			"id": "piper-en-alan-medium",
			"name": "Piper Alan (M, UK)",
			"engine": "piper",
			"downloadSize": "~63 MB · 22 kHz",
			"downloadBytes": 63201294,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Not yet tested — the learner auditions the samples in Settings and picks one",
				"at": "2026-11-01",
				"evidence": "docs/benchmarks/tts.md"
			},
			"voicePath": "en/en_GB/alan/medium/en_GB-alan-medium.onnx",
			"samplePath": "en/en_GB/alan/medium/samples/speaker_0.mp3"
		},
		{
			"id": "piper-en-alba-medium",
			"name": "Piper Alba (F, UK)",
			"engine": "piper",
			"downloadSize": "~63 MB · 22 kHz",
			"downloadBytes": 63221984,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Not yet tested — the learner auditions the samples in Settings and picks one",
				"at": "2026-11-01",
				"evidence": "docs/benchmarks/tts.md"
			},
			"voicePath": "en/en_GB/alba/medium/en_GB-alba-medium.onnx",
			"samplePath": "en/en_GB/alba/medium/samples/speaker_0.mp3"
		},
		{
			"id": "supertonic-en-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "en",
			"style": 0
		},
		{
			"id": "supertonic-en-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "en",
			"style": 1
		},
		{
			"id": "supertonic-en-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "en",
			"style": 2
		},
		{
			"id": "supertonic-en-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "en",
			"style": 3
		},
		{
			"id": "supertonic-en-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "en",
			"style": 4
		},
		{
			"id": "supertonic-en-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "en",
			"style": 5
		},
		{
			"id": "supertonic-en-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "en",
			"style": 6
		},
		{
			"id": "supertonic-en-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "en",
			"style": 7
		},
		{
			"id": "supertonic-en-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "en",
			"style": 8
		},
		{
			"id": "supertonic-en-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "en",
			"style": 9
		}
	],
	"es": [
		{
			"id": "supertonic-es-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "es",
			"style": 0
		},
		{
			"id": "supertonic-es-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "es",
			"style": 1
		},
		{
			"id": "supertonic-es-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "es",
			"style": 2
		},
		{
			"id": "supertonic-es-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "es",
			"style": 3
		},
		{
			"id": "supertonic-es-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "es",
			"style": 4
		},
		{
			"id": "supertonic-es-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "es",
			"style": 5
		},
		{
			"id": "supertonic-es-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "es",
			"style": 6
		},
		{
			"id": "supertonic-es-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "es",
			"style": 7
		},
		{
			"id": "supertonic-es-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "es",
			"style": 8
		},
		{
			"id": "supertonic-es-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "es",
			"style": 9
		}
	],
	"et": [
		{
			"id": "supertonic-et-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "et",
			"style": 0
		},
		{
			"id": "supertonic-et-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "et",
			"style": 1
		},
		{
			"id": "supertonic-et-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "et",
			"style": 2
		},
		{
			"id": "supertonic-et-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "et",
			"style": 3
		},
		{
			"id": "supertonic-et-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "et",
			"style": 4
		},
		{
			"id": "supertonic-et-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "et",
			"style": 5
		},
		{
			"id": "supertonic-et-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "et",
			"style": 6
		},
		{
			"id": "supertonic-et-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "et",
			"style": 7
		},
		{
			"id": "supertonic-et-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "et",
			"style": 8
		},
		{
			"id": "supertonic-et-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "et",
			"style": 9
		}
	],
	"fa": [
		{
			"id": "piper-fa-amir-medium",
			"name": "Piper Amir",
			"engine": "piper",
			"downloadSize": "~63 MB · 22 kHz",
			"downloadBytes": 63221984,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Not yet tested — the learner auditions the samples in Settings and picks one",
				"at": "2026-11-01",
				"evidence": "docs/benchmarks/tts.md"
			},
			"voicePath": "fa/fa_IR/amir/medium/fa_IR-amir-medium.onnx",
			"samplePath": "fa/fa_IR/amir/medium/samples/speaker_0.mp3"
		},
		{
			"id": "piper-fa-ganji-medium",
			"name": "Piper Ganji",
			"engine": "piper",
			"downloadSize": "~64 MB · 22 kHz",
			"downloadBytes": 63516050,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Not yet tested — the learner auditions the samples in Settings and picks one",
				"at": "2026-11-01",
				"evidence": "docs/benchmarks/tts.md"
			},
			"voicePath": "fa/fa_IR/ganji/medium/fa_IR-ganji-medium.onnx",
			"samplePath": "fa/fa_IR/ganji/medium/samples/speaker_0.mp3"
		},
		{
			"id": "piper-fa-ganji-adabi-medium",
			"name": "Piper Ganji Adabi",
			"engine": "piper",
			"downloadSize": "~64 MB · 22 kHz",
			"downloadBytes": 63516050,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Not yet tested — the learner auditions the samples in Settings and picks one",
				"at": "2026-11-01",
				"evidence": "docs/benchmarks/tts.md"
			},
			"voicePath": "fa/fa_IR/ganji_adabi/medium/fa_IR-ganji_adabi-medium.onnx",
			"samplePath": "fa/fa_IR/ganji_adabi/medium/samples/speaker_0.mp3"
		},
		{
			"id": "piper-fa-gyro-medium",
			"name": "Piper Gyro",
			"engine": "piper",
			"downloadSize": "~63 MB · 22 kHz",
			"downloadBytes": 63122309,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Not yet tested — the learner auditions the samples in Settings and picks one",
				"at": "2026-11-01",
				"evidence": "docs/benchmarks/tts.md"
			},
			"voicePath": "fa/fa_IR/gyro/medium/fa_IR-gyro-medium.onnx",
			"samplePath": "fa/fa_IR/gyro/medium/samples/speaker_0.mp3"
		},
		{
			"id": "piper-fa-reza-ibrahim-medium",
			"name": "Piper Reza Ibrahim",
			"engine": "piper",
			"downloadSize": "~64 MB · 22 kHz",
			"downloadBytes": 63511038,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Not yet tested — the learner auditions the samples in Settings and picks one",
				"at": "2026-11-01",
				"evidence": "docs/benchmarks/tts.md"
			},
			"voicePath": "fa/fa_IR/reza_ibrahim/medium/fa_IR-reza_ibrahim-medium.onnx",
			"samplePath": "fa/fa_IR/reza_ibrahim/medium/samples/speaker_0.mp3"
		}
	],
	"fi": [
		{
			"id": "supertonic-fi-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "fi",
			"style": 0
		},
		{
			"id": "supertonic-fi-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "fi",
			"style": 1
		},
		{
			"id": "supertonic-fi-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "fi",
			"style": 2
		},
		{
			"id": "supertonic-fi-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "fi",
			"style": 3
		},
		{
			"id": "supertonic-fi-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "fi",
			"style": 4
		},
		{
			"id": "supertonic-fi-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "fi",
			"style": 5
		},
		{
			"id": "supertonic-fi-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "fi",
			"style": 6
		},
		{
			"id": "supertonic-fi-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "fi",
			"style": 7
		},
		{
			"id": "supertonic-fi-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "fi",
			"style": 8
		},
		{
			"id": "supertonic-fi-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "fi",
			"style": 9
		}
	],
	"fr": [
		{
			"id": "piper-tom-medium",
			"name": "Piper Tom (M, medium)",
			"engine": "piper",
			"downloadSize": "~64 MB · 44 kHz",
			"downloadBytes": 63511038,
			"processing": {
				"lowShelf": {
					"frequency": 200,
					"gainDb": 0
				},
				"body": {
					"frequency": 500,
					"gainDb": 0,
					"q": 1
				},
				"presence": {
					"frequency": 1200,
					"gainDb": 0,
					"q": 0.9
				},
				"highShelf": {
					"frequency": 3200,
					"gainDb": 5
				},
				"dynamics": {
					"threshold": -20,
					"knee": 6,
					"ratio": 8,
					"attack": 0.003,
					"release": 0.25
				}
			},
			"approval": {
				"status": "approved",
				"by": "Human listening test — ranked 1st",
				"at": "2026-09-13",
				"evidence": "docs/benchmarks/tts.md"
			},
			"voicePath": "fr/fr_FR/tom/medium/fr_FR-tom-medium.onnx",
			"samplePath": "fr/fr_FR/tom/medium/samples/speaker_0.mp3"
		},
		{
			"id": "piper-upmc-medium",
			"name": "Piper UPMC (medium)",
			"engine": "piper",
			"downloadSize": "~77 MB · 22 kHz · 2 speakers",
			"downloadBytes": 76753841,
			"processing": null,
			"approval": {
				"status": "approved",
				"by": "Human listening test — ranked 2nd (jessica)",
				"at": "2026-09-13",
				"evidence": "docs/benchmarks/tts.md"
			},
			"voicePath": "fr/fr_FR/upmc/medium/fr_FR-upmc-medium.onnx",
			"samplePath": "fr/fr_FR/upmc/medium/samples/speaker_0.mp3"
		},
		{
			"id": "piper-siwis-medium",
			"name": "Piper Siwis (F, medium)",
			"engine": "piper",
			"downloadSize": "~63 MB · 22 kHz",
			"downloadBytes": 63221984,
			"processing": null,
			"approval": {
				"status": "approved",
				"by": "Human listening test — ranked 3rd",
				"at": "2026-09-13",
				"evidence": "docs/benchmarks/tts.md"
			},
			"voicePath": "fr/fr_FR/siwis/medium/fr_FR-siwis-medium.onnx",
			"samplePath": "fr/fr_FR/siwis/medium/samples/speaker_0.mp3"
		},
		{
			"id": "piper-mls-medium",
			"name": "Piper MLS (medium)",
			"engine": "piper",
			"downloadSize": "~77 MB · 22 kHz · 125 speakers",
			"downloadBytes": 76733750,
			"processing": null,
			"approval": {
				"status": "approved",
				"by": "Listening test — kept unranked for later auditioning",
				"at": "2026-09-13",
				"evidence": "docs/benchmarks/tts.md"
			},
			"voicePath": "fr/fr_FR/mls/medium/fr_FR-mls-medium.onnx",
			"samplePath": "fr/fr_FR/mls/medium/samples/speaker_0.mp3"
		},
		{
			"id": "supertonic-fr-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "fr",
			"style": 0
		},
		{
			"id": "supertonic-fr-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "fr",
			"style": 1
		},
		{
			"id": "supertonic-fr-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "fr",
			"style": 2
		},
		{
			"id": "supertonic-fr-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "fr",
			"style": 3
		},
		{
			"id": "supertonic-fr-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "fr",
			"style": 4
		},
		{
			"id": "supertonic-fr-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "fr",
			"style": 5
		},
		{
			"id": "supertonic-fr-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "fr",
			"style": 6
		},
		{
			"id": "supertonic-fr-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "fr",
			"style": 7
		},
		{
			"id": "supertonic-fr-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "fr",
			"style": 8
		},
		{
			"id": "supertonic-fr-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "fr",
			"style": 9
		}
	],
	"hi": [
		{
			"id": "supertonic-hi-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hi",
			"style": 0
		},
		{
			"id": "supertonic-hi-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hi",
			"style": 1
		},
		{
			"id": "supertonic-hi-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hi",
			"style": 2
		},
		{
			"id": "supertonic-hi-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hi",
			"style": 3
		},
		{
			"id": "supertonic-hi-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hi",
			"style": 4
		},
		{
			"id": "supertonic-hi-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hi",
			"style": 5
		},
		{
			"id": "supertonic-hi-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hi",
			"style": 6
		},
		{
			"id": "supertonic-hi-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hi",
			"style": 7
		},
		{
			"id": "supertonic-hi-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hi",
			"style": 8
		},
		{
			"id": "supertonic-hi-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hi",
			"style": 9
		}
	],
	"hr": [
		{
			"id": "supertonic-hr-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hr",
			"style": 0
		},
		{
			"id": "supertonic-hr-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hr",
			"style": 1
		},
		{
			"id": "supertonic-hr-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hr",
			"style": 2
		},
		{
			"id": "supertonic-hr-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hr",
			"style": 3
		},
		{
			"id": "supertonic-hr-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hr",
			"style": 4
		},
		{
			"id": "supertonic-hr-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hr",
			"style": 5
		},
		{
			"id": "supertonic-hr-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hr",
			"style": 6
		},
		{
			"id": "supertonic-hr-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hr",
			"style": 7
		},
		{
			"id": "supertonic-hr-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hr",
			"style": 8
		},
		{
			"id": "supertonic-hr-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hr",
			"style": 9
		}
	],
	"hu": [
		{
			"id": "supertonic-hu-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hu",
			"style": 0
		},
		{
			"id": "supertonic-hu-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hu",
			"style": 1
		},
		{
			"id": "supertonic-hu-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hu",
			"style": 2
		},
		{
			"id": "supertonic-hu-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hu",
			"style": 3
		},
		{
			"id": "supertonic-hu-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hu",
			"style": 4
		},
		{
			"id": "supertonic-hu-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hu",
			"style": 5
		},
		{
			"id": "supertonic-hu-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hu",
			"style": 6
		},
		{
			"id": "supertonic-hu-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hu",
			"style": 7
		},
		{
			"id": "supertonic-hu-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hu",
			"style": 8
		},
		{
			"id": "supertonic-hu-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "hu",
			"style": 9
		}
	],
	"id": [
		{
			"id": "supertonic-id-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "id",
			"style": 0
		},
		{
			"id": "supertonic-id-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "id",
			"style": 1
		},
		{
			"id": "supertonic-id-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "id",
			"style": 2
		},
		{
			"id": "supertonic-id-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "id",
			"style": 3
		},
		{
			"id": "supertonic-id-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "id",
			"style": 4
		},
		{
			"id": "supertonic-id-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "id",
			"style": 5
		},
		{
			"id": "supertonic-id-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "id",
			"style": 6
		},
		{
			"id": "supertonic-id-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "id",
			"style": 7
		},
		{
			"id": "supertonic-id-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "id",
			"style": 8
		},
		{
			"id": "supertonic-id-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "id",
			"style": 9
		}
	],
	"it": [
		{
			"id": "supertonic-it-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "it",
			"style": 0
		},
		{
			"id": "supertonic-it-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "it",
			"style": 1
		},
		{
			"id": "supertonic-it-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "it",
			"style": 2
		},
		{
			"id": "supertonic-it-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "it",
			"style": 3
		},
		{
			"id": "supertonic-it-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "it",
			"style": 4
		},
		{
			"id": "supertonic-it-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "it",
			"style": 5
		},
		{
			"id": "supertonic-it-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "it",
			"style": 6
		},
		{
			"id": "supertonic-it-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "it",
			"style": 7
		},
		{
			"id": "supertonic-it-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "it",
			"style": 8
		},
		{
			"id": "supertonic-it-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "it",
			"style": 9
		}
	],
	"ja": [
		{
			"id": "piper-plus-css10-ja",
			"name": "CSS10 (F) · piper-plus",
			"engine": "piper-plus",
			"downloadSize": "~40 MB voice + 20 MB Japanese dictionary · 22 kHz",
			"downloadBytes": 99730591,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Not yet tested — needs a human listening test / transcript review. Dataset: CSS10 Japanese (public-domain audiobook)",
				"at": "2026-09-25",
				"evidence": "docs/benchmarks/tts.md, docs/benchmarks/stt.md"
			},
			"voicePath": "https://huggingface.co/ayousanz/piper-plus-css10-ja-6lang/resolve/main/css10-ja-6lang-fp16.onnx",
			"modelLanguage": "ja"
		},
		{
			"id": "piper-plus-mera",
			"name": "Mera (F) · piper-plus",
			"engine": "piper-plus",
			"downloadSize": "~39 MB voice + 20 MB Japanese dictionary · 22 kHz",
			"downloadBytes": 99492196,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Not yet tested — needs a human listening test / transcript review. Licence: Apache-2.0",
				"at": "2026-09-25",
				"evidence": "docs/benchmarks/tts.md, docs/benchmarks/stt.md"
			},
			"voicePath": "https://huggingface.co/kizuna-intelligence/piper-plus-mera-multilingual/resolve/main/mera-multilingual.onnx",
			"modelLanguage": "ja"
		},
		{
			"id": "piper-plus-tsukuyomi",
			"name": "Tsukuyomi-chan (F) · piper-plus",
			"engine": "piper-plus",
			"downloadSize": "~40 MB voice + 20 MB Japanese dictionary · 22 kHz",
			"downloadBytes": 99730591,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Not yet tested — needs a human listening test / transcript review. Licence: Tsukuyomi-chan corpus terms (credit required)",
				"at": "2026-09-25",
				"evidence": "docs/benchmarks/tts.md, docs/benchmarks/stt.md"
			},
			"voicePath": "https://huggingface.co/ayousanz/piper-plus-tsukuyomi-chan/resolve/main/tsukuyomi-chan-6lang-fp16.onnx",
			"modelLanguage": "ja"
		},
		{
			"id": "supertonic-ja-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ja",
			"style": 0
		},
		{
			"id": "supertonic-ja-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ja",
			"style": 1
		},
		{
			"id": "supertonic-ja-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ja",
			"style": 2
		},
		{
			"id": "supertonic-ja-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ja",
			"style": 3
		},
		{
			"id": "supertonic-ja-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ja",
			"style": 4
		},
		{
			"id": "supertonic-ja-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ja",
			"style": 5
		},
		{
			"id": "supertonic-ja-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ja",
			"style": 6
		},
		{
			"id": "supertonic-ja-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ja",
			"style": 7
		},
		{
			"id": "supertonic-ja-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ja",
			"style": 8
		},
		{
			"id": "supertonic-ja-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ja",
			"style": 9
		}
	],
	"ko": [
		{
			"id": "supertonic-ko-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ko",
			"style": 0
		},
		{
			"id": "supertonic-ko-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ko",
			"style": 1
		},
		{
			"id": "supertonic-ko-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ko",
			"style": 2
		},
		{
			"id": "supertonic-ko-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ko",
			"style": 3
		},
		{
			"id": "supertonic-ko-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ko",
			"style": 4
		},
		{
			"id": "supertonic-ko-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ko",
			"style": 5
		},
		{
			"id": "supertonic-ko-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ko",
			"style": 6
		},
		{
			"id": "supertonic-ko-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ko",
			"style": 7
		},
		{
			"id": "supertonic-ko-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ko",
			"style": 8
		},
		{
			"id": "supertonic-ko-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ko",
			"style": 9
		}
	],
	"lt": [
		{
			"id": "supertonic-lt-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "lt",
			"style": 0
		},
		{
			"id": "supertonic-lt-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "lt",
			"style": 1
		},
		{
			"id": "supertonic-lt-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "lt",
			"style": 2
		},
		{
			"id": "supertonic-lt-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "lt",
			"style": 3
		},
		{
			"id": "supertonic-lt-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "lt",
			"style": 4
		},
		{
			"id": "supertonic-lt-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "lt",
			"style": 5
		},
		{
			"id": "supertonic-lt-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "lt",
			"style": 6
		},
		{
			"id": "supertonic-lt-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "lt",
			"style": 7
		},
		{
			"id": "supertonic-lt-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "lt",
			"style": 8
		},
		{
			"id": "supertonic-lt-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "lt",
			"style": 9
		}
	],
	"lv": [
		{
			"id": "supertonic-lv-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "lv",
			"style": 0
		},
		{
			"id": "supertonic-lv-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "lv",
			"style": 1
		},
		{
			"id": "supertonic-lv-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "lv",
			"style": 2
		},
		{
			"id": "supertonic-lv-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "lv",
			"style": 3
		},
		{
			"id": "supertonic-lv-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "lv",
			"style": 4
		},
		{
			"id": "supertonic-lv-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "lv",
			"style": 5
		},
		{
			"id": "supertonic-lv-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "lv",
			"style": 6
		},
		{
			"id": "supertonic-lv-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "lv",
			"style": 7
		},
		{
			"id": "supertonic-lv-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "lv",
			"style": 8
		},
		{
			"id": "supertonic-lv-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "lv",
			"style": 9
		}
	],
	"nl": [
		{
			"id": "supertonic-nl-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "nl",
			"style": 0
		},
		{
			"id": "supertonic-nl-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "nl",
			"style": 1
		},
		{
			"id": "supertonic-nl-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "nl",
			"style": 2
		},
		{
			"id": "supertonic-nl-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "nl",
			"style": 3
		},
		{
			"id": "supertonic-nl-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "nl",
			"style": 4
		},
		{
			"id": "supertonic-nl-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "nl",
			"style": 5
		},
		{
			"id": "supertonic-nl-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "nl",
			"style": 6
		},
		{
			"id": "supertonic-nl-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "nl",
			"style": 7
		},
		{
			"id": "supertonic-nl-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "nl",
			"style": 8
		},
		{
			"id": "supertonic-nl-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "nl",
			"style": 9
		}
	],
	"pl": [
		{
			"id": "supertonic-pl-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "pl",
			"style": 0
		},
		{
			"id": "supertonic-pl-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "pl",
			"style": 1
		},
		{
			"id": "supertonic-pl-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "pl",
			"style": 2
		},
		{
			"id": "supertonic-pl-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "pl",
			"style": 3
		},
		{
			"id": "supertonic-pl-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "pl",
			"style": 4
		},
		{
			"id": "supertonic-pl-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "pl",
			"style": 5
		},
		{
			"id": "supertonic-pl-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "pl",
			"style": 6
		},
		{
			"id": "supertonic-pl-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "pl",
			"style": 7
		},
		{
			"id": "supertonic-pl-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "pl",
			"style": 8
		},
		{
			"id": "supertonic-pl-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "pl",
			"style": 9
		}
	],
	"pt": [
		{
			"id": "supertonic-pt-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "pt",
			"style": 0
		},
		{
			"id": "supertonic-pt-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "pt",
			"style": 1
		},
		{
			"id": "supertonic-pt-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "pt",
			"style": 2
		},
		{
			"id": "supertonic-pt-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "pt",
			"style": 3
		},
		{
			"id": "supertonic-pt-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "pt",
			"style": 4
		},
		{
			"id": "supertonic-pt-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "pt",
			"style": 5
		},
		{
			"id": "supertonic-pt-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "pt",
			"style": 6
		},
		{
			"id": "supertonic-pt-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "pt",
			"style": 7
		},
		{
			"id": "supertonic-pt-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "pt",
			"style": 8
		},
		{
			"id": "supertonic-pt-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "pt",
			"style": 9
		}
	],
	"ro": [
		{
			"id": "supertonic-ro-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ro",
			"style": 0
		},
		{
			"id": "supertonic-ro-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ro",
			"style": 1
		},
		{
			"id": "supertonic-ro-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ro",
			"style": 2
		},
		{
			"id": "supertonic-ro-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ro",
			"style": 3
		},
		{
			"id": "supertonic-ro-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ro",
			"style": 4
		},
		{
			"id": "supertonic-ro-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ro",
			"style": 5
		},
		{
			"id": "supertonic-ro-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ro",
			"style": 6
		},
		{
			"id": "supertonic-ro-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ro",
			"style": 7
		},
		{
			"id": "supertonic-ro-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ro",
			"style": 8
		},
		{
			"id": "supertonic-ro-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ro",
			"style": 9
		}
	],
	"ru": [
		{
			"id": "supertonic-ru-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ru",
			"style": 0
		},
		{
			"id": "supertonic-ru-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ru",
			"style": 1
		},
		{
			"id": "supertonic-ru-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ru",
			"style": 2
		},
		{
			"id": "supertonic-ru-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ru",
			"style": 3
		},
		{
			"id": "supertonic-ru-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ru",
			"style": 4
		},
		{
			"id": "supertonic-ru-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ru",
			"style": 5
		},
		{
			"id": "supertonic-ru-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ru",
			"style": 6
		},
		{
			"id": "supertonic-ru-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ru",
			"style": 7
		},
		{
			"id": "supertonic-ru-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ru",
			"style": 8
		},
		{
			"id": "supertonic-ru-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "ru",
			"style": 9
		}
	],
	"sk": [
		{
			"id": "supertonic-sk-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sk",
			"style": 0
		},
		{
			"id": "supertonic-sk-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sk",
			"style": 1
		},
		{
			"id": "supertonic-sk-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sk",
			"style": 2
		},
		{
			"id": "supertonic-sk-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sk",
			"style": 3
		},
		{
			"id": "supertonic-sk-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sk",
			"style": 4
		},
		{
			"id": "supertonic-sk-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sk",
			"style": 5
		},
		{
			"id": "supertonic-sk-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sk",
			"style": 6
		},
		{
			"id": "supertonic-sk-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sk",
			"style": 7
		},
		{
			"id": "supertonic-sk-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sk",
			"style": 8
		},
		{
			"id": "supertonic-sk-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sk",
			"style": 9
		}
	],
	"sl": [
		{
			"id": "supertonic-sl-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sl",
			"style": 0
		},
		{
			"id": "supertonic-sl-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sl",
			"style": 1
		},
		{
			"id": "supertonic-sl-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sl",
			"style": 2
		},
		{
			"id": "supertonic-sl-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sl",
			"style": 3
		},
		{
			"id": "supertonic-sl-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sl",
			"style": 4
		},
		{
			"id": "supertonic-sl-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sl",
			"style": 5
		},
		{
			"id": "supertonic-sl-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sl",
			"style": 6
		},
		{
			"id": "supertonic-sl-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sl",
			"style": 7
		},
		{
			"id": "supertonic-sl-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sl",
			"style": 8
		},
		{
			"id": "supertonic-sl-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sl",
			"style": 9
		}
	],
	"sv": [
		{
			"id": "supertonic-sv-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sv",
			"style": 0
		},
		{
			"id": "supertonic-sv-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sv",
			"style": 1
		},
		{
			"id": "supertonic-sv-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sv",
			"style": 2
		},
		{
			"id": "supertonic-sv-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sv",
			"style": 3
		},
		{
			"id": "supertonic-sv-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sv",
			"style": 4
		},
		{
			"id": "supertonic-sv-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sv",
			"style": 5
		},
		{
			"id": "supertonic-sv-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sv",
			"style": 6
		},
		{
			"id": "supertonic-sv-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sv",
			"style": 7
		},
		{
			"id": "supertonic-sv-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sv",
			"style": 8
		},
		{
			"id": "supertonic-sv-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "sv",
			"style": 9
		}
	],
	"tr": [
		{
			"id": "supertonic-tr-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "tr",
			"style": 0
		},
		{
			"id": "supertonic-tr-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "tr",
			"style": 1
		},
		{
			"id": "supertonic-tr-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "tr",
			"style": 2
		},
		{
			"id": "supertonic-tr-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "tr",
			"style": 3
		},
		{
			"id": "supertonic-tr-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "tr",
			"style": 4
		},
		{
			"id": "supertonic-tr-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "tr",
			"style": 5
		},
		{
			"id": "supertonic-tr-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "tr",
			"style": 6
		},
		{
			"id": "supertonic-tr-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "tr",
			"style": 7
		},
		{
			"id": "supertonic-tr-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "tr",
			"style": 8
		},
		{
			"id": "supertonic-tr-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "tr",
			"style": 9
		}
	],
	"uk": [
		{
			"id": "supertonic-uk-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "uk",
			"style": 0
		},
		{
			"id": "supertonic-uk-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "uk",
			"style": 1
		},
		{
			"id": "supertonic-uk-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "uk",
			"style": 2
		},
		{
			"id": "supertonic-uk-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "uk",
			"style": 3
		},
		{
			"id": "supertonic-uk-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "uk",
			"style": 4
		},
		{
			"id": "supertonic-uk-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "uk",
			"style": 5
		},
		{
			"id": "supertonic-uk-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "uk",
			"style": 6
		},
		{
			"id": "supertonic-uk-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "uk",
			"style": 7
		},
		{
			"id": "supertonic-uk-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "uk",
			"style": 8
		},
		{
			"id": "supertonic-uk-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "uk",
			"style": 9
		}
	],
	"ur": [
		{
			"id": "piper-ur-fasih-medium",
			"name": "Piper Fasih (M)",
			"engine": "piper",
			"downloadSize": "~65 MB · 22 kHz",
			"downloadBytes": 64832023,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Not yet tested — the learner auditions the samples in Settings and picks one",
				"at": "2026-11-01",
				"evidence": "docs/benchmarks/tts.md"
			},
			"voicePath": "ur/ur_PK/fasih/medium/ur_PK-fasih-medium.onnx",
			"samplePath": "ur/ur_PK/fasih/medium/samples/speaker_0.mp3"
		},
		{
			"id": "piper-ur-aegis-female-medium",
			"name": "Piper Aegis (F)",
			"engine": "piper",
			"downloadSize": "~64 MB · 22 kHz",
			"downloadBytes": 63515589,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Not yet tested — the learner auditions the samples in Settings and picks one",
				"at": "2026-11-01",
				"evidence": "docs/benchmarks/tts.md"
			},
			"voicePath": "ur/ur_PK/aegis_female/medium/ur_PK-aegis_female-medium.onnx",
			"samplePath": "ur/ur_PK/aegis_female/medium/samples/speaker_0.mp3"
		}
	],
	"vi": [
		{
			"id": "supertonic-vi-f1",
			"name": "Supertonic F1 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "vi",
			"style": 0
		},
		{
			"id": "supertonic-vi-f2",
			"name": "Supertonic F2 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "vi",
			"style": 1
		},
		{
			"id": "supertonic-vi-f3",
			"name": "Supertonic F3 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "vi",
			"style": 2
		},
		{
			"id": "supertonic-vi-f4",
			"name": "Supertonic F4 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "vi",
			"style": 3
		},
		{
			"id": "supertonic-vi-f5",
			"name": "Supertonic F5 (female)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "vi",
			"style": 4
		},
		{
			"id": "supertonic-vi-m1",
			"name": "Supertonic M1 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "vi",
			"style": 5
		},
		{
			"id": "supertonic-vi-m2",
			"name": "Supertonic M2 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "vi",
			"style": 6
		},
		{
			"id": "supertonic-vi-m3",
			"name": "Supertonic M3 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "vi",
			"style": 7
		},
		{
			"id": "supertonic-vi-m4",
			"name": "Supertonic M4 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "vi",
			"style": 8
		},
		{
			"id": "supertonic-vi-m5",
			"name": "Supertonic M5 (male)",
			"engine": "supertonic",
			"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
			"downloadBytes": 145295768,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
				"at": "2026-11-08",
				"evidence": "docs/benchmarks/tts.md"
			},
			"language": "vi",
			"style": 9
		}
	],
	"zh": [
		{
			"id": "piper-zh-huayan-medium",
			"name": "Piper Huayan",
			"engine": "piper",
			"downloadSize": "~63 MB · 22 kHz",
			"downloadBytes": 63201294,
			"processing": null,
			"approval": {
				"status": "candidate",
				"by": "Not yet tested — the learner auditions the samples in Settings and picks one",
				"at": "2026-11-01",
				"evidence": "docs/benchmarks/tts.md"
			},
			"voicePath": "zh/zh_CN/huayan/medium/zh_CN-huayan-medium.onnx",
			"samplePath": "zh/zh_CN/huayan/medium/samples/speaker_0.mp3"
		}
	]
};

/** Every on-device voice across all languages. */
export const ALL_VOICES: readonly LanguageVoice[] = [
	{
		"id": "supertonic-ar-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ar",
		"style": 0
	},
	{
		"id": "supertonic-ar-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ar",
		"style": 1
	},
	{
		"id": "supertonic-ar-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ar",
		"style": 2
	},
	{
		"id": "supertonic-ar-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ar",
		"style": 3
	},
	{
		"id": "supertonic-ar-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ar",
		"style": 4
	},
	{
		"id": "supertonic-ar-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ar",
		"style": 5
	},
	{
		"id": "supertonic-ar-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ar",
		"style": 6
	},
	{
		"id": "supertonic-ar-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ar",
		"style": 7
	},
	{
		"id": "supertonic-ar-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ar",
		"style": 8
	},
	{
		"id": "supertonic-ar-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ar",
		"style": 9
	},
	{
		"id": "supertonic-bg-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "bg",
		"style": 0
	},
	{
		"id": "supertonic-bg-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "bg",
		"style": 1
	},
	{
		"id": "supertonic-bg-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "bg",
		"style": 2
	},
	{
		"id": "supertonic-bg-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "bg",
		"style": 3
	},
	{
		"id": "supertonic-bg-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "bg",
		"style": 4
	},
	{
		"id": "supertonic-bg-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "bg",
		"style": 5
	},
	{
		"id": "supertonic-bg-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "bg",
		"style": 6
	},
	{
		"id": "supertonic-bg-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "bg",
		"style": 7
	},
	{
		"id": "supertonic-bg-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "bg",
		"style": 8
	},
	{
		"id": "supertonic-bg-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "bg",
		"style": 9
	},
	{
		"id": "piper-bn-google-medium",
		"name": "Piper Google (Bangladesh)",
		"engine": "piper",
		"downloadSize": "~77 MB · 22 kHz",
		"downloadBytes": 76782515,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Not yet tested — the learner auditions the samples in Settings and picks one",
			"at": "2026-11-01",
			"evidence": "docs/benchmarks/tts.md"
		},
		"voicePath": "bn/bn_BD/google/medium/bn_BD-google-medium.onnx",
		"samplePath": "bn/bn_BD/google/medium/samples/speaker_0.mp3"
	},
	{
		"id": "supertonic-cs-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "cs",
		"style": 0
	},
	{
		"id": "supertonic-cs-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "cs",
		"style": 1
	},
	{
		"id": "supertonic-cs-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "cs",
		"style": 2
	},
	{
		"id": "supertonic-cs-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "cs",
		"style": 3
	},
	{
		"id": "supertonic-cs-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "cs",
		"style": 4
	},
	{
		"id": "supertonic-cs-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "cs",
		"style": 5
	},
	{
		"id": "supertonic-cs-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "cs",
		"style": 6
	},
	{
		"id": "supertonic-cs-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "cs",
		"style": 7
	},
	{
		"id": "supertonic-cs-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "cs",
		"style": 8
	},
	{
		"id": "supertonic-cs-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "cs",
		"style": 9
	},
	{
		"id": "supertonic-da-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "da",
		"style": 0
	},
	{
		"id": "supertonic-da-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "da",
		"style": 1
	},
	{
		"id": "supertonic-da-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "da",
		"style": 2
	},
	{
		"id": "supertonic-da-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "da",
		"style": 3
	},
	{
		"id": "supertonic-da-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "da",
		"style": 4
	},
	{
		"id": "supertonic-da-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "da",
		"style": 5
	},
	{
		"id": "supertonic-da-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "da",
		"style": 6
	},
	{
		"id": "supertonic-da-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "da",
		"style": 7
	},
	{
		"id": "supertonic-da-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "da",
		"style": 8
	},
	{
		"id": "supertonic-da-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "da",
		"style": 9
	},
	{
		"id": "supertonic-de-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "de",
		"style": 0
	},
	{
		"id": "supertonic-de-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "de",
		"style": 1
	},
	{
		"id": "supertonic-de-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "de",
		"style": 2
	},
	{
		"id": "supertonic-de-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "de",
		"style": 3
	},
	{
		"id": "supertonic-de-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "de",
		"style": 4
	},
	{
		"id": "supertonic-de-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "de",
		"style": 5
	},
	{
		"id": "supertonic-de-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "de",
		"style": 6
	},
	{
		"id": "supertonic-de-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "de",
		"style": 7
	},
	{
		"id": "supertonic-de-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "de",
		"style": 8
	},
	{
		"id": "supertonic-de-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "de",
		"style": 9
	},
	{
		"id": "supertonic-el-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "el",
		"style": 0
	},
	{
		"id": "supertonic-el-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "el",
		"style": 1
	},
	{
		"id": "supertonic-el-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "el",
		"style": 2
	},
	{
		"id": "supertonic-el-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "el",
		"style": 3
	},
	{
		"id": "supertonic-el-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "el",
		"style": 4
	},
	{
		"id": "supertonic-el-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "el",
		"style": 5
	},
	{
		"id": "supertonic-el-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "el",
		"style": 6
	},
	{
		"id": "supertonic-el-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "el",
		"style": 7
	},
	{
		"id": "supertonic-el-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "el",
		"style": 8
	},
	{
		"id": "supertonic-el-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "el",
		"style": 9
	},
	{
		"id": "piper-en-ryan-medium",
		"name": "Piper Ryan (M, US)",
		"engine": "piper",
		"downloadSize": "~63 MB · 22 kHz",
		"downloadBytes": 63221984,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Not yet tested — the learner auditions the samples in Settings and picks one",
			"at": "2026-11-01",
			"evidence": "docs/benchmarks/tts.md"
		},
		"voicePath": "en/en_US/ryan/medium/en_US-ryan-medium.onnx",
		"samplePath": "en/en_US/ryan/medium/samples/speaker_0.mp3"
	},
	{
		"id": "piper-en-lessac-medium",
		"name": "Piper Lessac (F, US)",
		"engine": "piper",
		"downloadSize": "~63 MB · 22 kHz",
		"downloadBytes": 63201294,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Not yet tested — the learner auditions the samples in Settings and picks one",
			"at": "2026-11-01",
			"evidence": "docs/benchmarks/tts.md"
		},
		"voicePath": "en/en_US/lessac/medium/en_US-lessac-medium.onnx",
		"samplePath": "en/en_US/lessac/medium/samples/speaker_0.mp3"
	},
	{
		"id": "piper-en-alan-medium",
		"name": "Piper Alan (M, UK)",
		"engine": "piper",
		"downloadSize": "~63 MB · 22 kHz",
		"downloadBytes": 63201294,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Not yet tested — the learner auditions the samples in Settings and picks one",
			"at": "2026-11-01",
			"evidence": "docs/benchmarks/tts.md"
		},
		"voicePath": "en/en_GB/alan/medium/en_GB-alan-medium.onnx",
		"samplePath": "en/en_GB/alan/medium/samples/speaker_0.mp3"
	},
	{
		"id": "piper-en-alba-medium",
		"name": "Piper Alba (F, UK)",
		"engine": "piper",
		"downloadSize": "~63 MB · 22 kHz",
		"downloadBytes": 63221984,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Not yet tested — the learner auditions the samples in Settings and picks one",
			"at": "2026-11-01",
			"evidence": "docs/benchmarks/tts.md"
		},
		"voicePath": "en/en_GB/alba/medium/en_GB-alba-medium.onnx",
		"samplePath": "en/en_GB/alba/medium/samples/speaker_0.mp3"
	},
	{
		"id": "supertonic-en-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "en",
		"style": 0
	},
	{
		"id": "supertonic-en-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "en",
		"style": 1
	},
	{
		"id": "supertonic-en-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "en",
		"style": 2
	},
	{
		"id": "supertonic-en-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "en",
		"style": 3
	},
	{
		"id": "supertonic-en-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "en",
		"style": 4
	},
	{
		"id": "supertonic-en-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "en",
		"style": 5
	},
	{
		"id": "supertonic-en-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "en",
		"style": 6
	},
	{
		"id": "supertonic-en-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "en",
		"style": 7
	},
	{
		"id": "supertonic-en-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "en",
		"style": 8
	},
	{
		"id": "supertonic-en-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "en",
		"style": 9
	},
	{
		"id": "supertonic-es-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "es",
		"style": 0
	},
	{
		"id": "supertonic-es-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "es",
		"style": 1
	},
	{
		"id": "supertonic-es-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "es",
		"style": 2
	},
	{
		"id": "supertonic-es-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "es",
		"style": 3
	},
	{
		"id": "supertonic-es-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "es",
		"style": 4
	},
	{
		"id": "supertonic-es-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "es",
		"style": 5
	},
	{
		"id": "supertonic-es-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "es",
		"style": 6
	},
	{
		"id": "supertonic-es-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "es",
		"style": 7
	},
	{
		"id": "supertonic-es-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "es",
		"style": 8
	},
	{
		"id": "supertonic-es-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "es",
		"style": 9
	},
	{
		"id": "supertonic-et-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "et",
		"style": 0
	},
	{
		"id": "supertonic-et-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "et",
		"style": 1
	},
	{
		"id": "supertonic-et-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "et",
		"style": 2
	},
	{
		"id": "supertonic-et-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "et",
		"style": 3
	},
	{
		"id": "supertonic-et-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "et",
		"style": 4
	},
	{
		"id": "supertonic-et-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "et",
		"style": 5
	},
	{
		"id": "supertonic-et-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "et",
		"style": 6
	},
	{
		"id": "supertonic-et-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "et",
		"style": 7
	},
	{
		"id": "supertonic-et-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "et",
		"style": 8
	},
	{
		"id": "supertonic-et-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "et",
		"style": 9
	},
	{
		"id": "piper-fa-amir-medium",
		"name": "Piper Amir",
		"engine": "piper",
		"downloadSize": "~63 MB · 22 kHz",
		"downloadBytes": 63221984,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Not yet tested — the learner auditions the samples in Settings and picks one",
			"at": "2026-11-01",
			"evidence": "docs/benchmarks/tts.md"
		},
		"voicePath": "fa/fa_IR/amir/medium/fa_IR-amir-medium.onnx",
		"samplePath": "fa/fa_IR/amir/medium/samples/speaker_0.mp3"
	},
	{
		"id": "piper-fa-ganji-medium",
		"name": "Piper Ganji",
		"engine": "piper",
		"downloadSize": "~64 MB · 22 kHz",
		"downloadBytes": 63516050,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Not yet tested — the learner auditions the samples in Settings and picks one",
			"at": "2026-11-01",
			"evidence": "docs/benchmarks/tts.md"
		},
		"voicePath": "fa/fa_IR/ganji/medium/fa_IR-ganji-medium.onnx",
		"samplePath": "fa/fa_IR/ganji/medium/samples/speaker_0.mp3"
	},
	{
		"id": "piper-fa-ganji-adabi-medium",
		"name": "Piper Ganji Adabi",
		"engine": "piper",
		"downloadSize": "~64 MB · 22 kHz",
		"downloadBytes": 63516050,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Not yet tested — the learner auditions the samples in Settings and picks one",
			"at": "2026-11-01",
			"evidence": "docs/benchmarks/tts.md"
		},
		"voicePath": "fa/fa_IR/ganji_adabi/medium/fa_IR-ganji_adabi-medium.onnx",
		"samplePath": "fa/fa_IR/ganji_adabi/medium/samples/speaker_0.mp3"
	},
	{
		"id": "piper-fa-gyro-medium",
		"name": "Piper Gyro",
		"engine": "piper",
		"downloadSize": "~63 MB · 22 kHz",
		"downloadBytes": 63122309,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Not yet tested — the learner auditions the samples in Settings and picks one",
			"at": "2026-11-01",
			"evidence": "docs/benchmarks/tts.md"
		},
		"voicePath": "fa/fa_IR/gyro/medium/fa_IR-gyro-medium.onnx",
		"samplePath": "fa/fa_IR/gyro/medium/samples/speaker_0.mp3"
	},
	{
		"id": "piper-fa-reza-ibrahim-medium",
		"name": "Piper Reza Ibrahim",
		"engine": "piper",
		"downloadSize": "~64 MB · 22 kHz",
		"downloadBytes": 63511038,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Not yet tested — the learner auditions the samples in Settings and picks one",
			"at": "2026-11-01",
			"evidence": "docs/benchmarks/tts.md"
		},
		"voicePath": "fa/fa_IR/reza_ibrahim/medium/fa_IR-reza_ibrahim-medium.onnx",
		"samplePath": "fa/fa_IR/reza_ibrahim/medium/samples/speaker_0.mp3"
	},
	{
		"id": "supertonic-fi-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "fi",
		"style": 0
	},
	{
		"id": "supertonic-fi-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "fi",
		"style": 1
	},
	{
		"id": "supertonic-fi-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "fi",
		"style": 2
	},
	{
		"id": "supertonic-fi-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "fi",
		"style": 3
	},
	{
		"id": "supertonic-fi-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "fi",
		"style": 4
	},
	{
		"id": "supertonic-fi-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "fi",
		"style": 5
	},
	{
		"id": "supertonic-fi-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "fi",
		"style": 6
	},
	{
		"id": "supertonic-fi-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "fi",
		"style": 7
	},
	{
		"id": "supertonic-fi-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "fi",
		"style": 8
	},
	{
		"id": "supertonic-fi-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "fi",
		"style": 9
	},
	{
		"id": "piper-tom-medium",
		"name": "Piper Tom (M, medium)",
		"engine": "piper",
		"downloadSize": "~64 MB · 44 kHz",
		"downloadBytes": 63511038,
		"processing": {
			"lowShelf": {
				"frequency": 200,
				"gainDb": 0
			},
			"body": {
				"frequency": 500,
				"gainDb": 0,
				"q": 1
			},
			"presence": {
				"frequency": 1200,
				"gainDb": 0,
				"q": 0.9
			},
			"highShelf": {
				"frequency": 3200,
				"gainDb": 5
			},
			"dynamics": {
				"threshold": -20,
				"knee": 6,
				"ratio": 8,
				"attack": 0.003,
				"release": 0.25
			}
		},
		"approval": {
			"status": "approved",
			"by": "Human listening test — ranked 1st",
			"at": "2026-09-13",
			"evidence": "docs/benchmarks/tts.md"
		},
		"voicePath": "fr/fr_FR/tom/medium/fr_FR-tom-medium.onnx",
		"samplePath": "fr/fr_FR/tom/medium/samples/speaker_0.mp3"
	},
	{
		"id": "piper-upmc-medium",
		"name": "Piper UPMC (medium)",
		"engine": "piper",
		"downloadSize": "~77 MB · 22 kHz · 2 speakers",
		"downloadBytes": 76753841,
		"processing": null,
		"approval": {
			"status": "approved",
			"by": "Human listening test — ranked 2nd (jessica)",
			"at": "2026-09-13",
			"evidence": "docs/benchmarks/tts.md"
		},
		"voicePath": "fr/fr_FR/upmc/medium/fr_FR-upmc-medium.onnx",
		"samplePath": "fr/fr_FR/upmc/medium/samples/speaker_0.mp3"
	},
	{
		"id": "piper-siwis-medium",
		"name": "Piper Siwis (F, medium)",
		"engine": "piper",
		"downloadSize": "~63 MB · 22 kHz",
		"downloadBytes": 63221984,
		"processing": null,
		"approval": {
			"status": "approved",
			"by": "Human listening test — ranked 3rd",
			"at": "2026-09-13",
			"evidence": "docs/benchmarks/tts.md"
		},
		"voicePath": "fr/fr_FR/siwis/medium/fr_FR-siwis-medium.onnx",
		"samplePath": "fr/fr_FR/siwis/medium/samples/speaker_0.mp3"
	},
	{
		"id": "piper-mls-medium",
		"name": "Piper MLS (medium)",
		"engine": "piper",
		"downloadSize": "~77 MB · 22 kHz · 125 speakers",
		"downloadBytes": 76733750,
		"processing": null,
		"approval": {
			"status": "approved",
			"by": "Listening test — kept unranked for later auditioning",
			"at": "2026-09-13",
			"evidence": "docs/benchmarks/tts.md"
		},
		"voicePath": "fr/fr_FR/mls/medium/fr_FR-mls-medium.onnx",
		"samplePath": "fr/fr_FR/mls/medium/samples/speaker_0.mp3"
	},
	{
		"id": "supertonic-fr-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "fr",
		"style": 0
	},
	{
		"id": "supertonic-fr-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "fr",
		"style": 1
	},
	{
		"id": "supertonic-fr-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "fr",
		"style": 2
	},
	{
		"id": "supertonic-fr-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "fr",
		"style": 3
	},
	{
		"id": "supertonic-fr-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "fr",
		"style": 4
	},
	{
		"id": "supertonic-fr-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "fr",
		"style": 5
	},
	{
		"id": "supertonic-fr-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "fr",
		"style": 6
	},
	{
		"id": "supertonic-fr-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "fr",
		"style": 7
	},
	{
		"id": "supertonic-fr-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "fr",
		"style": 8
	},
	{
		"id": "supertonic-fr-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "fr",
		"style": 9
	},
	{
		"id": "supertonic-hi-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hi",
		"style": 0
	},
	{
		"id": "supertonic-hi-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hi",
		"style": 1
	},
	{
		"id": "supertonic-hi-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hi",
		"style": 2
	},
	{
		"id": "supertonic-hi-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hi",
		"style": 3
	},
	{
		"id": "supertonic-hi-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hi",
		"style": 4
	},
	{
		"id": "supertonic-hi-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hi",
		"style": 5
	},
	{
		"id": "supertonic-hi-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hi",
		"style": 6
	},
	{
		"id": "supertonic-hi-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hi",
		"style": 7
	},
	{
		"id": "supertonic-hi-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hi",
		"style": 8
	},
	{
		"id": "supertonic-hi-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hi",
		"style": 9
	},
	{
		"id": "supertonic-hr-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hr",
		"style": 0
	},
	{
		"id": "supertonic-hr-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hr",
		"style": 1
	},
	{
		"id": "supertonic-hr-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hr",
		"style": 2
	},
	{
		"id": "supertonic-hr-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hr",
		"style": 3
	},
	{
		"id": "supertonic-hr-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hr",
		"style": 4
	},
	{
		"id": "supertonic-hr-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hr",
		"style": 5
	},
	{
		"id": "supertonic-hr-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hr",
		"style": 6
	},
	{
		"id": "supertonic-hr-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hr",
		"style": 7
	},
	{
		"id": "supertonic-hr-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hr",
		"style": 8
	},
	{
		"id": "supertonic-hr-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hr",
		"style": 9
	},
	{
		"id": "supertonic-hu-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hu",
		"style": 0
	},
	{
		"id": "supertonic-hu-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hu",
		"style": 1
	},
	{
		"id": "supertonic-hu-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hu",
		"style": 2
	},
	{
		"id": "supertonic-hu-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hu",
		"style": 3
	},
	{
		"id": "supertonic-hu-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hu",
		"style": 4
	},
	{
		"id": "supertonic-hu-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hu",
		"style": 5
	},
	{
		"id": "supertonic-hu-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hu",
		"style": 6
	},
	{
		"id": "supertonic-hu-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hu",
		"style": 7
	},
	{
		"id": "supertonic-hu-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hu",
		"style": 8
	},
	{
		"id": "supertonic-hu-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "hu",
		"style": 9
	},
	{
		"id": "supertonic-id-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "id",
		"style": 0
	},
	{
		"id": "supertonic-id-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "id",
		"style": 1
	},
	{
		"id": "supertonic-id-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "id",
		"style": 2
	},
	{
		"id": "supertonic-id-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "id",
		"style": 3
	},
	{
		"id": "supertonic-id-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "id",
		"style": 4
	},
	{
		"id": "supertonic-id-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "id",
		"style": 5
	},
	{
		"id": "supertonic-id-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "id",
		"style": 6
	},
	{
		"id": "supertonic-id-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "id",
		"style": 7
	},
	{
		"id": "supertonic-id-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "id",
		"style": 8
	},
	{
		"id": "supertonic-id-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "id",
		"style": 9
	},
	{
		"id": "supertonic-it-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "it",
		"style": 0
	},
	{
		"id": "supertonic-it-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "it",
		"style": 1
	},
	{
		"id": "supertonic-it-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "it",
		"style": 2
	},
	{
		"id": "supertonic-it-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "it",
		"style": 3
	},
	{
		"id": "supertonic-it-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "it",
		"style": 4
	},
	{
		"id": "supertonic-it-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "it",
		"style": 5
	},
	{
		"id": "supertonic-it-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "it",
		"style": 6
	},
	{
		"id": "supertonic-it-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "it",
		"style": 7
	},
	{
		"id": "supertonic-it-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "it",
		"style": 8
	},
	{
		"id": "supertonic-it-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "it",
		"style": 9
	},
	{
		"id": "piper-plus-css10-ja",
		"name": "CSS10 (F) · piper-plus",
		"engine": "piper-plus",
		"downloadSize": "~40 MB voice + 20 MB Japanese dictionary · 22 kHz",
		"downloadBytes": 99730591,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Not yet tested — needs a human listening test / transcript review. Dataset: CSS10 Japanese (public-domain audiobook)",
			"at": "2026-09-25",
			"evidence": "docs/benchmarks/tts.md, docs/benchmarks/stt.md"
		},
		"voicePath": "https://huggingface.co/ayousanz/piper-plus-css10-ja-6lang/resolve/main/css10-ja-6lang-fp16.onnx",
		"modelLanguage": "ja"
	},
	{
		"id": "piper-plus-mera",
		"name": "Mera (F) · piper-plus",
		"engine": "piper-plus",
		"downloadSize": "~39 MB voice + 20 MB Japanese dictionary · 22 kHz",
		"downloadBytes": 99492196,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Not yet tested — needs a human listening test / transcript review. Licence: Apache-2.0",
			"at": "2026-09-25",
			"evidence": "docs/benchmarks/tts.md, docs/benchmarks/stt.md"
		},
		"voicePath": "https://huggingface.co/kizuna-intelligence/piper-plus-mera-multilingual/resolve/main/mera-multilingual.onnx",
		"modelLanguage": "ja"
	},
	{
		"id": "piper-plus-tsukuyomi",
		"name": "Tsukuyomi-chan (F) · piper-plus",
		"engine": "piper-plus",
		"downloadSize": "~40 MB voice + 20 MB Japanese dictionary · 22 kHz",
		"downloadBytes": 99730591,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Not yet tested — needs a human listening test / transcript review. Licence: Tsukuyomi-chan corpus terms (credit required)",
			"at": "2026-09-25",
			"evidence": "docs/benchmarks/tts.md, docs/benchmarks/stt.md"
		},
		"voicePath": "https://huggingface.co/ayousanz/piper-plus-tsukuyomi-chan/resolve/main/tsukuyomi-chan-6lang-fp16.onnx",
		"modelLanguage": "ja"
	},
	{
		"id": "supertonic-ja-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ja",
		"style": 0
	},
	{
		"id": "supertonic-ja-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ja",
		"style": 1
	},
	{
		"id": "supertonic-ja-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ja",
		"style": 2
	},
	{
		"id": "supertonic-ja-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ja",
		"style": 3
	},
	{
		"id": "supertonic-ja-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ja",
		"style": 4
	},
	{
		"id": "supertonic-ja-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ja",
		"style": 5
	},
	{
		"id": "supertonic-ja-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ja",
		"style": 6
	},
	{
		"id": "supertonic-ja-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ja",
		"style": 7
	},
	{
		"id": "supertonic-ja-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ja",
		"style": 8
	},
	{
		"id": "supertonic-ja-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ja",
		"style": 9
	},
	{
		"id": "supertonic-ko-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ko",
		"style": 0
	},
	{
		"id": "supertonic-ko-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ko",
		"style": 1
	},
	{
		"id": "supertonic-ko-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ko",
		"style": 2
	},
	{
		"id": "supertonic-ko-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ko",
		"style": 3
	},
	{
		"id": "supertonic-ko-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ko",
		"style": 4
	},
	{
		"id": "supertonic-ko-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ko",
		"style": 5
	},
	{
		"id": "supertonic-ko-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ko",
		"style": 6
	},
	{
		"id": "supertonic-ko-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ko",
		"style": 7
	},
	{
		"id": "supertonic-ko-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ko",
		"style": 8
	},
	{
		"id": "supertonic-ko-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ko",
		"style": 9
	},
	{
		"id": "supertonic-lt-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "lt",
		"style": 0
	},
	{
		"id": "supertonic-lt-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "lt",
		"style": 1
	},
	{
		"id": "supertonic-lt-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "lt",
		"style": 2
	},
	{
		"id": "supertonic-lt-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "lt",
		"style": 3
	},
	{
		"id": "supertonic-lt-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "lt",
		"style": 4
	},
	{
		"id": "supertonic-lt-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "lt",
		"style": 5
	},
	{
		"id": "supertonic-lt-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "lt",
		"style": 6
	},
	{
		"id": "supertonic-lt-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "lt",
		"style": 7
	},
	{
		"id": "supertonic-lt-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "lt",
		"style": 8
	},
	{
		"id": "supertonic-lt-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "lt",
		"style": 9
	},
	{
		"id": "supertonic-lv-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "lv",
		"style": 0
	},
	{
		"id": "supertonic-lv-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "lv",
		"style": 1
	},
	{
		"id": "supertonic-lv-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "lv",
		"style": 2
	},
	{
		"id": "supertonic-lv-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "lv",
		"style": 3
	},
	{
		"id": "supertonic-lv-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "lv",
		"style": 4
	},
	{
		"id": "supertonic-lv-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "lv",
		"style": 5
	},
	{
		"id": "supertonic-lv-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "lv",
		"style": 6
	},
	{
		"id": "supertonic-lv-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "lv",
		"style": 7
	},
	{
		"id": "supertonic-lv-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "lv",
		"style": 8
	},
	{
		"id": "supertonic-lv-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "lv",
		"style": 9
	},
	{
		"id": "supertonic-nl-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "nl",
		"style": 0
	},
	{
		"id": "supertonic-nl-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "nl",
		"style": 1
	},
	{
		"id": "supertonic-nl-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "nl",
		"style": 2
	},
	{
		"id": "supertonic-nl-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "nl",
		"style": 3
	},
	{
		"id": "supertonic-nl-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "nl",
		"style": 4
	},
	{
		"id": "supertonic-nl-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "nl",
		"style": 5
	},
	{
		"id": "supertonic-nl-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "nl",
		"style": 6
	},
	{
		"id": "supertonic-nl-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "nl",
		"style": 7
	},
	{
		"id": "supertonic-nl-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "nl",
		"style": 8
	},
	{
		"id": "supertonic-nl-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "nl",
		"style": 9
	},
	{
		"id": "supertonic-pl-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "pl",
		"style": 0
	},
	{
		"id": "supertonic-pl-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "pl",
		"style": 1
	},
	{
		"id": "supertonic-pl-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "pl",
		"style": 2
	},
	{
		"id": "supertonic-pl-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "pl",
		"style": 3
	},
	{
		"id": "supertonic-pl-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "pl",
		"style": 4
	},
	{
		"id": "supertonic-pl-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "pl",
		"style": 5
	},
	{
		"id": "supertonic-pl-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "pl",
		"style": 6
	},
	{
		"id": "supertonic-pl-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "pl",
		"style": 7
	},
	{
		"id": "supertonic-pl-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "pl",
		"style": 8
	},
	{
		"id": "supertonic-pl-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "pl",
		"style": 9
	},
	{
		"id": "supertonic-pt-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "pt",
		"style": 0
	},
	{
		"id": "supertonic-pt-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "pt",
		"style": 1
	},
	{
		"id": "supertonic-pt-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "pt",
		"style": 2
	},
	{
		"id": "supertonic-pt-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "pt",
		"style": 3
	},
	{
		"id": "supertonic-pt-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "pt",
		"style": 4
	},
	{
		"id": "supertonic-pt-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "pt",
		"style": 5
	},
	{
		"id": "supertonic-pt-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "pt",
		"style": 6
	},
	{
		"id": "supertonic-pt-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "pt",
		"style": 7
	},
	{
		"id": "supertonic-pt-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "pt",
		"style": 8
	},
	{
		"id": "supertonic-pt-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "pt",
		"style": 9
	},
	{
		"id": "supertonic-ro-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ro",
		"style": 0
	},
	{
		"id": "supertonic-ro-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ro",
		"style": 1
	},
	{
		"id": "supertonic-ro-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ro",
		"style": 2
	},
	{
		"id": "supertonic-ro-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ro",
		"style": 3
	},
	{
		"id": "supertonic-ro-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ro",
		"style": 4
	},
	{
		"id": "supertonic-ro-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ro",
		"style": 5
	},
	{
		"id": "supertonic-ro-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ro",
		"style": 6
	},
	{
		"id": "supertonic-ro-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ro",
		"style": 7
	},
	{
		"id": "supertonic-ro-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ro",
		"style": 8
	},
	{
		"id": "supertonic-ro-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ro",
		"style": 9
	},
	{
		"id": "supertonic-ru-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ru",
		"style": 0
	},
	{
		"id": "supertonic-ru-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ru",
		"style": 1
	},
	{
		"id": "supertonic-ru-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ru",
		"style": 2
	},
	{
		"id": "supertonic-ru-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ru",
		"style": 3
	},
	{
		"id": "supertonic-ru-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ru",
		"style": 4
	},
	{
		"id": "supertonic-ru-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ru",
		"style": 5
	},
	{
		"id": "supertonic-ru-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ru",
		"style": 6
	},
	{
		"id": "supertonic-ru-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ru",
		"style": 7
	},
	{
		"id": "supertonic-ru-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ru",
		"style": 8
	},
	{
		"id": "supertonic-ru-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "ru",
		"style": 9
	},
	{
		"id": "supertonic-sk-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sk",
		"style": 0
	},
	{
		"id": "supertonic-sk-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sk",
		"style": 1
	},
	{
		"id": "supertonic-sk-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sk",
		"style": 2
	},
	{
		"id": "supertonic-sk-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sk",
		"style": 3
	},
	{
		"id": "supertonic-sk-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sk",
		"style": 4
	},
	{
		"id": "supertonic-sk-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sk",
		"style": 5
	},
	{
		"id": "supertonic-sk-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sk",
		"style": 6
	},
	{
		"id": "supertonic-sk-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sk",
		"style": 7
	},
	{
		"id": "supertonic-sk-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sk",
		"style": 8
	},
	{
		"id": "supertonic-sk-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sk",
		"style": 9
	},
	{
		"id": "supertonic-sl-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sl",
		"style": 0
	},
	{
		"id": "supertonic-sl-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sl",
		"style": 1
	},
	{
		"id": "supertonic-sl-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sl",
		"style": 2
	},
	{
		"id": "supertonic-sl-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sl",
		"style": 3
	},
	{
		"id": "supertonic-sl-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sl",
		"style": 4
	},
	{
		"id": "supertonic-sl-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sl",
		"style": 5
	},
	{
		"id": "supertonic-sl-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sl",
		"style": 6
	},
	{
		"id": "supertonic-sl-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sl",
		"style": 7
	},
	{
		"id": "supertonic-sl-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sl",
		"style": 8
	},
	{
		"id": "supertonic-sl-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sl",
		"style": 9
	},
	{
		"id": "supertonic-sv-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sv",
		"style": 0
	},
	{
		"id": "supertonic-sv-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sv",
		"style": 1
	},
	{
		"id": "supertonic-sv-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sv",
		"style": 2
	},
	{
		"id": "supertonic-sv-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sv",
		"style": 3
	},
	{
		"id": "supertonic-sv-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sv",
		"style": 4
	},
	{
		"id": "supertonic-sv-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sv",
		"style": 5
	},
	{
		"id": "supertonic-sv-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sv",
		"style": 6
	},
	{
		"id": "supertonic-sv-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sv",
		"style": 7
	},
	{
		"id": "supertonic-sv-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sv",
		"style": 8
	},
	{
		"id": "supertonic-sv-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "sv",
		"style": 9
	},
	{
		"id": "supertonic-tr-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "tr",
		"style": 0
	},
	{
		"id": "supertonic-tr-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "tr",
		"style": 1
	},
	{
		"id": "supertonic-tr-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "tr",
		"style": 2
	},
	{
		"id": "supertonic-tr-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "tr",
		"style": 3
	},
	{
		"id": "supertonic-tr-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "tr",
		"style": 4
	},
	{
		"id": "supertonic-tr-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "tr",
		"style": 5
	},
	{
		"id": "supertonic-tr-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "tr",
		"style": 6
	},
	{
		"id": "supertonic-tr-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "tr",
		"style": 7
	},
	{
		"id": "supertonic-tr-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "tr",
		"style": 8
	},
	{
		"id": "supertonic-tr-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "tr",
		"style": 9
	},
	{
		"id": "supertonic-uk-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "uk",
		"style": 0
	},
	{
		"id": "supertonic-uk-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "uk",
		"style": 1
	},
	{
		"id": "supertonic-uk-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "uk",
		"style": 2
	},
	{
		"id": "supertonic-uk-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "uk",
		"style": 3
	},
	{
		"id": "supertonic-uk-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "uk",
		"style": 4
	},
	{
		"id": "supertonic-uk-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "uk",
		"style": 5
	},
	{
		"id": "supertonic-uk-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "uk",
		"style": 6
	},
	{
		"id": "supertonic-uk-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "uk",
		"style": 7
	},
	{
		"id": "supertonic-uk-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "uk",
		"style": 8
	},
	{
		"id": "supertonic-uk-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "uk",
		"style": 9
	},
	{
		"id": "piper-ur-fasih-medium",
		"name": "Piper Fasih (M)",
		"engine": "piper",
		"downloadSize": "~65 MB · 22 kHz",
		"downloadBytes": 64832023,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Not yet tested — the learner auditions the samples in Settings and picks one",
			"at": "2026-11-01",
			"evidence": "docs/benchmarks/tts.md"
		},
		"voicePath": "ur/ur_PK/fasih/medium/ur_PK-fasih-medium.onnx",
		"samplePath": "ur/ur_PK/fasih/medium/samples/speaker_0.mp3"
	},
	{
		"id": "piper-ur-aegis-female-medium",
		"name": "Piper Aegis (F)",
		"engine": "piper",
		"downloadSize": "~64 MB · 22 kHz",
		"downloadBytes": 63515589,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Not yet tested — the learner auditions the samples in Settings and picks one",
			"at": "2026-11-01",
			"evidence": "docs/benchmarks/tts.md"
		},
		"voicePath": "ur/ur_PK/aegis_female/medium/ur_PK-aegis_female-medium.onnx",
		"samplePath": "ur/ur_PK/aegis_female/medium/samples/speaker_0.mp3"
	},
	{
		"id": "supertonic-vi-f1",
		"name": "Supertonic F1 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "vi",
		"style": 0
	},
	{
		"id": "supertonic-vi-f2",
		"name": "Supertonic F2 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "vi",
		"style": 1
	},
	{
		"id": "supertonic-vi-f3",
		"name": "Supertonic F3 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "vi",
		"style": 2
	},
	{
		"id": "supertonic-vi-f4",
		"name": "Supertonic F4 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "vi",
		"style": 3
	},
	{
		"id": "supertonic-vi-f5",
		"name": "Supertonic F5 (female)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "vi",
		"style": 4
	},
	{
		"id": "supertonic-vi-m1",
		"name": "Supertonic M1 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "vi",
		"style": 5
	},
	{
		"id": "supertonic-vi-m2",
		"name": "Supertonic M2 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "vi",
		"style": 6
	},
	{
		"id": "supertonic-vi-m3",
		"name": "Supertonic M3 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "vi",
		"style": 7
	},
	{
		"id": "supertonic-vi-m4",
		"name": "Supertonic M4 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "vi",
		"style": 8
	},
	{
		"id": "supertonic-vi-m5",
		"name": "Supertonic M5 (male)",
		"engine": "supertonic",
		"downloadSize": "~145 MB, shared by all Supertonic voices · 44 kHz",
		"downloadBytes": 145295768,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Spike listening (French, English, Korean, Japanese) by the user, 2026-11-08; the learner auditions the rest. Weights: Supertone OpenRAIL-M (use restrictions, attribution)",
			"at": "2026-11-08",
			"evidence": "docs/benchmarks/tts.md"
		},
		"language": "vi",
		"style": 9
	},
	{
		"id": "piper-zh-huayan-medium",
		"name": "Piper Huayan",
		"engine": "piper",
		"downloadSize": "~63 MB · 22 kHz",
		"downloadBytes": 63201294,
		"processing": null,
		"approval": {
			"status": "candidate",
			"by": "Not yet tested — the learner auditions the samples in Settings and picks one",
			"at": "2026-11-01",
			"evidence": "docs/benchmarks/tts.md"
		},
		"voicePath": "zh/zh_CN/huayan/medium/zh_CN-huayan-medium.onnx",
		"samplePath": "zh/zh_CN/huayan/medium/samples/speaker_0.mp3"
	}
];

/** The languages Whisper (local or cloud) can recognise. */
export const STT_LANGUAGES: readonly string[] = [
	"ar",
	"bn",
	"bg",
	"zh",
	"hr",
	"cs",
	"da",
	"nl",
	"en",
	"et",
	"fi",
	"fr",
	"de",
	"el",
	"hi",
	"hu",
	"id",
	"it",
	"ja",
	"ko",
	"lv",
	"lt",
	"fa",
	"pl",
	"pt",
	"ro",
	"ru",
	"sk",
	"sl",
	"es",
	"sv",
	"tr",
	"uk",
	"ur",
	"vi"
];

/** The languages an ElevenLabs model speaks. */
export const ELEVENLABS_LANGUAGES: readonly string[] = [
	"ar",
	"bg",
	"zh",
	"hr",
	"cs",
	"da",
	"nl",
	"en",
	"fi",
	"fr",
	"de",
	"el",
	"hi",
	"hu",
	"id",
	"it",
	"ja",
	"ko",
	"pl",
	"pt",
	"ro",
	"ru",
	"sk",
	"es",
	"sv",
	"tr",
	"uk",
	"vi"
];

/** The languages OpenAI's speech API speaks. */
export const OPENAI_SPEECH_LANGUAGES: readonly string[] = [
	"ar",
	"bg",
	"zh",
	"hr",
	"cs",
	"da",
	"nl",
	"en",
	"et",
	"fi",
	"fr",
	"de",
	"el",
	"hi",
	"hu",
	"id",
	"it",
	"ja",
	"ko",
	"lv",
	"lt",
	"fa",
	"pl",
	"pt",
	"ro",
	"ru",
	"sk",
	"sl",
	"es",
	"sv",
	"tr",
	"uk",
	"ur",
	"vi"
];

/** The shared Supertonic 3 model files. */
export const SUPERTONIC_MODEL_FILES: readonly SupertonicModelFile[] = [
	{
		"role": "durationPredictor",
		"name": "duration_predictor.int8.onnx",
		"url": "https://huggingface.co/csukuangfj2/sherpa-onnx-supertonic-3-tts-int8-2026-05-11/resolve/cca5a0e6c96e1d2c720986bf7e75fcc81dee3ae4/duration_predictor.int8.onnx",
		"bytes": 3700147,
		"sha256": "c3eb91414d5ff8a7a239b7fe9e34e7e2bf8a8140d8375ffb14718b1c639325db"
	},
	{
		"role": "textEncoder",
		"name": "text_encoder.int8.onnx",
		"url": "https://huggingface.co/csukuangfj2/sherpa-onnx-supertonic-3-tts-int8-2026-05-11/resolve/cca5a0e6c96e1d2c720986bf7e75fcc81dee3ae4/text_encoder.int8.onnx",
		"bytes": 36416150,
		"sha256": "c7befd5ea8c3119769e8a6c1486c4edc6a3bc8365c67621c881bbb774b9902ff"
	},
	{
		"role": "vectorEstimator",
		"name": "vector_estimator.int8.onnx",
		"url": "https://huggingface.co/csukuangfj2/sherpa-onnx-supertonic-3-tts-int8-2026-05-11/resolve/cca5a0e6c96e1d2c720986bf7e75fcc81dee3ae4/vector_estimator.int8.onnx",
		"bytes": 78400833,
		"sha256": "20cd86fa5c6effedfda0e7cffe5b0569ca401c440a0c3a1d72bf39286c0db3fd"
	},
	{
		"role": "vocoder",
		"name": "vocoder.int8.onnx",
		"url": "https://huggingface.co/csukuangfj2/sherpa-onnx-supertonic-3-tts-int8-2026-05-11/resolve/cca5a0e6c96e1d2c720986bf7e75fcc81dee3ae4/vocoder.int8.onnx",
		"bytes": 25991073,
		"sha256": "e923d60f53f95eb1ce235f1dc33ec56d9c057823c96fa6f8acf98f32b0da6152"
	},
	{
		"role": "ttsJson",
		"name": "tts.json",
		"url": "https://huggingface.co/csukuangfj2/sherpa-onnx-supertonic-3-tts-int8-2026-05-11/resolve/cca5a0e6c96e1d2c720986bf7e75fcc81dee3ae4/tts.json",
		"bytes": 8253,
		"sha256": "42078d3aef1cd43ab43021f3c54f47d2d75ceb4e75f627f118890128b06a0d09"
	},
	{
		"role": "unicodeIndexer",
		"name": "unicode_indexer.bin",
		"url": "https://huggingface.co/csukuangfj2/sherpa-onnx-supertonic-3-tts-int8-2026-05-11/resolve/cca5a0e6c96e1d2c720986bf7e75fcc81dee3ae4/unicode_indexer.bin",
		"bytes": 262144,
		"sha256": "8402ca48e5189a8950138580b0fff64db6f072f24ac07cd54ba8b2fbb9883b30"
	},
	{
		"role": "voiceStyle",
		"name": "voice.bin",
		"url": "https://huggingface.co/csukuangfj2/sherpa-onnx-supertonic-3-tts-int8-2026-05-11/resolve/cca5a0e6c96e1d2c720986bf7e75fcc81dee3ae4/voice.bin",
		"bytes": 517168,
		"sha256": "67d5209b0ee8ce6c74105ffbe12fe6a7628aea3b4ba2fcb308a4a67938a93ce8"
	}
];

/** Supertonic generation steps and speaking rate. */
export const SUPERTONIC_STEPS: number = 8;
export const SUPERTONIC_SPEED: number = 1.05;

/** The rhasspy Piper voices base URL. */
export const PIPER_VOICES_BASE: string = "https://huggingface.co/rhasspy/piper-voices/resolve/main/";

/** The Japanese G2P dictionary shared by piper-plus voices. */
export const JAPANESE_G2P_URL: string = "https://unpkg.com/piper-plus@0.7.0/dist/rust-wasm/piper_plus_wasm_bg.wasm";
export const JAPANESE_G2P_BYTES: number = 60077874;
export const JAPANESE_G2P_TRANSFER_BYTES: number = 19806684;
export const JAPANESE_G2P_SHA256: string = "f94f140761e3b4733a339cab6c1cbe077788c7de8f5a014888082c94856ebca0";
