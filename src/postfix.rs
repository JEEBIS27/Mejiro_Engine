//! Allocation-free connection of consecutive Mejiro grammatical strokes.
use crate::{
    Mode, Result, RuleStore, State, Stroke, Text,
    conjugation::{Conjugation, Honorific, HonorificLookup, stroke_ending},
    ime::{self, AdjectiveEnding, SegmentKind, VerbClass, VerbInfo},
};

type Word = Text<128>;

#[derive(Clone, Copy, Debug)]
struct Verb {
    class: VerbClass,
    lemma: Word,
}
impl Verb {
    fn from_stroke(text: &str, info: VerbInfo) -> Option<Self> {
        let class = info.class?;
        let (conjugation, stem, _) =
            Conjugation::for_emitted(class, text, info.stem_bytes, usize::from(info.form))?;
        Some(Self {
            class,
            lemma: word(&[stem, conjugation.dictionary_tail()])?,
        })
    }

    fn inflect(self, form: usize, suffix: &str) -> Option<Word> {
        let (conjugation, stem) = Conjugation::for_lemma(self.class, self.lemma.as_str())?;
        conjugation.inflect(stem, form, suffix).ok()
    }
}

fn word(parts: &[&str]) -> Option<Word> {
    let mut result = Word::new();
    for part in parts {
        result.push(part).ok()?;
    }
    Some(result)
}

#[derive(Clone, Copy, Debug)]
enum Head {
    Verb(Verb),
    PhoneticVerb(Verb),
    Passive { original: Verb, derived: Verb },
    Adjective,
    Copula(Copula),
    Polite(crate::conjugation::PoliteForm),
    Te,
    VerbTe,
    Past,
    Listing,
    Conditional(Option<Verb>),
    Renyou(Option<Verb>),
}

fn adjective_head(form: AdjectiveEnding) -> Option<Head> {
    Some(match form {
        AdjectiveEnding::Past | AdjectiveEnding::NegativePast => Head::Past,
        AdjectiveEnding::Te => Head::Te,
        AdjectiveEnding::Conditional => Head::Conditional(None),
        AdjectiveEnding::Tara => return None,
        _ => Head::Adjective,
    })
}

/// Conjugation of a derivational ending which produces a new lexical verb.
pub fn derived_verb_class(suffix: &str) -> Option<VerbClass> {
    use VerbClass::*;
    match suffix {
        "てくる" => Some(Kuru),
        "ていく" => Some(Iku),
        "てあげる" | "てくれる" | "かねる" | "たげる" | "せられる" | "される" | "える" | "うる"
        | "てる" => Some(IchidanLower),
        "すぎる" | "ている" => Some(IchidanUpper),
        "ていただく" | "ておく" | "とく" => Some(GodanK),
        "てく" => Some(GodanKSokuon),
        "てくださる" | "ていらっしゃる" | "てらっしゃる" | "なさる" | "おっしゃる" | "ござる" => {
            Some(GodanRHonorific)
        }
        "てもらう" | "ちまう" | "てしまう" | "ちゃう" => Some(GodanW),
        "ておる" | "とる" | "たがる" | "きる" | "はる" => Some(GodanR),
        "てある" => Some(Aru),
        _ => None,
    }
}

