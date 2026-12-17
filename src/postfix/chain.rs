//! Re-inflect the last grammatical unit. Only an explicitly recognized
//! modifier reaches this module. A new lexical verb uses Connection instead.
use super::{
    Copula, Head, Layer, Pending, Verb, Word, adjective_tail, head, negative_condition,
    past_inside_condition, voiced_suffix, word,
};
use crate::{conjugation::PoliteForm, ime::VerbClass};

type Edit = (Word, Option<Head>, usize, bool);

fn result(text: Word, next: Head) -> Edit {
    (text, Some(next), 0, false)
}

fn as_verb(lemma: &str, class: VerbClass) -> Option<Verb> {
    Some(Verb {
        layer: Layer::Lexical,
        class,
        lemma: word(&[lemma])?,
    })
}

fn progressive(suffix: &str) -> bool {
    crate::tables::CONTRACTED_PROGRESSIVE.contains(&suffix)
        || matches!(
            suffix,
            "ている"
                | "ていない"
                | "ていた"
                | "ています"
                | "ていました"
                | "ていなかった"
                | "ていません"
                | "ていて"
        )
}

fn full_progressive(suffix: &str) -> Option<&str> {
    if let Some(i) = crate::tables::CONTRACTED_PROGRESSIVE
        .iter()
        .position(|&t| t == suffix)
    {
        return Some(crate::tables::AUXILIARIES[crate::tables::PARTICLE_KEY_LIST.len() + i].1);
    }
    progressive(suffix).then_some(suffix)
}

fn conjugate(verb: Verb, form: usize, suffix: &str) -> Option<Edit> {
    if verb.layer == Layer::Progressive && progressive(suffix) {
        let te = verb
            .lemma
            .as_str()
            .strip_suffix("いる")
            .or_else(|| verb.lemma.as_str().strip_suffix('る'))?;
        let suffix = if te == "で" || te.ends_with("ないで") || te.ends_with("ずに") {
            full_progressive(suffix)?
        } else {
            suffix
        };
        return from_te(te, form, suffix);
    }
    if verb.layer == Layer::Progressive && form == 2 && verb.class == VerbClass::IchidanLower {
        return from_te(verb.lemma.as_str().strip_suffix('る')?, form, suffix);
    }
    if let Layer::Passive(source) = verb.layer
        && form == 2
    {
        let (passive, causative) = match source {
            VerbClass::IchidanLower
            | VerbClass::IchidanUpper
            | VerbClass::Kuru
            | VerbClass::Kureru => ("られる", "させられる"),
            _ => ("れる", "せられる"),
        };
        let stem = verb.lemma.as_str().strip_suffix(passive)?;
        let v = as_verb(word(&[stem, causative])?.as_str(), VerbClass::IchidanLower)?;
        let v = Verb {
            layer: Layer::Passive(VerbClass::IchidanLower),
            ..v
        };
        let (f, s) = match suffix {
            "せる" => (5, ""),
            "せた" => (6, "た"),
            "せない" => (0, "ない"),
            "せて" => (6, "て"),
            _ => return None,
        };
        return conjugate(v, f, s);
    }
    if (matches!(verb.layer, Layer::Passive(_)) && form == 9)
        || (verb.layer == Layer::Potential && matches!(form, 2 | 3))
    {
        let prefix = word(&[verb.lemma.as_str(), "ように"])?;
        return suru(prefix.as_str(), form, suffix);
    }
    let (form, suffix) = match (verb.layer, form, suffix) {
        (Layer::Potential, 9, "る")
        | (Layer::Passive(_), 3, "れる")
        | (Layer::Causative, 2, "せる") => (5, ""),
        (Layer::Potential, 9, "た")
        | (Layer::Passive(_), 3, "れた")
        | (Layer::Causative, 2, "せた") => (6, "た"),
        (Layer::Potential, 9, "て")
        | (Layer::Passive(_), 3, "れて")
        | (Layer::Causative, 2, "せて") => (6, "て"),
        (Layer::Potential, 9, "ない")
        | (Layer::Passive(_), 3, "れない")
        | (Layer::Causative, 2, "せない") => (0, "ない"),
        (Layer::Potential, 9, "なかった") | (Layer::Passive(_), 3, "れなかった") => {
            (0, "なかった")
        }
        (Layer::Potential, 9, s) => (4, s),
        (Layer::Passive(_), 3, s) => (4, s.strip_prefix('れ')?),
        (Layer::Causative | Layer::Progressive, 9, s) => (
            3,
            match s {
                "る" => "れる",
                "ない" => "れない",
                "た" => "れた",
                "ます" => "れます",
                "ました" => "れました",
                "なかった" => "れなかった",
                "ません" => "れません",
                "て" => "れて",
                _ => return None,
            },
        ),
        (Layer::Completion, 6, "てしまう" | "ちゃう") => (5, ""),
        (Layer::Completion, 6, "てしまった" | "ちゃった") => (6, "た"),
        (Layer::Completion, 6, "てしまいます") => (4, "ます"),
        (Layer::Completion, 6, "てしまいました") => (4, "ました"),
        (Layer::Completion, 6, "てしまって") => (6, "て"),
        _ => (form, suffix),
    };
    let text = verb.inflect(form, suffix)?;
    Some((text, head(Some(verb), form, suffix, text), 0, false))
}

