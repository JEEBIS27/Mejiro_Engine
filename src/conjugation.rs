//! Verb inflection shared by stroke translation and dictionary adapters.
pub use crate::tables::AUXILIARIES;
use crate::{Error, InputMode, Result, Stroke, Text, get, ime::VerbClass, tables::*};

/// A polite auxiliary at the end of a grammatical stroke. Recognize the
/// emitted suffix, so a lexical verb such as さます keeps its own paradigm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PoliteForm {
    Present,
    Negative,
    Past,
    NegativePast,
    Continuative,
}

impl PoliteForm {
    pub fn from_suffix(suffix: &str) -> Option<Self> {
        [
            Self::NegativePast,
            Self::Negative,
            Self::Past,
            Self::Present,
            Self::Continuative,
        ]
        .into_iter()
        .find(|form| suffix.ends_with(form.ending()))
    }

    fn ending(self) -> &'static str {
        match self {
            Self::Present => "ます",
            Self::Negative => "ません",
            Self::Past => "ました",
            Self::NegativePast => "ませんでした",
            Self::Continuative => "まし",
        }
    }

    /// Split the previous reading at the polite auxiliary and inflect that
    /// auxiliary. All earlier auxiliaries and their sound changes survive.
    pub fn attach<'a>(
        self,
        previous: &'a str,
        form: usize,
        suffix: &str,
    ) -> Option<(&'a str, &'static str)> {
        use PoliteForm::*;
        let ending = match (self, form, suffix) {
            (Present | Continuative, 6, "た") => "ました",
            (Present, 0, "ない") => "ません",
            (Present, 0, "なかった") | (Negative, 6, "た") | (Past, 0, "ない") => {
                "ませんでした"
            }
            (Present | Continuative, 6, "て") => "まして",
            (Negative, 6, "て") => "ませんで",
            (Present | Continuative | Past, 6, "たら") => "ましたら",
            (Present | Continuative | Past, 6, "たり") => "ましたり",
            (Negative | NegativePast, 6, "たり") => "ませんでしたり",
            (Negative | NegativePast, 6, "たら") | (Present, 0, "なかったら") => {
                "ませんでしたら"
            }
            (Present, 7, "") | (Present, 4, "ましょう") => "ましょう",
            (Present, 8, "ば") => "ますれば",
            (Present, 10, "") => "ませ",
            (Present, 4, "") => "まし",
            _ => return None,
        };
        Some((previous.strip_suffix(self.ending())?, ending))
    }
}

/// Select the published ending used for a stroke.
pub fn stroke_ending(stroke: &Stroke<'_>, mode: InputMode) -> Option<(usize, &'static str)> {
    let index = |p| PARTICLE_KEY_LIST.iter().position(|&value| value == p);
    let empty = |hand: crate::Hand<'_>| {
        hand.consonant.is_empty() && hand.vowel.is_empty() && hand.particle.is_empty()
    };
    match mode {
        InputMode::Left if empty(stroke.right) && !stroke.star => {
            AUXILIARIES.get(index(stroke.left.particle)?).copied()
        }
        InputMode::Right if empty(stroke.left) && !stroke.hash => {
            AUXILIARIES.get(index(stroke.right.particle)?).copied()
        }
        _ => AUXILIARIES
            .get(index(stroke.left.particle)? * 8 + index(stroke.right.particle)?)
            .copied(),
    }
}

pub(crate) fn voiced_suffix(suffix: &str) -> Option<(&str, &str)> {
    for (plain, voiced) in [
        ("て", "で"),
        ("た", "だ"),
        ("ちゃ", "じゃ"),
        ("ちま", "じま"),
        ("と", "ど"),
    ] {
        if let Some(rest) = suffix.strip_prefix(plain) {
            return Some((voiced, rest));
        }
    }
    None
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Conjugation {
    class: VerbClass,
    row: &'static str,
    forms: &'static [&'static str],
}