/// The inflection class and dictionary form of the new predicate.
pub fn derived_verb<'a>(
    form: usize,
    suffix: &str,
    reading: &'a str,
) -> Option<(VerbClass, [&'a str; 2])> {
    use VerbClass::{IchidanLower, IchidanUpper};
    let class = match (form, suffix) {
        (2, "せる") => IchidanLower,
        (9, "る" | "られる") => [IchidanUpper, IchidanLower]
            .into_iter()
            .find(|&class| Conjugation::for_lemma(class, reading).is_some())?,
        _ => derived_verb_class(suffix)?,
    };
    let lemma = if suffix == "うる" {
        [reading.strip_suffix("うる")?, "える"]
    } else {
        [reading, ""]
    };
    Some((class, lemma))
}

pub(crate) fn adjectival_ending(suffix: &str) -> bool {
    suffix.ends_with("ない")
        || matches!(
            suffix,
            "たい"
                | "たく"
                | "やすい"
                | "やすく"
                | "にくい"
                | "にくく"
                | "づらい"
                | "がたい"
                | "てほしい"
                | "てよい"
                | "ていい"
                | "なく"
        )
}

fn head(verb: Option<Verb>, form: usize, suffix: &str, text: Word) -> Option<Head> {
    use VerbClass::*;
    if let Some(polite) = crate::conjugation::PoliteForm::from_suffix(suffix) {
        return Some(Head::Polite(polite));
    }
    if suffix.ends_with("れば") || (form, suffix) == (8, "ば") {
        return Some(Head::Conditional(verb));
    }
    if suffix == "たり" {
        return Some(Head::Listing);
    }
    if adjectival_ending(suffix) {
        return Some(Head::Adjective);
    }
    if suffix.ends_with('た') && text.as_str().ends_with(['た', 'だ']) {
        return Some(Head::Past);
    }
    if let Some((class, lemma)) = derived_verb(form, suffix, text.as_str()) {
        return Some(Head::Verb(Verb {
            class,
            lemma: word(&lemma)?,
        }));
    }
    if suffix.ends_with('て') {
        return Some(if (form, suffix) == (6, "て") && verb.is_some() {
            Head::VerbTe
        } else {
            Head::Te
        });
    }
    match (form, suffix) {
        (4, "") => Some(Head::Renyou(verb)),
        (5, "") => verb.map(Head::Verb),
        (3, "れる") => Some(Head::Passive {
            original: verb?,
            derived: Verb {
                class: IchidanLower,
                lemma: text,
            },
        }),
        _ => None,
    }
}

/// A trailing grammatical unit known to be contiguous with the cursor.
/// Keep it alongside the host's history and discard it at editing boundaries.
#[derive(Clone, Copy, Debug)]
pub struct Pending {
    text: Word,
    head: Head,
    active_start: usize,
    root: bool,
}
impl Pending {
    pub fn text(&self) -> &str {
        self.text.as_str()
    }

    fn replaceable_stem(&self) -> Option<&str> {
        if !self.root {
            return None;
        }
        let verb = match &self.head {
            Head::Verb(verb) | Head::Renyou(Some(verb)) => verb,
            Head::Passive { original, .. } => original,
            _ => return None,
        };
        let (_, stem) = Conjugation::for_lemma(verb.class, verb.lemma.as_str())?;
        (!stem.is_empty() && self.text().get(self.active_start..)?.starts_with(stem))
            .then_some(stem)
    }

    /// Bare right-hand verb endings share keys with editing commands. An
    /// immediately preceding, replaceable verb stem gives the ending priority.
    pub fn uses_commands(&self, raw: &str) -> bool {
        !matches!(raw, "-T" | "-K" | "-N" | "-Tn" | "-Kn" | "-Nn")
            || self.replaceable_stem().is_none()
    }
}

/// Compare the two kana tails at a UTF-8 boundary, leaving common text in place.
#[derive(Clone, Copy, Debug)]
pub struct Replacement {
    pub common_bytes: usize,
    text: Word,
}
impl Replacement {
    pub fn suffix(&self) -> &str {
        &self.text.as_str()[self.common_bytes..]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Update {
    pub pending: Option<Pending>,
    pub replacement: Option<Replacement>,
    pub honorific: Option<HonorificLookup>,
}

#[derive(Clone, Copy, Debug)]
enum Copula {
    Plain,
    PlainPast,
    Negative,
    NegativePast,
    NegativeContinuative,
    Polite,
    PolitePast,
    PoliteNegative,
    PoliteNegativePast,
}

impl Copula {
    fn from_ending(ending: &str) -> Option<Self> {
        use Copula::*;
        Some(match ending {
            "だ" => Plain,
            "だった" => PlainPast,
            "じゃない" => Negative,
            "じゃなかった" => NegativePast,
            "じゃなく" => NegativeContinuative,
            "です" => Polite,
            "でした" => PolitePast,
            "ではありません" => PoliteNegative,
            "ではありませんでした" => PoliteNegativePast,
            _ => return None,
        })
    }

    fn inflect(self, form: usize, suffix: &str) -> Option<&'static str> {
        use Copula::*;
        Some(match (self, form, suffix) {
            (Plain, 6, "た") => "だった",
            (Plain, 0, "ない") => "じゃない",
            (Plain, 4, "ます") => "です",
            (PlainPast, 4, "ます") => "でした",
            (Negative, 4, "ます") => "ではありません",
            (NegativePast, 4, "ます") => "ではありませんでした",
            (Plain | PlainPast, 0, "なかった")
            | (PlainPast, 0, "ない")
            | (Negative | NegativeContinuative, 6, "た") => "じゃなかった",
            (Plain, 4, "") | (Plain, 6, "て") => "で",
            (Plain | PlainPast, 6, "たら") => "だったら",
            (Plain | PlainPast, 6, "たり") => "だったり",
            (Plain, 8, "ば") => "なら",
            (Plain, 7, "") => "だろう",
            (Plain, 0, "なくて") | (Negative | NegativeContinuative, 6, "て") => "じゃなくて",
            (Plain, 0, "ないで") => "じゃないで",
            (Plain, 0, "なく") | (Negative | NegativeContinuative, 4, "") => "じゃなく",
            (Plain, 0, "なければ") | (Negative | NegativeContinuative, 8, "ば") => {
                "じゃなければ"
            }
            (Plain, 0, "なきゃ") => "じゃなきゃ",
            (Negative | NegativeContinuative | NegativePast, 6, "たら") => "じゃなかったら",
            (Negative | NegativeContinuative | NegativePast, 6, "たり") => "じゃなかったり",
            (Polite, 6, "た") => "でした",
            (Polite, 0, "ない") | (Polite, 4, "ません") => "ではありません",
            (Polite, 0, "なかった")
            | (Polite, 4, "ませんでした")
            | (PolitePast, 0, "ない")
            | (PoliteNegative, 6, "た") => "ではありませんでした",
            (Polite, 6, "て") => "でして",
            (Polite, 7, "") => "でしょう",
            (Polite | PolitePast, 6, "たら") => "でしたら",
            (Polite | PolitePast, 6, "たり") => "でしたり",
            (PoliteNegative, 6, "て") => "ではありませんで",
            (PoliteNegative | PoliteNegativePast, 6, "たら") => "ではありませんでしたら",
            _ => return None,
        })
    }
}

/// Inflect a recognized copula without involving a lexical verb.
pub fn copula_tail(previous: &str, form: usize, suffix: &str) -> Option<&'static str> {
    Copula::from_ending(previous)?.inflect(form, suffix)
}

/// Grammatical uses of the standalone fixed endings.
pub fn fixed_tail_form(raw: &str, text: &str) -> Option<(usize, &'static str)> {
    match (raw, text) {
        ("-TKNA", "ば") => Some((8, "ば")),
        ("-STA", "ら") => Some((6, "たら")),
        ("-STIU", "り") => Some((6, "たり")),
        _ => None,
    }
}

/// Shared rules for connecting a particle to a complete grammatical tail.
pub fn particle_tail<const N: usize>(
    previous: &str,
    particle: &str,
    plain_copula: bool,
) -> Option<Text<N>> {
    let (particle, punctuation) = particle
        .strip_suffix('、')
        .map_or((particle, ""), |p| (p, "、"));
    let stem = if plain_copula {
        previous.strip_suffix('だ')?
    } else {
        previous
    };
    let (connector, ending) = match (plain_copula, particle) {
        (_, "を" | "をも") => (if plain_copula { "なの" } else { "の" }, particle),
        (true, "では" | "でも") => ("", particle),
        // A typed の stays explicit. Only the copula before it changes.
        (true, ending) if ending.starts_with('の') => ("な", ending),
        _ => return None,
    };
    let mut result = Text::new();
    result.push(stem).ok()?;
    result.push(connector).ok()?;
    result.push(ending).ok()?;
    result.push(punctuation).ok()?;
    Some(result)
}

/// Insert a conjugated する outside an already completed past or listing form.
pub fn outer_suru<const N: usize>(
    previous: &str,
    listing: bool,
    form: usize,
    suffix: &str,
) -> Option<Text<N>> {
    let (link, inflection) = match (listing, form, suffix) {
        (true, 8, "ば") => ("", "すれば"),
        (true, 6, "た") => ("", "した"),
        (true, 0, "ない") => ("", "しない"),
        (true, 6, "ている") => ("", "している"),
        (true, 6, "たら") => ("", "したら"),
        (true, 6, "たり") => ("", "したり"),
        (true, 6, "て") => ("", "して"),
        (true, 4, "ます") => ("", "します"),
        (true, 4, "ました") => ("", "しました"),
        (true, 0, "なかった") => ("", "しなかった"),
        (false, 6, "た") => ("り", "した"),
        (false, 0, "ない") => ("りは", "しない"),
        (false, 6, "ている") => ("り", "している"),
        (false, 6, "て") => ("り", "して"),
        (false, 4, "ます") => ("り", "します"),
        (false, 4, "ました") => ("り", "しました"),
        (false, 0, "なかった") => ("りは", "しなかった"),
        (false, 8, "ば") => ("り", "すれば"),
        _ => return None,
    };
    let mut result = Text::new();
    result.push(previous).ok()?;
    result.push(link).ok()?;
    result.push(inflection).ok()?;
    Some(result)
}

/// Add another negative layer inside ば, preserving the outer condition.
pub fn negative_condition<const N: usize>(
    previous: &str,
    lexical_lemma: Option<(&str, VerbClass)>,
) -> Option<Text<N>> {
    let mut result = Text::new();
    if let Some(stem) = previous.strip_suffix("なければ") {
        result.push(stem).ok()?;
        result.push("なくなければ").ok()?;
    } else if previous.ends_with("たりすれば") {
        result.push(previous.strip_suffix("すれば")?).ok()?;
        result.push("しなければ").ok()?;
    } else if previous == "なら" {
        result.push("じゃなければ").ok()?;
    } else if let Some((lemma, class)) = lexical_lemma {
        let (row, stem) = Conjugation::for_lemma(class, lemma)?;
        return row.inflect(stem, 0, "なければ").ok();
    } else {
        result.push(previous.strip_suffix("ければ")?).ok()?;
        result.push("くなければ").ok()?;
    }
    Some(result)
}

/// Express an otherwise unavailable conditional + past as たりすれば.
pub fn past_inside_condition<const N: usize>(
    previous: &str,
    lexical_lemma: Option<(&str, VerbClass)>,
) -> Option<Text<N>> {
    let mut result = Text::new();
    if let Some(stem) = previous.strip_suffix("なければ") {
        result.push(stem).ok()?;
        result.push("なかったり").ok()?;
    } else if let Some((lemma, class)) = lexical_lemma {
        let (row, stem) = Conjugation::for_lemma(class, lemma)?;
        result = row.inflect(stem, 6, "たり").ok()?;
    } else {
        result.push(previous.strip_suffix("ければ")?).ok()?;
        result.push("かったり").ok()?;
    }
    result.push("すれば").ok()?;
    Some(result)
}

/// Attach a conjugational ending to an identified i-adjective tail.
pub fn adjective_tail<const N: usize>(
    previous: &str,
    form: usize,
    suffix: &str,
) -> Option<Text<N>> {
    use AdjectiveEnding::*;
    let regular_stem = previous
        .strip_suffix('い')
        .or_else(|| previous.strip_suffix('く'))?;
    let ii = previous == "いい" || previous.ends_with("ていい") || previous.ends_with("でいい");
    let mut result = Text::new();
    if ii {
        result.push(previous.strip_suffix("いい")?).ok()?;
        result.push("よ").ok()?;
    } else {
        result.push(regular_stem).ok()?;
    }
    let ending = match (form, suffix) {
        (4, "") => Continuative.suffix(),
        (4, "そう") if ii || previous.ends_with("ない") || previous.ends_with("なく") => {
            "さそう"
        }
        (4, "そう") => "そう",
        (4, "げ") => "げ",
        (4, "さ" | "たさ") => "さ",
        (0, "なくて") => "くなくて",
        (0, "ないで") => "くないで",
        (0, "なきゃ") => "くなきゃ",
        (0, "なけりゃ") => "くなけりゃ",
        (6, "たら") => Tara.suffix(),
        (6, "たり") => "かったり",
        (0, "なかったら") => "くなかったら",
        (0, "ない") => Negative.suffix(),
        (0, "なかった") => NegativePast.suffix(),
        (0, "なければ") => "くなければ",
        (0, "なく") => NegativeContinuative.suffix(),
        (8, "ば") => Conditional.suffix(),
        (6, "た") => Past.suffix(),
        (6, "て") => Te.suffix(),
        _ => return None,
    };
    result.push(ending).ok()?;
    Some(result)
}

/// The connection chosen for two adjacent verbs. The host emits one result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Connection {
    Unknown,
    Te,
    TeAuxiliary,
    Renyou,
    Honorific,
}