// Keep the connective outside the inflected verb. This also preserves its
// prefix on the next update (e.g. 読んだり + している + した).
fn linked(prefix: &str, verb: Verb, form: usize, suffix: &str) -> Option<Edit> {
    let (text, next, _, _) = conjugate(verb, form, suffix)?;
    Some((word(&[prefix, text.as_str()])?, next, prefix.len(), false))
}
fn suru(prefix: &str, form: usize, suffix: &str) -> Option<Edit> {
    linked(prefix, as_verb("する", VerbClass::Suru)?, form, suffix)
}

pub(super) fn past_or_listing(
    before: &str,
    listing: bool,
    form: usize,
    suffix: &str,
) -> Option<Edit> {
    if !listing {
        match (form, suffix) {
            (6, "た") => return Some(result(word(&[before, "った"])?, Head::Past(None))),
            // A text-only caller cannot recover the ます stem from た/だ.
            // The typed predicate handles polite forms before reaching here.
            (4, "ます" | "ました") => return None,
            (6, "たら") => return Some(result(word(&[before, "ら"])?, Head::Tara(None))),
            (6, "たり") => return Some(result(word(&[before, "り"])?, Head::Listing)),
            _ => {}
        }
    }
    let negative = matches!(
        (form, suffix),
        (0, "ない" | "なかった") | (4, "ません" | "ませんか?")
    );
    let prefix = word(&[
        before,
        if listing {
            ""
        } else if negative {
            "りは"
        } else {
            "り"
        },
    ])?;
    suru(prefix.as_str(), form, suffix)
}

// Reuse the existing て/で. In particular 読んで + てる and 読んでいる
// + てる share the linker. A lexical る verb like 建てる never enters here.
fn from_te(before: &str, form: usize, suffix: &str) -> Option<Edit> {
    let mut verb = as_verb(word(&[before, "る"])?.as_str(), VerbClass::IchidanLower)?;
    verb.layer = Layer::Progressive;
    if form == 6 {
        if let Some(tail) = suffix.strip_prefix('て').filter(|tail| !tail.is_empty()) {
            let text = word(&[before, tail])?;
            return Some((text, head(Some(verb), form, suffix, text), 0, false));
        }
        if suffix.starts_with("ちゃ") {
            let text = if let Some(stem) = before.strip_suffix('で') {
                let (voiced, rest) = voiced_suffix(suffix)?;
                word(&[stem, voiced, rest])?
            } else {
                word(&[before.strip_suffix('て')?, suffix])?
            };
            return Some((text, head(Some(verb), form, suffix, text), 0, false));
        }
    }
    if (form, suffix) == (5, "") {
        return Some(result(
            verb.lemma,
            Head::Verb(Verb {
                layer: Layer::Progressive,
                ..verb
            }),
        ));
    }
    if matches!(form, 2 | 9) {
        let v = as_verb(word(&[before, "いる"])?.as_str(), VerbClass::IchidanUpper)?;
        return conjugate(
            Verb {
                layer: Layer::Progressive,
                ..v
            },
            form,
            suffix,
        );
    }
    conjugate(verb, form, suffix)
}