impl Conjugation {
    /// Parse a row literally. In particular, `k` is ordinary k-row here.
    pub fn from_row(row: &str) -> Option<Self> {
        use VerbClass::*;
        let row = match row {
            "godan-k" => "k",
            "godan-r" => "r",
            _ => row,
        };
        let (class, row, forms) = match row {
            "iku" => (Iku, "iku", IKU_LIST),
            "aru" => (Aru, "aru", ARU_LIST),
            "kh" => (Kuru, "kh", KAHEN_LIST),
            "sh" => (Suru, "sh", SAHEN_LIST),
            "sh-sa" => (SuruSa, "sh-sa", SAHEN_LIST),
            "zh" => (Zuru, "zh", ZAHEN_LIST),
            "yuku" => (Yuku, "yuku", *get(CONJUGATE_GODAN_MAP, "k")?),
            "k-sokuon" => (GodanKSokuon, "k-sokuon", *get(CONJUGATE_GODAN_MAP, "k")?),
            "r-hon" => (GodanRHonorific, "r-hon", *get(CONJUGATE_GODAN_MAP, "r")?),
            "w-u" => (GodanWUonbin, "w-u", *get(CONJUGATE_GODAN_MAP, "w")?),
            "kureru" => (Kureru, "kureru", *get(CONJUGATE_SIMO_MAP, "r")?),
            _ => {
                let (table, rows, consonant, class) = if let Some(c) = row.strip_suffix('i') {
                    (CONJUGATE_KAMI_MAP, UPPER_ROWS, c, Some(IchidanUpper))
                } else if let Some(c) = row.strip_suffix('e') {
                    (CONJUGATE_SIMO_MAP, LOWER_ROWS, c, Some(IchidanLower))
                } else {
                    (CONJUGATE_GODAN_MAP, GODAN_ROWS, row, VerbClass::row(row))
                };
                let row = rows.iter().copied().find(|&s| s == row)?;
                (class?, row, *get(table, consonant)?)
            }
        };
        Some(Self { class, row, forms })
    }

    pub fn for_class(class: VerbClass, ichidan_vowel: Option<char>) -> Option<Self> {
        use VerbClass::*;
        Self::from_row(match class {
            GodanK => "k",
            GodanG => "g",
            GodanS => "s",
            GodanT => "t",
            GodanN => "n",
            GodanB => "b",
            GodanM => "m",
            GodanR => "r",
            GodanW => "w",
            GodanKSokuon => "k-sokuon",
            GodanRHonorific => "r-hon",
            GodanWUonbin => "w-u",
            Kureru => "kureru",
            Iku => "iku",
            Yuku => "yuku",
            Aru => "aru",
            Suru => "sh",
            SuruSa => "sh-sa",
            Zuru => "zh",
            Kuru => "kh",
            Desu => return None,
            IchidanUpper | IchidanLower => {
                let (kana, rows) = if class == IchidanUpper {
                    ("いきぎしじちぢにひびぴみり", UPPER_ROWS)
                } else {
                    ("えけげせぜてでねへべぺめれ", LOWER_ROWS)
                };
                let vowel = ichidan_vowel?;
                rows[kana.chars().position(|ch| ch == vowel)?]
            }
        })
    }

    pub fn for_lemma(class: VerbClass, lemma: &str) -> Option<(Self, &str)> {
        let vowel = lemma.strip_suffix('る').and_then(|s| s.chars().last());
        let conjugation = Self::for_class(class, vowel)?;
        let stem = lemma.strip_suffix(conjugation.dictionary_tail())?;
        if match class {
            VerbClass::Yuku => !stem.ends_with('ゆ'),
            VerbClass::Kureru => !stem.ends_with('く'),
            _ => false,
        } {
            return None;
        }
        Some((conjugation, stem))
    }