impl Connection {
    pub fn for_verb(
        raw: &str,
        class: VerbClass,
        lemma: &str,
        preceding_renyou: Option<&str>,
        explicit_te: bool,
    ) -> Self {
        use VerbClass::*;
        if class == Suru && lemma == "とする" && ime::is_phonetic_to_suru(raw) {
            return Self::Unknown;
        }
        let ordinary = match (class, lemma) {
            (GodanR, "なる") => Self::Honorific,
            (Kuru, "くる")
            | (Iku, "いく")
            | (Aru, "ある")
            | (IchidanUpper, "いる" | "みる")
            | (IchidanLower, "あげる" | "くれる")
            | (Kureru, "くれる")
            | (GodanK, "おく" | "いただく")
            | (GodanR, "やる")
            | (GodanW, "しまう" | "もらう")
            | (GodanRHonorific, "くださる" | "いらっしゃる") => Self::TeAuxiliary,
            _ => Self::Te,
        };
        if explicit_te {
            return if ordinary == Self::Honorific {
                Self::Te
            } else {
                ordinary
            };
        }
        let productive = matches!(
            (class, lemma),
            (
                GodanS,
                "だす" | "なおす" | "とおす" | "こなす" | "つくす" | "のこす"
            ) | (GodanK, "ぬく")
                | (GodanM, "こむ")
                | (GodanR, "おわる" | "きる" | "かかる" | "まくる" | "あやまる")
                | (GodanW, "あう" | "そこなう")
                | (IchidanUpper, "すぎる" | "あきる" | "そんじる")
                | (
                    IchidanLower,
                    "つづける"
                        | "はじめる"
                        | "おえる"
                        | "かける"
                        | "そびれる"
                        | "そこねる"
                        | "かねる"
                        | "おくれる"
                        | "わすれる"
                        | "あぐねる"
                        | "つける"
                        | "なれる"
                        | "える"
                )
        );
        if productive
            || preceding_renyou.is_some_and(|first| registered_compound(first, class, lemma))
        {
            Self::Renyou
        } else {
            ordinary
        }
    }
}