fn adjective(before: &str, polite: bool, form: usize, suffix: &str) -> Option<Edit> {
    let plain = before
        .strip_suffix("です")
        .or_else(|| before.strip_suffix('て'))
        .unwrap_or(before);
    let dictionary = if let Some(stem) = plain.strip_suffix('く') {
        word(&[stem, "い"])?
    } else {
        word(&[plain])?
    };
    let plain = dictionary.as_str();
    let keep_polite = polite
        && matches!(
            (form, suffix),
            (5, "") | (0, "ない" | "なかった") | (6, "た")
        );
    let requested = match (form, suffix) {
        (4, "ます") => Some((5, "")),
        (4, "ました") => Some((6, "た")),
        (4, "ません") => Some((0, "ない")),
        _ => None,
    };
    if keep_polite || requested.is_some() {
        let (f, s) = requested.unwrap_or((form, suffix));
        let stem = if (f, s) == (5, "") {
            dictionary
        } else {
            adjective_tail(plain, f, s)?
        };
        let next = if s.ends_with('た') {
            Head::Past(None)
        } else {
            Head::PoliteAdjective
        };
        return Some(result(word(&[stem.as_str(), "です"])?, next));
    }
    if plain.ends_with("ない") && (form, suffix) == (0, "ないで") {
        return Some(result(word(&[plain, "で"])?, Head::Link));
    }
    if let Some(text) = adjective_tail(plain, form, suffix) {
        let next = match (form, suffix) {
            (4, "") | (0, "なく") => Head::Adjective,
            (6, "て") => Head::AdjectiveTe,
            _ => head(None, form, suffix, text)?,
        };
        return Some(result(text, next));
    }
    let ku: Word = adjective_tail(plain, 4, "")?;
    let stem = ku.as_str();
    if plain.ends_with("ない") && !progressive(suffix) {
        match (form, suffix) {
            (6, "てください" | "てくれ" | "てほしい" | "ていい") => {
                let tail = suffix.strip_prefix('て')?;
                let text = word(&[plain, "で", tail])?;
                return Some(result(
                    text,
                    if matches!(tail, "ほしい" | "いい") {
                        Head::Adjective
                    } else {
                        Head::Request
                    },
                ));
            }
            (0, "なくていい") => {
                return Some(result(word(&[stem, "ていい"])?, Head::Adjective));
            }
            (1, "ず") => return Some(result(word(&[stem, "て"])?, Head::AdjectiveTe)),
            (4, "ながら") => return Some(result(word(&[stem, "ても"])?, Head::Link)),
            (5, "")
            | (4, "たい")
            | (
                6,
                "てしまう"
                | "てしまった"
                | "てしまいます"
                | "てしまいました"
                | "てしまって"
                | "ちゃう"
                | "ちゃった",
            )
            | (2 | 3 | 9, _)
            | (4, "なさい" | "やすい" | "にくい")
            | (0, "ないでください") => {
                return suru(word(&[plain, "ように"])?.as_str(), form, suffix);
            }
            _ => {}
        }
    }
    if (plain.ends_with("たい") || plain.ends_with("ほしい") || plain.ends_with("いい"))
        && !matches!(
            (form, suffix),
            (7, "") | (4, "ましょう" | "ませんか?") | (1, "ず") | (0, "ないで" | "なくていい")
        )
    {
        // Desideratives and permission have no independent verb to
        // inflect. Keep the current adjective and its register available.
        return Some(result(
            word(&[before])?,
            if before.ends_with('て') {
                Head::AdjectiveTe
            } else if polite {
                Head::PoliteAdjective
            } else {
                Head::Adjective
            },
        ));
    }
    match (form, suffix) {
        (6, "ていい" | "てほしい") => Some(result(word(&[stem, suffix])?, Head::Adjective)),
        (0, "なくていい") => Some(result(word(&[stem, "なくていい"])?, Head::Adjective)),
        (6, "ちゃいけない") => Some(result(word(&[stem, "ちゃいけない"])?, Head::Adjective)),
        (7, "") => Some(result(word(&[plain, "だろう"])?, Head::Request)),
        (4, "ましょう") => Some(result(word(&[plain, "でしょう"])?, Head::Request)),
        (4, "ませんか?") => Some(result(word(&[stem, "ないですか?"])?, Head::Request)),
        (1, "ず") => Some(result(word(&[stem, "なくて"])?, Head::AdjectiveTe)),
        (4, "ながら") => Some(result(word(&[plain, "ながら"])?, Head::Link)),
        (0, "ないでください") => suru(stem, form, suffix),
        (0, "ないで") => Some(result(word(&[stem, "なくて"])?, Head::AdjectiveTe)),
        (6, _) if progressive(suffix) && plain.ends_with("ない") => {
            let base = plain.strip_suffix("ない")?;
            if let Some(te) = base
                .strip_suffix('い')
                .filter(|t| t.ends_with(['て', 'で']) || t.ends_with("ずに"))
                .or_else(|| base.ends_with(['て', 'で']).then_some(base))
            {
                let neg = match (
                    !te.ends_with("ないで")
                        && !te.ends_with("ずに")
                        && te != "で"
                        && crate::tables::CONTRACTED_PROGRESSIVE.contains(&suffix),
                    suffix.ends_with('た'),
                    suffix.ends_with("ます") || suffix.ends_with("ません"),
                ) {
                    (false, true, _) => "ていなかった",
                    (true, true, _) => "てなかった",
                    (false, _, true) => "ていません",
                    (true, _, true) => "てません",
                    (false, ..) => "ていない",
                    (true, ..) => "てない",
                };
                return from_te(te, 6, neg);
            }
            let full = full_progressive(suffix)?;
            let text = word(&[plain, "で", full.strip_prefix('て')?])?;
            Some((text, head(None, form, full, text), 0, false))
        }
        _ => suru(stem, form, suffix),
    }
}