    /// Reconstruct the dictionary-form stem from Engine's emitted boundary.
    pub fn for_emitted(
        class: VerbClass,
        reading: &str,
        stem_bytes: Option<usize>,
        form: usize,
    ) -> Option<(Self, &str, &str)> {
        let boundary = stem_bytes.unwrap_or(0);
        let boundary = match class {
            VerbClass::Iku => boundary.checked_sub("い".len())?,
            VerbClass::Aru if !reading.get(boundary..)?.starts_with('あ') => {
                reading.get(..boundary)?.strip_suffix('あ')?.len()
            }
            _ => boundary,
        };
        let prefix = reading.get(..boundary)?;
        let emitted = reading.get(boundary..)?;
        let conjugation = Self::for_class(class, emitted.chars().next())?;
        // A few grid endings replace the base rather than appending to it.
        // Recover their lemma from the same rules used to emit them.
        let alternative = match (form, emitted) {
            (8, text) if text.ends_with('ゃ') => Some("ゃ"),
            (9, text) if text.ends_with("られる") => Some("られる"),
            (10, text) if text.ends_with('よ') => Some("よ"),
            (0, text) if text.ends_with("される") || text.ends_with("せられる") => {
                Some("される")
            }
            _ => None,
        };
        if let Some(suffix) = alternative
            && conjugation
                .inflected_parts("", form, suffix)
                .and_then(|parts| {
                    parts
                        .into_iter()
                        .try_fold(emitted, |rest, part| rest.strip_prefix(part))
                })
                == Some("")
        {
            return Some((conjugation, prefix, emitted));
        }
        let suffix = if form == 4 && class == VerbClass::GodanRHonorific {
            emitted.strip_prefix(['り', 'い'])?
        } else {
            emitted.strip_prefix(conjugation.base(form, "")?)?
        };
        let base = conjugation.base(form, suffix)?;
        if base.is_empty() || !emitted.starts_with(base) {
            return None;
        }
        Some((conjugation, prefix, emitted))
    }