// NINJAL Compound Verb Lexicon (CC BY 4.0), reduced to regular reading pairs.
// See docs/examples.md for the source and generation procedure.
const COMPOUND_PAIRS: &str = include_str!("compound_pairs.tsv");

fn listed_compound(first: &str, second: &str) -> bool {
    use core::cmp::Ordering;
    let mut rows = COMPOUND_PAIRS;
    while !rows.is_empty() {
        let middle = rows.len() / 2;
        let bytes = rows.as_bytes();
        let start = bytes[..middle]
            .iter()
            .rposition(|&b| b == b'\n')
            .map_or(0, |i| i + 1);
        let end = bytes[middle..]
            .iter()
            .position(|&b| b == b'\n')
            .map_or(rows.len(), |i| middle + i);
        let row = rows[start..end]
            .split_once('\t')
            .expect("generated compound pair");
        match (first, second).cmp(&row) {
            Ordering::Equal => return true,
            Ordering::Less => rows = &rows[..start],
            Ordering::Greater => rows = rows.get(end + 1..).unwrap_or_default(),
        }
    }
    false
}

fn registered_compound(first: &str, class: VerbClass, lemma: &str) -> bool {
    if listed_compound(first, lemma)
        // The lexicon's grammatical notes also attest 鳴きしきる.
        || (first, class, lemma) == ("なき", VerbClass::GodanR, "しきる")
    {
        return true;
    }
    let Some((conjugation, stem)) = Conjugation::for_lemma(class, lemma) else {
        return false;
    };
    // The spelling of a registered compound is the first verb's continuative
    // followed by the second verb's stem, with the latter's inflection class.
    crate::tables::VERB_MAP.iter().any(|&(_, entry)| {
        let [registered, row] = entry else {
            return false;
        };
        registered.starts_with(first)
            && Conjugation::from_row(row).is_some_and(|compound| {
                compound == conjugation
                    && compound
                        .registered_prefix(registered)
                        .and_then(|prefix| prefix.strip_prefix(first))
                        == Some(stem)
            })
    })
}

