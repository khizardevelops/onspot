// SPDX-License-Identifier: AGPL-3.0-or-later

//! The study and instruction languages as the Settings pickers offer them.
//!
//! Every language stays selectable; the support group only says how much of
//! the practice loop is reviewed and runs on the device. The grouping mirrors
//! the Svelte driver's `languageSupportTier` (`drivers/mobile/app/lib/languages`).

use onspot_app::language::{ApprovalStatus, Catalog, Language};

/// How much of the loop a language supports, in the pickers' group order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SupportGroup {
    /// Reviewed recognition and voices; the whole loop works offline.
    Full,
    /// On-device models exist; some reviews are still pending.
    Hybrid,
    /// Recognition and correction need a cloud provider.
    Online,
}

impl SupportGroup {
    /// The group's heading in a picker.
    pub fn label(self) -> &'static str {
        match self {
            Self::Full => "Full support",
            Self::Hybrid => "Offline + online support",
            Self::Online => "Only online support",
        }
    }
}

/// One language as a picker lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageChoice {
    pub id: String,
    /// "French (Français)", or just the name when it is its own native name.
    pub label: String,
    pub group: SupportGroup,
    pub on_device: OnDevice,
}

/// Which steps of the loop can run on this device for a language.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OnDevice {
    pub speech_to_text: bool,
    pub read_back: bool,
    pub correction: bool,
}

impl OnDevice {
    /// Every step; for instruction languages, which never run a model.
    const EVERY_STEP: Self = Self {
        speech_to_text: true,
        read_back: true,
        correction: true,
    };
}

/// Both pickers' options, read once from the core's catalog.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LanguageChoices {
    /// Languages to study, grouped by support and in catalog order within a group.
    pub study: Vec<LanguageChoice>,
    /// Languages explanations can be written in.
    pub instruction: Vec<LanguageChoice>,
}

impl LanguageChoices {
    pub fn from_catalog(catalog: &Catalog) -> Self {
        let mut study: Vec<LanguageChoice> = catalog
            .languages
            .iter()
            .map(|language| LanguageChoice {
                id: language.id.clone(),
                label: label(&language.name, &language.native_name),
                group: support_group(catalog, language),
                on_device: OnDevice {
                    speech_to_text: language.local.stt,
                    read_back: language.local.tts,
                    correction: language.local.correction,
                },
            })
            .collect();
        // A stable sort keeps the catalog's order (most web text first) inside each group.
        study.sort_by_key(|choice| choice.group);

        let instruction = catalog
            .instruction_languages
            .iter()
            .map(|language| LanguageChoice {
                id: language.id.clone(),
                label: label(&language.name, &language.native_name),
                group: SupportGroup::Full,
                on_device: OnDevice::EVERY_STEP,
            })
            .collect();

        Self { study, instruction }
    }

    /// The instruction languages a learner of `target_id` can choose: any but the one studied.
    pub fn instruction_for<'a>(
        &'a self,
        target_id: &'a str,
    ) -> impl Iterator<Item = &'a LanguageChoice> {
        self.instruction
            .iter()
            .filter(move |choice| choice.id != target_id)
    }

    /// A study language by id.
    pub fn study(&self, id: &str) -> Option<&LanguageChoice> {
        self.study.iter().find(|choice| choice.id == id)
    }

    /// The picker label of a study language.
    pub fn study_label(&self, id: &str) -> Option<&str> {
        find_label(&self.study, id)
    }

    /// The picker label of an instruction language.
    pub fn instruction_label(&self, id: &str) -> Option<&str> {
        find_label(&self.instruction, id)
    }

    /// The study language a picker label names.
    pub fn study_id(&self, label: &str) -> Option<&str> {
        find_id(&self.study, label)
    }

    /// The instruction language a picker label names.
    pub fn instruction_id(&self, label: &str) -> Option<&str> {
        find_id(&self.instruction, label)
    }
}

fn label(name: &str, native_name: &str) -> String {
    if name == native_name {
        name.to_owned()
    } else {
        format!("{name} ({native_name})")
    }
}

fn find_label<'a>(choices: &'a [LanguageChoice], id: &str) -> Option<&'a str> {
    choices
        .iter()
        .find(|choice| choice.id == id)
        .map(|choice| choice.label.as_str())
}

fn find_id<'a>(choices: &'a [LanguageChoice], label: &str) -> Option<&'a str> {
    choices
        .iter()
        .find(|choice| choice.label == label)
        .map(|choice| choice.id.as_str())
}

/// Full when the whole loop runs offline and the language, its recognition and its
/// default voice are approved; hybrid when recognition runs offline; online otherwise.
fn support_group(catalog: &Catalog, language: &Language) -> SupportGroup {
    let approved = |status: ApprovalStatus| status == ApprovalStatus::Approved;
    let language_approved = approved(language.approval.status);
    let recognition_approved = language
        .stt
        .as_ref()
        .is_some_and(|stt| approved(stt.approval.status));
    let default_voice_approved = catalog
        .voices_by_language
        .get(&language.id)
        .and_then(|voices| {
            let default_voice = language.default_voice.as_deref()?;
            voices.iter().find(|voice| voice.id == default_voice)
        })
        .is_some_and(|voice| approved(voice.approval.status));
    let local = &language.local;
    let fully_local = local.stt && local.tts && local.correction;

    if fully_local && language_approved && recognition_approved && default_voice_approved {
        SupportGroup::Full
    } else if local.stt {
        SupportGroup::Hybrid
    } else {
        SupportGroup::Online
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choices() -> LanguageChoices {
        LanguageChoices::from_catalog(onspot_app::catalog())
    }

    #[test]
    fn every_catalog_language_stays_selectable_and_groups_in_order() {
        let choices = choices();

        assert_eq!(choices.study.len(), onspot_app::catalog().languages.len());
        assert!(
            choices
                .study
                .windows(2)
                .all(|pair| pair[0].group <= pair[1].group)
        );
    }

    #[test]
    fn a_learner_is_never_taught_in_the_language_they_study() {
        let choices = choices();

        assert!(
            choices
                .instruction_for("en")
                .all(|choice| choice.id != "en")
        );
        assert!(
            choices
                .instruction_for("fr")
                .any(|choice| choice.id == "en")
        );
    }

    #[test]
    fn a_label_names_its_language_both_ways() {
        let choices = choices();
        let french = choices.study_label("fr").expect("French is in the catalog");

        assert_eq!(choices.study_id(french), Some("fr"));
    }
}