// If the new ending has a polite counterpart, inflect the lexical verb
// inside ます first. Never treat the last syllable of ます as a new verb.
fn polite_past(past: &str, form: usize, suffix: &str) -> Option<Edit> {
    let (form, suffix) = match (form, suffix) {
        (0, "ない") => (4, "ません"),
        (6, "ている") => (6, "ています"),
        (6, "てる") => (6, "てます"),
        _ => (form, suffix),
    };
    past_or_listing(past, false, form, suffix)
}
fn courteous(
    before: &str,
    p: PoliteForm,
    verb: Option<Verb>,
    form: usize,
    suffix: &str,
) -> Option<Edit> {
    use PoliteForm::*;
    if matches!(p, Past | NegativePast) {
        if matches!((form, suffix), (6, "たら" | "たり")) {
            return past_or_listing(before, false, form, suffix);
        }
        let v = verb?;
        let past = if p == Past {
            v.inflect(6, "た")?
        } else {
            v.inflect(0, "なかった")?
        };
        return polite_past(past.as_str(), form, suffix);
    }
    if p == Continuative {
        return courteous(
            word(&[before.strip_suffix("まし")?, "ます"])?.as_str(),
            Present,
            verb,
            form,
            suffix,
        );
    }
    if let Some((stem, end)) = p.attach(before, form, suffix) {
        let text = word(&[stem, end])?;
        let next = match end {
            "ましたら" | "ませんでしたら" => Head::Tara(None),
            "ましたり" | "ませんでしたり" => Head::Listing,
            "ましょう" => Head::Volition(verb),
            "まし" => Head::Polite(Continuative, verb),
            "ますれば" => Head::Conditional(verb),
            "まして" | "ませんで" => Head::PoliteLink(p, verb?),
            _ => head(verb, form, end, text)?,
        };
        return Some(result(text, next));
    }
    let stem = before.strip_suffix(p.ending())?;
    let negative = p == Negative;
    if let Some(end) = match (form, suffix) {
        (4, "ます") => Some(if negative { "ません" } else { "ます" }),
        (4, "ました") => Some(if negative {
            "ませんでした"
        } else {
            "ました"
        }),
        (4, "ません") => Some("ません"),
        (4, "ませんか?") => Some("ませんか?"),
        (4, "ましょう") | (7, "") => Some("ましょう"),
        _ => None,
    } {
        let text = word(&[stem, end])?;
        return Some(result(text, head(verb, 4, end, text)?));
    }
    let verb = verb?;
    if negative && progressive(suffix) {
        let tail = if crate::tables::CONTRACTED_PROGRESSIVE.contains(&suffix) {
            "てません"
        } else {
            "ていません"
        };
        let edit = conjugate(verb, 6, tail)?;
        if suffix.ends_with('た') {
            let Head::Polite(_, base) = edit.1? else {
                return None;
            };
            return Some(result(
                word(&[edit.0.as_str(), "でした"])?,
                Head::Polite(NegativePast, base),
            ));
        }
        return Some(edit);
    }
    if negative {
        let plain = verb.inflect(0, "ない")?;
        return adjective(plain.as_str(), true, form, suffix);
    }
    let (f, s) = match (form, suffix) {
        (6, "ている" | "ています") => (6, "ています"),
        (6, "ていた" | "ていました") => (6, "ていました"),
        (6, "ていない" | "ていません") => (6, "ていません"),
        (6, "てる" | "てます") => (6, "てます"),
        (6, "てた" | "てました") => (6, "てました"),
        (6, "てない" | "てません") => (6, "てません"),
        (3, "れる") => (3, "れます"),
        (3, "れた") => (3, "れました"),
        (3, "れない") => (3, "れません"),
        (9, "る") => (9, "ます"),
        (9, "た") => (9, "ました"),
        (9, "ない") => (9, "ません"),
        (6, "てしまう") => (6, "てしまいます"),
        (6, "てしまった") => (6, "てしまいました"),
        (6, "てくれ") => (6, "てください"),
        _ => (form, suffix),
    };
    let (text, next, offset, _) = conjugate(verb, f, s)?;
    match next? {
        Head::Adjective => {
            let (body, head, _, _) = adjective(&text.as_str()[offset..], false, 4, "ます")?;
            Some((
                word(&[&text.as_str()[..offset], body.as_str()])?,
                head,
                offset,
                false,
            ))
        }
        Head::Verb(v) => linked(&text.as_str()[..offset], v, 4, "ます"),
        other => Some((text, Some(other), offset, false)),
    }
}