/// A one-stroke phonetic reading may be interpreted as a verb for a licensed
/// compound. Its ordinary analysis remains phonetic outside that context.
pub fn phonetic_compound_verb(raw: &str, reading: &str) -> Option<VerbClass> {
    let stroke = Stroke::parse(raw).ok()?;
    if stroke.star
        || stroke.hash
        || !stroke.hyphen
        || !stroke.left.particle.is_empty()
        || !stroke.right.particle.is_empty()
        || !stroke.right.consonant.is_empty()
        || stroke.right.vowel != "U"
    {
        return None;
    }
    Some(match reading {
        "とう" | "こう" => VerbClass::GodanWUonbin,
        "あう" | "いう" | "おう" | "かう" | "くう" | "すう" | "そう" | "ぬう" | "はう" | "まう"
        | "ゆう" | "よう" => VerbClass::GodanW,
        _ => return None,
    })
}

impl Pending {
    fn honorific_source(self) -> Option<Verb> {
        match self.head {
            Head::Verb(verb) | Head::Passive { derived: verb, .. } | Head::Renyou(Some(verb)) => {
                Some(verb)
            }
            _ => None,
        }
    }

    fn attach_honorific(self, honorific: Honorific) -> Option<(Word, Option<Head>, usize, bool)> {
        let verb = self.honorific_source()?;
        let stem = verb.inflect(4, "")?;
        if let Some((text, class)) =
            honorific.apply_for_source(verb.lemma.as_str(), stem.as_str(), Some(verb.class), None)
        {
            if class == Some(VerbClass::Desu)
                && let Some(noun) = text.as_str().strip_suffix('だ')
            {
                return Some((text, Some(Head::Copula(Copula::Plain)), noun.len(), false));
            }
            let next = class.map(|class| Head::Verb(Verb { class, lemma: text }));
            Some((text, next, 0, false))
        } else {
            let before = &self.text()[self.active_start..];
            Some((word(&[before])?, Some(self.head), 0, self.root))
        }
    }

