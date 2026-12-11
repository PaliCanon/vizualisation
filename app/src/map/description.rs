//! A text's page description (task 028): its summary when it says enough, else the
//! summary then a sentence naming the text and its place, else the sentence alone — never
//! the home's description on a text's page.

use leptos_i18n::td_string;

use crate::catalogue::Locale;
use crate::map::model::TextRef;

/// A summary of this many characters or more is the description by itself.
pub(crate) const MIN_SUMMARY: usize = 60;

/// The description of the text `reference` at `place`, `summary` its summary if any
/// (trimmed; a blank one is none).
pub(crate) fn text(
    locale: Locale,
    reference: &TextRef,
    place: &str,
    summary: Option<&str>,
) -> String {
    match summary.map(str::trim).filter(|summary| !summary.is_empty()) {
        Some(summary) if summary.chars().count() >= MIN_SUMMARY => summary.to_owned(),
        Some(summary) => format!(
            "{} {}",
            full_stop(summary),
            sentence(locale, reference, place)
        ),
        None => sentence(locale, reference, place),
    }
}

/// The sentence naming the text and its place, in `locale`.
fn sentence(locale: Locale, reference: &TextRef, place: &str) -> String {
    td_string!(
        locale,
        head_text_description,
        name = name(reference),
        place = place
    )
    .to_string()
}

/// The acronym, the Pāli title when not empty, then the title in parentheses when it is
/// not empty and not the Pāli title, joined by spaces.
fn name(reference: &TextRef) -> String {
    let mut parts = vec![reference.acronym.clone()];
    if !reference.pali.is_empty() {
        parts.push(reference.pali.clone());
    }
    if !reference.title.is_empty() && reference.title != reference.pali {
        parts.push(format!("({})", reference.title));
    }
    parts.join(" ")
}

/// `summary`, with a full stop added when it ends with none of `.`, `!`, `?`, `…`
/// (audio's `full_stop`).
fn full_stop(summary: &str) -> String {
    if summary.ends_with(['.', '!', '?', '…']) {
        summary.to_owned()
    } else {
        format!("{summary}.")
    }
}

#[cfg(test)]
mod tests {
    use palicanon_ui_lib::Language;

    use super::*;

    fn reference(acronym: &str, pali: &str, title: &str) -> TextRef {
        TextRef {
            acronym: acronym.to_owned(),
            pali: pali.to_owned(),
            title: title.to_owned(),
        }
    }

    fn an1_17() -> TextRef {
        reference("AN 1.17", "", "")
    }

    fn an10_100() -> TextRef {
        reference("AN 10.100", "Abhabbasutta", "Cannot")
    }

    const AN: &str = "Aṅguttara Nikāya";

    fn en() -> Locale {
        Locale::from(Language::En)
    }

    #[test]
    fn a_summary_of_60_characters_is_the_description() {
        let sixty = "Sāriputta tells Ānanda how a mendicant reaches nibbāna here.";
        assert_eq!(sixty.chars().count(), MIN_SUMMARY);
        assert!(sixty.len() > MIN_SUMMARY);
        assert_eq!(text(en(), &an10_100(), AN, Some(sixty)), sixty);
        assert_eq!(
            text(en(), &an10_100(), AN, Some(&format!("  {sixty}\n"))),
            sixty
        );
        let fifty_nine = "Sāriputta tells Ānanda how a mendicant reaches nibbāna now.";
        assert_eq!(fifty_nine.chars().count(), MIN_SUMMARY - 1);
        assert!(fifty_nine.len() >= MIN_SUMMARY);
        assert_eq!(
            text(en(), &an10_100(), AN, Some(fifty_nine)),
            "Sāriputta tells Ānanda how a mendicant reaches nibbāna now. AN 10.100 \
             Abhabbasutta (Cannot), Aṅguttara Nikāya: its parallels and the texts that \
             resemble it in Pāli, on a 3D map of the Pāli Canon."
        );
    }

    #[test]
    fn a_short_summary_gets_a_full_stop_then_the_sentence() {
        assert_eq!(
            text(
                en(),
                &an10_100(),
                AN,
                Some("Ten things must be given up before attaining perfection.")
            ),
            "Ten things must be given up before attaining perfection. AN 10.100 Abhabbasutta \
             (Cannot), Aṅguttara Nikāya: its parallels and the texts that resemble it in Pāli, \
             on a 3D map of the Pāli Canon."
        );
        assert_eq!(
            text(
                en(),
                &an10_100(),
                AN,
                Some("Ten things must be given up before attaining perfection")
            ),
            "Ten things must be given up before attaining perfection. AN 10.100 Abhabbasutta \
             (Cannot), Aṅguttara Nikāya: its parallels and the texts that resemble it in Pāli, \
             on a 3D map of the Pāli Canon."
        );
        assert_eq!(
            text(en(), &an10_100(), AN, Some("Ten things must be given up…")),
            "Ten things must be given up… AN 10.100 Abhabbasutta (Cannot), Aṅguttara Nikāya: \
             its parallels and the texts that resemble it in Pāli, on a 3D map of the Pāli \
             Canon."
        );
        for ending in ["?", "!"] {
            let summary = format!("What must be given up{ending}");
            assert_eq!(
                text(en(), &an10_100(), AN, Some(&summary)),
                format!(
                    "{summary} AN 10.100 Abhabbasutta (Cannot), Aṅguttara Nikāya: its parallels \
                     and the texts that resemble it in Pāli, on a 3D map of the Pāli Canon."
                ),
                "{ending}"
            );
        }
    }

    #[test]
    fn no_summary_is_the_sentence_alone() {
        let alone = "AN 1.17, Aṅguttara Nikāya: its parallels and the texts that resemble it \
                     in Pāli, on a 3D map of the Pāli Canon.";
        assert_eq!(text(en(), &an1_17(), AN, None), alone);
        assert_eq!(text(en(), &an1_17(), AN, Some(" \n")), alone);
    }

    #[test]
    fn the_sentence_is_in_the_render_language() {
        assert_eq!(
            text(Locale::from(Language::Fr), &an1_17(), AN, None),
            "AN 1.17, Aṅguttara Nikāya : ses parallèles et les textes qui lui ressemblent en \
             pāli, sur une carte 3D du Canon pāli."
        );
        assert_eq!(
            text(Locale::from(Language::Vi), &an1_17(), AN, None),
            "AN 1.17, Aṅguttara Nikāya: các bài kinh tương đương và những bài kinh giống nó \
             trong tiếng Pāli, trên bản đồ 3D của Kinh tạng Pāli."
        );
    }

    #[test]
    fn the_name_is_the_acronym_the_pali_title_then_the_title_when_it_differs() {
        assert_eq!(name(&an1_17()), "AN 1.17");
        assert_eq!(name(&an10_100()), "AN 10.100 Abhabbasutta (Cannot)");
        assert_eq!(
            name(&reference("Dhp 1", "Yamakavagga", "Yamakavagga")),
            "Dhp 1 Yamakavagga"
        );
    }
}