fn copular(before: &str, copula: Copula, form: usize, suffix: &str) -> Option<Edit> {
    use Copula::*;
    if matches!(
        copula,
        PlainPast | NegativePast | PolitePast | PoliteNegativePast
    ) {
        if matches!(copula, PolitePast | PoliteNegativePast)
            && !matches!((form, suffix), (6, "たら" | "たり"))
        {
            return polite_past(
                if copula == PolitePast {
                    "だった"
                } else {
                    "ではなかった"
                },
                form,
                suffix,
            );
        }
        return past_or_listing(before, false, form, suffix);
    }
    if let Some(ending) = copula.inflect(form, suffix) {
        let text = word(&[ending])?;
        let next = match ending {
            "なら" => Head::Conditional(None),
            "じゃなくて" => Head::AdjectiveTe,
            "で" => Head::Copula(Plain),
            "でして" => Head::Copula(Polite),
            "ではありませんで" => Head::Copula(PoliteNegative),
            "だろう" | "でしょう" => Head::Request,
            _ => Copula::from_ending(ending)
                .map(Head::Copula)
                .or_else(|| head(None, form, suffix, text))?,
        };
        return Some(result(text, next));
    }
    if matches!(copula, Negative | NegativeContinuative) {
        return adjective(before, false, form, suffix);
    }
    if copula == PoliteNegative {
        return adjective("ではない", true, form, suffix);
    }
    if let Some(ending) = match (form, suffix) {
        (0, "なければ") => Some("ではなければ"),
        (4, "ます") => Some("です"),
        (4, "ました") => Some("でした"),
        (4, "ません") => Some("ではありません"),
        (4, "ましょう") => Some("でしょう"),
        (4, "ませんか?") => Some("ではありませんか?"),
        (4, "") => Some("であり"),
        (8, "ば") => Some("であれば"),
        (1, "ず") => Some("ではなく"),
        (4, "ながら") => Some("でありながら"),
        (6, "ていい") => Some("でいい"),
        (0, "なくていい") => Some("じゃなくていい"),
        (6, "ちゃいけない") => Some("じゃいけない"),
        _ => None,
    } {
        let next = match ending {
            "でしょう" | "ではありませんか?" => Head::Request,
            "であり" => Head::Copula(Polite),
            "でありながら" => Head::Link,
            "であれば" | "ではなければ" => Head::Conditional(None),
            _ => Copula::from_ending(ending)
                .map(Head::Copula)
                .unwrap_or(Head::Adjective),
        };
        return Some(result(word(&[ending])?, next));
    }
    if progressive(suffix) {
        let tail = suffix.strip_prefix('て')?;
        let end = match tail {
            "る" => "いる",
            "ない" => "いない",
            "た" => "いた",
            "ます" => "います",
            "ました" => "いました",
            "なかった" => "いなかった",
            "ません" => "いません",
            "て" => "いて",
            _ => tail,
        };
        let text = word(&["で", end])?;
        let normal = word(&["て", end])?;
        return Some(result(text, head(None, 6, normal.as_str(), text)?));
    }
    match (form, suffix) {
        (4, "たい")
        | (6, "てほしい" | "てください" | "てくれ")
        | (0, "ないで" | "ないでください") => linked(
            "で",
            as_verb("いる", VerbClass::IchidanUpper)?,
            form,
            suffix,
        ),
        _ => suru("に", form, suffix),
    }
}