    fn attach_form(self, form: usize, suffix: &str) -> Option<(Word, Option<Head>, usize, bool)> {
        let before = &self.text()[self.active_start..];
        if matches!(self.head, Head::VerbTe) {
            let verb = Verb {
                class: VerbClass::IchidanLower,
                lemma: word(&[before, "る"])?,
            };
            // An explicit te-form auxiliary can reuse the linker already on screen.
            let text = if form == 6
                && let Some(auxiliary) = suffix.strip_prefix('て').filter(|tail| !tail.is_empty())
            {
                word(&[before, auxiliary])?
            } else {
                verb.inflect(form, suffix)?
            };
            return Some((text, head(Some(verb), form, suffix, text), 0, false));
        }
        let active = match self.head {
            Head::Verb(v) | Head::Passive { derived: v, .. } | Head::Renyou(Some(v)) => Some(v),
            _ => None,
        };
        let past = matches!(
            self.head,
            Head::Past
                | Head::Copula(
                    Copula::PlainPast
                        | Copula::NegativePast
                        | Copula::PolitePast
                        | Copula::PoliteNegativePast
                )
                | Head::Polite(
                    crate::conjugation::PoliteForm::Past
                        | crate::conjugation::PoliteForm::NegativePast
                )
        );
        let listing = matches!(self.head, Head::Listing);
        if (past || listing)
            && let Some(text) = outer_suru(before, listing, form, suffix)
        {
            let next = head(None, form, suffix, text);
            return Some((text, next, 0, false));
        }
        if let Head::Conditional(verb) = self.head {
            let lemma = verb.as_ref().map(|v| (v.lemma.as_str(), v.class));
            let text = match (form, suffix) {
                (0, "ない") => negative_condition(before, lemma),
                (6, "た") => past_inside_condition(before, lemma),
                _ => None,
            }?;
            return Some((text, Some(Head::Conditional(None)), 0, false));
        }
        if matches!(self.head, Head::Past) {
            let (ending, next) = match (form, suffix) {
                (6, "たら") => ("ら", None),
                (6, "たり") => ("り", Some(Head::Listing)),
                _ => return None,
            };
            return Some((word(&[before, ending])?, next, 0, false));
        }
        if (form, suffix) == (5, "") {
            return None;
        }
        if let Head::Copula(copula) = self.head {
            let ending = copula.inflect(form, suffix)?;
            let text = word(&[ending])?;
            return Some((
                text,
                Copula::from_ending(ending)
                    .map(Head::Copula)
                    .or_else(|| head(None, form, suffix, text)),
                0,
                false,
            ));
        }
        if let Head::Polite(polite) = self.head {
            let (prefix, ending) = polite.attach(before, form, suffix)?;
            let text = word(&[prefix, ending])?;
            return Some((text, head(None, form, ending, text), 0, false));
        }
        let text = match self.head {
            Head::Adjective => adjective_tail(before, form, suffix)?,
            Head::Passive { original, .. } if form == 2 => {
                let causative = original.inflect(2, "せる")?;
                word(&[
                    causative.as_str().strip_suffix('る')?,
                    "られ",
                    suffix
                        .strip_prefix("せられ")
                        .or_else(|| suffix.strip_prefix('せ'))?,
                ])?
            }
            _ => active?.inflect(form, suffix)?,
        };
        let next = if matches!(self.head, Head::Adjective)
            && matches!((form, suffix), (4, "") | (0, "なく"))
        {
            Some(Head::Adjective)
        } else {
            head(active, form, suffix, text)
        };
        Some((text, next, 0, self.root && form == 3))
    }