    /// The spelling stored in the existing Rust/C overlay row field.
    pub fn registration_row(self) -> &'static str {
        match self.row {
            "k" => "godan-k",
            "r" => "godan-r",
            row => row,
        }
    }

    /// Interpret only the ambiguous legacy registration codes. Store the
    /// returned explicit code so generation and subsequent loads agree.
    pub(crate) fn from_legacy_row(stem: &str, row: &str) -> Option<Self> {
        Self::from_row(match row {
            "k" if stem.ends_with('い') => "iku",
            "r" if stem == "あ" => "aru",
            "r" if ["くださ", "ござ", "なさ", "いらっしゃ", "おっしゃ"]
                .iter()
                .any(|tail| stem.ends_with(tail)) =>
            {
                "r-hon"
            }
            _ => row,
        })
    }

    pub const fn class(self) -> VerbClass {
        self.class
    }

    pub fn dictionary_tail(self) -> &'static str {
        self.forms[5]
    }

    /// Form emitted by a registered verb's continuative stroke without a suffix.
    pub const fn bare_continuative_stroke_form(self) -> usize {
        match self.class {
            VerbClass::GodanRHonorific => 10,
            _ => 4,
        }
    }

    /// The overlay retains the existing stored stem spelling for Iku and Aru.
    pub(crate) fn registered_prefix(self, stem: &str) -> Option<&str> {
        let prefix = match self.class {
            VerbClass::Iku => stem.strip_suffix('い')?,
            VerbClass::Aru => stem.strip_prefix('あ').filter(|rest| rest.is_empty())?,
            VerbClass::Yuku if !stem.ends_with('ゆ') => return None,
            VerbClass::Kureru if !stem.ends_with('く') => return None,
            _ => stem,
        };
        Some(prefix)
    }

    fn base(self, form: usize, suffix: &str) -> Option<&'static str> {
        use VerbClass::*;
        let honorific_masu = matches!(
            suffix,
            "ます" | "ました" | "ません" | "ませんでした" | "ましょう" | "まして" | "ませんか?"
        );
        match (self.class, form) {
            (Suru | SuruSa, 8) if suffix == "ゃ" => Some("すり"),
            (Kuru, 8) if suffix == "ゃ" => Some("くり"),
            (_, 8) if suffix == "ゃ" => self.forms.get(4).copied(),
            (GodanRHonorific, 4) if honorific_masu => Some("い"),
            (GodanRHonorific, 10) => Some("い"),
            (GodanKSokuon, 6) => Some("っ"),
            (GodanWUonbin, 6) => Some("う"),
            (Kureru, 10) => Some("れ"),
            (SuruSa, 0) => Some("さ"),
            (SuruSa, 9) => Some("せ"),
            (_, 10) if self.forms.len() == 10 => self.forms.get(8).copied(),
            _ => self.forms.get(form).copied(),
        }
    }

    pub fn inflected_parts<'a>(
        self,
        prefix: &'a str,
        form: usize,
        suffix: &'a str,
    ) -> Option<[&'a str; 4]> {
        if (form, suffix) == (10, "よ") {
            let (base, suffix) = match self.class {
                VerbClass::Suru | VerbClass::SuruSa => ("せ", "よ"),
                VerbClass::Kuru => ("こ", "よ"),
                VerbClass::IchidanUpper | VerbClass::IchidanLower | VerbClass::Kureru => {
                    (self.base(4, "")?, "よ")
                }
                _ => (self.base(10, "")?, ""),
            };
            return Some([prefix, base, "", suffix]);
        }
        let (base_form, suffix) = match (self.class, form, suffix) {
            (VerbClass::IchidanUpper | VerbClass::IchidanLower | VerbClass::Kureru, 8, "ゃ") => {
                (4, "りゃ")
            }
            (VerbClass::IchidanUpper | VerbClass::IchidanLower | VerbClass::Kuru, 9, "られる") => {
                (4, "られる")
            }
            (_, 9, "られる") => (9, "る"),
            (
                VerbClass::IchidanUpper
                | VerbClass::IchidanLower
                | VerbClass::Kuru
                | VerbClass::Suru
                | VerbClass::SuruSa,
                0,
                "される",
            ) => (2, "せられる"),
            _ => (form, suffix),
        };
        let base = match (self.class, form, suffix) {
            (VerbClass::Kuru, 9, "られる") => "こ",
            _ => self.base(base_form, suffix)?,
        };
        if form == 6
            && matches!(
                self.class,
                VerbClass::GodanG | VerbClass::GodanN | VerbClass::GodanB | VerbClass::GodanM
            )
            && let Some((voiced, rest)) = voiced_suffix(suffix)
        {
            return Some([prefix, base, voiced, rest]);
        }
        Some([prefix, base, "", suffix])
    }

    pub fn inflect<const N: usize>(
        self,
        prefix: &str,
        form: usize,
        suffix: &str,
    ) -> Result<Text<N>> {
        let mut text = Text::new();
        for part in self
            .inflected_parts(prefix, form, suffix)
            .ok_or(Error::InvalidStroke)?
        {
            text.push(part)?;
        }
        Ok(text)
    }
}

const GODAN_ROWS: &[&str] = &["b", "g", "k", "m", "n", "r", "s", "t", "w"];
const UPPER_ROWS: &[&str] = &[
    "wi", "ki", "gi", "si", "zi", "ti", "di", "ni", "hi", "bi", "pi", "mi", "ri",
];
const LOWER_ROWS: &[&str] = &[
    "we", "ke", "ge", "se", "ze", "te", "de", "ne", "he", "be", "pe", "me", "re",
];
const ZAHEN_LIST: &[&str] = &[
    "じ",
    "ぜ",
    "じさ",
    "じら",
    "じ",
    "ずる",
    "じ",
    "じよう",
    "ずれ",
    "じられ",
    "ぜよ",
];