fn condition(before: &str, verb: Option<Verb>, form: usize, suffix: &str) -> Option<Edit> {
    if before == "であれば" && (form, suffix) == (0, "なければ") {
        return Some(result(word(&["ではなければ"])?, Head::Conditional(None)));
    }
    if matches!(before, "なら" | "であれば")
        && matches!((form, suffix), (6, "た") | (0, "なかった"))
    {
        let text = if suffix == "た" {
            "だったりすれば"
        } else {
            "じゃなかったりすれば"
        };
        return Some(result(word(&[text])?, Head::Conditional(None)));
    }
    if verb.is_none()
        && let Some(prefix) = before.strip_suffix("すれば")
    {
        let v = as_verb("する", VerbClass::Suru)?;
        let (text, next, offset, _) = condition("すれば", Some(v), form, suffix)?;
        return Some((
            word(&[prefix, text.as_str()])?,
            next,
            prefix.len() + offset,
            false,
        ));
    }
    let lemma = verb.as_ref().map(|v| (v.lemma.as_str(), v.class));
    if (form, suffix) == (0, "ない")
        && let Some(text) = negative_condition(before, lemma)
    {
        return Some(result(text, Head::Conditional(None)));
    }
    if (form, suffix) == (6, "た")
        && let Some(text) = past_inside_condition(before, lemma)
    {
        return Some(result(text, Head::Conditional(None)));
    }
    if (form, suffix) == (8, "ば") {
        return Some(result(word(&[before])?, Head::Conditional(verb)));
    }
    // Keep the conditional outside the new inflection when it has a
    // conditional of its own (話せば + ている -> 話していれば).
    let inner = if let Some(v) = verb {
        conjugate(v, form, suffix)
    } else if let Some(stem) = before.strip_suffix("ければ") {
        adjective(word(&[stem, "い"])?.as_str(), false, form, suffix)
    } else if before == "なら" || before == "であれば" {
        copular("だ", Copula::Plain, form, suffix)
    } else {
        None
    };
    if let Some((text, Some(next), offset, _)) = inner {
        let tail = text.as_str();
        let base = match next {
            Head::Verb(v) | Head::Passive { derived: v, .. } => Some(v),
            _ => None,
        };
        if let Some(v) = base {
            return linked(&tail[..offset], v, 8, "ば");
        }
        if matches!(next, Head::Adjective) {
            return Some(result(
                adjective_tail(tail, 8, "ば")?,
                Head::Conditional(None),
            ));
        }
        if matches!(next, Head::Past(_)) {
            let plain = tail.strip_suffix("です").unwrap_or(tail);
            return Some(result(word(&[plain, "りすれば"])?, Head::Conditional(None)));
        }
        if matches!(next, Head::Conditional(_)) {
            return Some(result(text, next));
        }
    }
    // There is no inflection after a closed conditional. Introduce the
    // following predicate with the conditional's own listing form.
    let base = if let Some(v) = verb {
        v.inflect(6, "たり")?
    } else if let Some(stem) = before.strip_suffix("ければ") {
        word(&[stem, "かったり"])?
    } else if matches!(before, "なら" | "であれば") {
        word(&["だったり"])?
    } else {
        word(&[before])?
    };
    suru(base.as_str(), form, suffix)
}