    fn attach(
        self,
        raw: &str,
        verb: Verb,
        incoming: Word,
        (form, suffix): (usize, &str),
        suffix_only: bool,
        phonetic: bool,
    ) -> Option<(Word, Option<Head>, usize, bool)> {
        use VerbClass::*;
        let before = &self.text()[self.active_start..];
        let active = match self.head {
            Head::Verb(v)
            | Head::PhoneticVerb(v)
            | Head::Passive { derived: v, .. }
            | Head::Renyou(Some(v)) => Some(v),
            _ => None,
        };
        if (verb.class, verb.lemma.as_str()) == (Suru, "する") {
            return self.attach_form(form, suffix);
        }
        let first = active.and_then(|verb| verb.inflect(4, ""));
        let connection = Connection::for_verb(
            raw,
            verb.class,
            verb.lemma.as_str(),
            first.as_ref().map(Word::as_str),
            matches!(self.head, Head::Te | Head::VerbTe),
        );
        if (phonetic || matches!(self.head, Head::PhoneticVerb(_)))
            && connection != Connection::Renyou
        {
            return None;
        }
        if suffix_only
            && matches!(connection, Connection::Te)
            && !matches!(verb.class, Suru | SuruSa)
            && let Some(stem) = self.replaceable_stem()
        {
            let text = word(&[stem, incoming.as_str()])?;
            let verb = Verb {
                class: verb.class,
                lemma: word(&[stem, verb.lemma.as_str()])?,
            };
            return Some((
                text,
                head(Some(verb), form, suffix, text),
                0,
                matches!((form, suffix), (4 | 5, "") | (3, "れる")),
            ));
        }
        let link = match (connection, self.head) {
            (Connection::Te | Connection::TeAuxiliary, Head::Te | Head::VerbTe)
            | (Connection::Renyou, Head::Renyou(_)) => word(&[before])?,
            (Connection::Te | Connection::TeAuxiliary, _) => active?.inflect(6, "て")?,
            (Connection::Renyou, _) => first?,
            (Connection::Honorific, Head::Verb(base))
                if self.root
                    && !matches!(base.class, Suru | Kuru | Aru)
                    && base.lemma.as_str().chars().count() > 1 =>
            {
                let stem = base.inflect(4, "")?;
                word(&["お", stem.as_str(), "に"])?
            }
            (Connection::Honorific | Connection::Unknown, _) => return None,
        };
        let text = word(&[link.as_str(), incoming.as_str()])?;
        if matches!(connection, Connection::TeAuxiliary) {
            let combined = Verb {
                class: verb.class,
                lemma: word(&[link.as_str(), verb.lemma.as_str()])?,
            };
            return Some((text, head(Some(combined), form, suffix, text), 0, false));
        }
        Some((
            text,
            head(Some(verb), form, suffix, incoming),
            link.as_str().len(),
            !matches!(connection, Connection::Honorific)
                && matches!((form, suffix), (4 | 5, "") | (3, "れる")),
        ))
    }
}