impl Pending {
    pub(super) fn attach_form(self, form: usize, suffix: &str) -> Option<Edit> {
        let before = &self.text()[self.active_start..];
        let unchanged = || Some((word(&[before])?, Some(self.head), 0, self.root));
        if (form, suffix) == (5, "")
            && !matches!(
                self.head,
                Head::VerbTe
                    | Head::Adjective
                    | Head::Copula(
                        Copula::Plain
                            | Copula::Polite
                            | Copula::Negative
                            | Copula::NegativeContinuative
                    )
                    | Head::AdjectiveTe
                    | Head::Listing
                    | Head::Link
                    | Head::Renyou(_)
                    | Head::Request
            )
        {
            return unchanged();
        }
        match self.head {
            // A second past contracts only after verbal た/だ. Negatives,
            // adjectives and an already contracted past carry no base verb.
            Head::Past(None) if (form, suffix) == (6, "た") => unchanged(),
            Head::Past(Some(verb)) if matches!((form, suffix), (4, "ます" | "ました")) => {
                conjugate(verb, 4, "ました")
            }
            Head::Past(None) if matches!((form, suffix), (4, "ます" | "ました")) => {
                // Adjectival pasts (including 〜なかった) take です.
                // A colloquial contraction such as したった has no ます stem.
                if before.ends_with("かった") {
                    return Some(result(word(&[before, "です"])?, self.head));
                }
                unchanged()
            }
            Head::Past(v) => {
                let past = before.strip_suffix("です").unwrap_or(before);
                if (form, suffix) == (6, "たら") {
                    return Some(result(word(&[past, "ら"])?, Head::Tara(v)));
                }
                past_or_listing(past, false, form, suffix)
            }
            Head::Listing => past_or_listing(before, true, form, suffix),
            Head::Tara(v) => {
                let base = before.strip_suffix('ら')?;
                match (form, suffix) {
                    (8, "ば") => Some(result(word(&[before, "ば"])?, Head::Conditional(None))),
                    (6, "たら") => unchanged(),
                    (6, "たり") => Some(result(word(&[base, "り"])?, Head::Listing)),
                    (0, "ない") => {
                        let text = if let Some(verb) = v {
                            verb.inflect(0, "なかったら")?
                        } else if let Some(stem) = base.strip_suffix("かった") {
                            word(&[stem, "くなかったら"])?
                        } else if let Some(stem) = base.strip_suffix("だった") {
                            word(&[stem, "じゃなかったら"])?
                        } else {
                            word(&[base, "りしなかったら"])?
                        };
                        Some(result(text, Head::Tara(None)))
                    }
                    _ => suru(word(&[base, "り"])?.as_str(), form, suffix),
                }
            }
            Head::Conditional(v) => condition(before, v, form, suffix),
            Head::VerbTe => from_te(before, form, suffix),
            Head::Te | Head::Link if before.ends_with("ないで") || before.ends_with('ず') => {
                if matches!(suffix, "てください" | "てくれ" | "ていい" | "てほしい")
                {
                    let tail = suffix.strip_prefix('て')?;
                    let link = if before.ends_with('ず') { "に" } else { "" };
                    return Some(result(
                        word(&[before, link, tail])?,
                        if matches!(tail, "ほしい" | "いい") {
                            Head::Adjective
                        } else {
                            Head::Request
                        },
                    ));
                }
                let prefix = if before.ends_with('ず') {
                    word(&[before, "に"])?
                } else {
                    word(&[before])?
                };
                let lemma = word(&[prefix.as_str(), "いる"])?;
                let mut v = as_verb(lemma.as_str(), VerbClass::IchidanUpper)?;
                v.layer = Layer::Progressive;
                conjugate(v, form, suffix)
            }
            Head::Te | Head::Link => suru(before, form, suffix),
            Head::AdjectiveTe | Head::Adjective => adjective(before, false, form, suffix),
            Head::PoliteAdjective => adjective(before, true, form, suffix),
            Head::Polite(PoliteForm::Past | PoliteForm::NegativePast, _)
            | Head::Copula(Copula::PolitePast | Copula::PoliteNegativePast)
                if matches!((form, suffix), (6, "た") | (4, "ます" | "ました")) =>
            {
                unchanged()
            }
            Head::Copula(Copula::PlainPast | Copula::NegativePast)
                if (form, suffix) == (6, "た") =>
            {
                unchanged()
            }
            Head::Copula(c @ (Copula::PlainPast | Copula::NegativePast))
                if matches!((form, suffix), (4, "ます" | "ました")) =>
            {
                let polite = c.inflect(4, "ます")?;
                Some(result(
                    word(&[polite])?,
                    Head::Copula(Copula::from_ending(polite)?),
                ))
            }
            Head::Copula(c) => copular(before, c, form, suffix),
            Head::Polite(p, verb) => courteous(before, p, verb, form, suffix),
            Head::PoliteLink(p, verb) => {
                let base = verb.inflect(4, p.ending())?;
                courteous(base.as_str(), p, Some(verb), form, suffix)
            }
            // くれ can also be the continuative of くれる. Inflect
            // that same auxiliary without inventing a reporting verb.
            Head::Request if before.ends_with("くれ") => match (form, suffix) {
                (6, "てください") => Some(result(
                    word(&[before.strip_suffix("くれ")?, "ください"])?,
                    Head::Request,
                )),
                (2 | 3 | 7 | 9, _)
                | (4, "" | "なさい" | "やすい" | "にくい" | "たい" | "ましょう" | "ながら")
                | (6, "てくれ")
                | (0, "ないでください") => unchanged(),
                _ => conjugate(
                    as_verb(word(&[before, "る"])?.as_str(), VerbClass::Kureru)?,
                    form,
                    suffix,
                ),
            },
            Head::Request => {
                if (form, suffix) == (4, "ます")
                    && let Some(stem) = before.strip_suffix("だろう")
                {
                    return Some(result(word(&[stem, "でしょう"])?, Head::Request));
                }
                unchanged()
            }
            Head::Volition(verb) => {
                if matches!((form, suffix), (4, "ます" | "ましょう"))
                    && !before.ends_with("ましょう")
                    && let Some(v) = verb
                {
                    return conjugate(v, 4, "ましょう");
                }
                unchanged()
            }
            Head::ProgressiveTe => {
                let bare = before
                    .strip_suffix("いて")
                    .or_else(|| before.strip_suffix('て'))?;
                let full = before.ends_with("いて");
                let mut v = as_verb(
                    word(&[bare, if full { "いる" } else { "る" }])?.as_str(),
                    if full {
                        VerbClass::IchidanUpper
                    } else {
                        VerbClass::IchidanLower
                    },
                )?;
                v.layer = Layer::Progressive;
                conjugate(v, form, suffix)
            }
            Head::Passive { original, .. } if form == 2 => {
                let causative = original.inflect(2, "せる")?;
                let stem = causative.as_str().strip_suffix('る')?;
                let derived = as_verb(word(&[stem, "られる"])?.as_str(), VerbClass::IchidanLower)?;
                let derived = Verb {
                    layer: Layer::Passive(VerbClass::IchidanLower),
                    ..derived
                };
                if suffix == "せる" {
                    return Some(result(derived.lemma, Head::Verb(derived)));
                }
                let text = word(&[stem, "られ", suffix.strip_prefix('せ')?])?;
                Some((text, head(Some(derived), form, suffix, text), 0, false))
            }
            Head::Renyou(None) => suru(before, form, suffix),
            Head::Verb(v)
            | Head::PhoneticVerb(v)
            | Head::Renyou(Some(v))
            | Head::Passive { derived: v, .. } => {
                if (form, suffix) == (4, "") && v.class == VerbClass::GodanRHonorific {
                    return Some(result(v.inflect(10, "")?, Head::Renyou(Some(v))));
                }
                let (text, next, offset, _) = conjugate(v, form, suffix)?;
                Some((text, next, offset, self.root && form == 3))
            }
        }
    }
}