/// The hosts decide when their text is still editable. Unsupported shapes and
/// words exceeding the bounded tail buffer are handled as ordinary input.
pub fn advance(
    raw: &str,
    mut state: State,
    rules: &RuleStore,
    previous: Option<&Pending>,
) -> Result<Update> {
    state.mode = Mode::Kana;
    state = state.with_pending_sokuon(false);
    let commands = previous.is_none_or(|pending| pending.uses_commands(raw));
    let analysis = ime::analyze(raw, state, commands, rules)?;
    let mut update = Update {
        pending: None,
        replacement: None,
        honorific: analysis.honorific_lookup().copied(),
    };
    if analysis.translation.request != crate::Request::Output
        || analysis.translation.next.input_mode != state.input_mode
        || !analysis.translation.output.operations().is_empty()
    {
        return Ok(update);
    }
    let segments = analysis.segments();
    let Some(segment) = segments.last() else {
        return Ok(update);
    };
    let text = analysis.canonical_text.as_str();
    let reading = if segment.kind == SegmentKind::Particle {
        text.strip_suffix('、').unwrap_or(text)
    } else {
        text
    };
    if !reading.chars().all(|ch| matches!(ch, 'ぁ'..='ゖ')) {
        return Ok(update);
    }
    let Some(incoming) = word(&[text]) else {
        return Ok(update);
    };
    let ending_index = segments.len() - 1;
    if segment.end != text.len() {
        return Ok(update);
    }
    let adjective = analysis.adjective_ending(ending_index);
    let copula_start = if segment.kind == SegmentKind::Copula {
        Some(segment.start)
    } else {
        segment
            .verb
            .filter(|info| info.class == Some(VerbClass::Desu))
            .map(|info| segment.start + info.stem_bytes.unwrap_or(0))
    };
    let copula =
        copula_start.and_then(|start| Some((start, Copula::from_ending(text.get(start..)?)?)));
    if segments.len() != 1 && adjective.is_none() && copula.is_none() {
        return Ok(update);
    }
    let form = Stroke::parse(raw)
        .ok()
        .and_then(|s| stroke_ending(&s, state.input_mode));
    let phonetic = (segment.kind == SegmentKind::Sound && segments.len() == 1)
        .then(|| phonetic_compound_verb(raw, text))
        .flatten();
    let verb = segment
        .verb
        .and_then(|info| Verb::from_stroke(text, info))
        .or_else(|| {
            Some(Verb {
                class: phonetic?,
                lemma: incoming,
            })
        });
    let verb_form = form
        .filter(|(form, _)| {
            matches!(segment.kind, SegmentKind::Verb | SegmentKind::FixedKana)
                && segment.verb.is_some_and(|info| {
                    info.class != Some(VerbClass::Desu) && usize::from(info.form) == *form
                })
        })
        .or_else(|| phonetic.map(|_| (5, "")));
    let honorific = Honorific::modifier(raw, state.input_mode);
    if let Some(honorific) = honorific
        && let Some(verb) = previous.and_then(|pending| pending.honorific_source())
    {
        update.honorific = HonorificLookup::new(honorific, verb.lemma.as_str(), Some(verb.class));
    }
    let fixed_form = (segment.kind == SegmentKind::FixedKana)
        .then(|| fixed_tail_form(raw, text))
        .flatten();
    let mut active_start = 0;
    let mut root = false;
    let mut effective = incoming;
    let next = if let Some((start, copula)) = copula {
        active_start = start;
        Some(Head::Copula(copula))
    } else if let Some(form) = adjective {
        active_start = segment.start;
        adjective_head(form)
    } else if let Some(previous) = previous
        && let Some((modified, next, offset, is_root)) = if let Some(honorific) = honorific {
            previous.attach_honorific(honorific)
        } else if segment.kind == SegmentKind::Particle
            && matches!(
                previous.head,
                Head::Verb(_)
                    | Head::Passive { .. }
                    | Head::Adjective
                    | Head::Copula(_)
                    | Head::Polite(_)
                    | Head::Past
            )
            && !(matches!(previous.head, Head::Adjective) && previous.text().ends_with('く'))
        {
            particle_tail(
                &previous.text()[previous.active_start..],
                text,
                matches!(previous.head, Head::Copula(Copula::Plain)),
            )
            .map(|text| (text, None, 0, false))
        } else if let Some((form, suffix)) = fixed_form {
            previous.attach_form(form, suffix)
        } else {
            let suffix_only = segment.verb.is_some_and(|info| info.stem_bytes == Some(0));
            verb_form.and_then(|form| {
                previous.attach(raw, verb?, incoming, form, suffix_only, phonetic.is_some())
            })
        }
        && let Some(text) = word(&[&previous.text()[..previous.active_start], modified.as_str()])
    {
        let common_bytes = previous
            .text()
            .chars()
            .zip(text.as_str().chars())
            .take_while(|(a, b)| a == b)
            .map(|(a, _)| a.len_utf8())
            .sum();
        update.replacement = Some(Replacement { common_bytes, text });
        effective = text;
        active_start = previous.active_start + offset;
        root = is_root;
        next
    } else if phonetic.is_some() {
        verb.map(Head::PhoneticVerb)
    } else if let Some((form, suffix)) = verb_form {
        root = matches!((form, suffix), (4 | 5, "") | (3, "れる"));
        head(verb, form, suffix, incoming)
    } else {
        None
    };
    update.pending = next.map(|head| Pending {
        text: effective,
        head,
        active_start,
        root,
    });
    Ok(update)
}

#[cfg(test)]
mod compound_tests {
    use super::{COMPOUND_PAIRS, listed_compound};

    #[test]
    fn indexed_compound_readings_match_the_generated_pairs() {
        let mut previous = None;
        for row in COMPOUND_PAIRS.lines() {
            let pair = row.split_once('\t').unwrap();
            assert!(previous.is_none_or(|before| before < pair), "{row}");
            assert!(listed_compound(pair.0, pair.1), "{row}");
            previous = Some(pair);
        }
        assert!(!listed_compound("あ", "あ"));
        assert!(!listed_compound("ん", "ん"));
        assert!(!listed_compound("たべ", "わびる"));
    }
}
