use mejiro_engine::{Event, EventKind, Session};

fn input(session: &mut Session, stroke: &str) -> Event {
    let event = session
        .process(stroke)
        .unwrap_or_else(|error| panic!("{stroke}: {error:?}"));
    if let Some(ticket) = event.ticket.filter(|_| !event.output.is_empty()) {
        let units = event.inserted_units.map_or_else(
            || event.output.text.as_str().chars().count() as u32,
            u32::from,
        );
        session.acknowledge(ticket, units).unwrap();
    }
    event
}

fn apply(text: &mut String, event: Event) {
    for _ in 0..event.erase_units {
        text.pop().expect("only erase the tracked suffix");
    }
    if matches!(event.kind, EventKind::Emit | EventKind::UndoRewrite) {
        text.push_str(event.output.text.as_str());
    }
}

#[test]
fn composes_known_grammar_and_default_te_form() {
    for (strokes, expected) in [
        (&["TKA-NA*", "n-n*"][..], "はなしていない"),
        (&["TKA-NA*", "nt-t*", "ntk-*"], "はなしたく"),
        (&["TKA-NA*", "nt-t*", "ntk-*", "-n*"], "はなしたくない"),
        (&["TKAnt-NAt*", "ntk-*", "-ntk*"], "はなしたくて"),
        (&["TKAnt-NAt*", "S-U"], "はなしたいそう"),
        (&["KAt-K", "-k*"], "かかせます"),
        (&["#KA-Kk"], "かきます"),
        (&["TIA-SYAk*"], "てらっしゃいます"),
        (&["TKAnt-NA*", "-n*"], "はなしやすくない"),
        (&["TKAnt-NAn*", "-TKNA"], "はなしにくければ"),
        (&["-ntk*", "-t*"], "してた"),
        (&["-ntk*", "-k*"], "してます"),
        (&["-ntk*", "-*"], "してる"),
        (&["-ntk*", "-*", "-n*"], "してない"),
        (&["-ntk*", "-n*"], "してない"),
        (&["-ntk*", "-k*", "-t*"], "してました"),
        (&["-ntk*", "-k*", "-n*", "-t*"], "してませんでした"),
        (&["-ntk*", "-ntk*"], "してて"),
        (&["-ntk*", "-TKNA"], "してれば"),
        (&["-ntk*", "-STA"], "してたら"),
        (&["-ntk*", "-STIU"], "してたり"),
        (&["YAU-SKNntk*", "-k*"], "よんでます"),
        (&["YAU-SKNntk*", "-TKNA"], "よんでれば"),
        (&["YAU-SKNntk*", "n-*", "-t*"], "よんでいた"),
        (&["-ntk*", "-SKI", "-k*"], "しています"),
        (&["-ntk*", "nk-*", "-k*"], "してしまいます"),
        (&["TKA-NA*", "-ntk*", "-t*"], "はなしてた"),
        (&["YAU-SKNntk*", "-t*"], "よんでた"),
        (&["-ntk*", "-t*", "-STA"], "してたら"),
        (&["-SYntk", "-t*"], "しかった"),
        (&["-SY", "-ntk*", "-t*"], "しかった"),
        (&["n-*", "-t*"], "していた"),
        (&["TKA-NAk*", "-t*"], "はなしました"),
        (&["TKA-NAk*", "ntk-*", "-t*"], "はなしました"),
        (&["TKA-NAk*", "ntk-t*"], "はなしますれば"),
        (&["TKA-NAnk*", "-ntk*"], "はなしませんで"),
        (&["TKA-NAk*", "-n*", "-t*"], "はなしませんでした"),
        (&["TKA-NAk*", "-nt*"], "はなしませんでした"),
        (&["TKA-NAtk*", "-n*"], "はなしたりはしません"),
        (&["TKA-NAk*", "-ntk*"], "はなしまして"),
        (&["TKA-NAk*", "ntk-ntk*"], "はなしましょう"),
        (&["TKAnk-NA*", "-tk*"], "はなしてしまいました"),
        (&["SKA-KA", "-STn", "-n*"], "わからなくない"),
        (&["-SY", "-n*"], "しくない"),
        (&["-SKIU", "ntk-t*"], "ければ"),
        (&["k-SYt", "-n*"], "しいのはしない"),
        (&["-TNIA*", "-SKI"], "でている"),
        (&["-TNIA*", "K-*", "-n*"], "でてこない"),
        (&["TKA-NA*", "AU-*"], "はなしておもう"),
        (&["TKA-NA*", "-T"], "はなつ"),
        (&["TKA-NA*", "-T", "-t*"], "はなった"),
        (&["TKA-NA*", "-STIA"], "はなれる"),
        (&["YAU-KNU*", "AU-*"], "およいでおもう"),
        (&["TKA-NA*", "TNA-S"], "はなしだす"),
        (&["TKA-NA*", "TU-TNU*", "-SKI"], "はなしつづけている"),
        (&["TKA-NA*", "NA-ST"], "おはなしになる"),
        (&["TKA-NA*", "NA-STtk"], "おはなしになりました"),
    ] {
        let mut session = Session::new();
        session.set_postfix(true);
        let mut text = String::new();
        for stroke in strokes {
            apply(&mut text, input(&mut session, stroke));
        }
        assert_eq!(text, expected, "{strokes:?}");
    }
}

#[test]
fn release_endings_work_as_postfix_and_preserve_the_derived_predicate() {
    for (strokes, expected) in [
        (&["YAU-SKN*", "t-k*"][..], "よんでください"),
        (&["YAU-SKN*", "t-nk*"], "よまないでください"),
        (&["YAU-SKN*", "nt-tk*"], "よんだら"),
        (&["YAU-SKN*", "nt-ntk*"], "よまないで"),
        (&["YAU-SKN*", "ntk-nk*"], "よみませんか?"),
        (&["YAU-SKN*", "nk-n*"], "よんじゃう"),
        (&["YAU-SKNntk*", "nk-n*"], "よんじゃう"),
        (&["TKA-NAntk*", "nk-nt*"], "はなしちゃった"),
        (&["YAUnk-SKNn*", "-t*"], "よんじゃった"),
        (&["YAU-SKN*", "nk-nk*", "-t*"], "よんじゃいけなかった"),
        (&["YAU-SKN*", "nt-nk*", "-t*"], "よまなくてよかった"),
    ] {
        let mut session = Session::new();
        session.set_postfix(true);
        let mut text = String::new();
        for stroke in strokes {
            apply(&mut text, input(&mut session, stroke));
        }
        assert_eq!(text, expected, "{strokes:?}");
    }
}

#[test]
fn copulas_and_explicit_adjective_endings_take_postfix_forms() {
    for (strokes, expected) in [
        (&["-TN", "-t*"][..], "でした"),
        (&["-SN", "-t*"], "だった"),
        (&["-SN", "-n*"], "じゃない"),
        (&["n-SY", "k-tk"], "しいのなので"),
        (&["-SN", "tk-"], "だで"),
        (&["-SN", "-t"], "だは"),
        (&["-SN", "k-tk"], "なので"),
        (&["SK-TN", "-t*"], "わけでした"),
        (&["-TN", "-n*", "-t*"], "ではありませんでした"),
        (&["-SNn", "-t*"], "じゃなかった"),
        (&["SK-SNn", "-t*"], "わけじゃなかった"),
        (&["-SNn", "ntk-*", "-ntk*"], "じゃなくて"),
        (&["-SY", "-t*"], "しかった"),
        (&["-SYt", "-STIU"], "しかったり"),
        (&["-SKIUntk"], "くて"),
        (&["-SY", "ntk-*", "-n*", "-t*"], "しくしなかった"),
        (&["-SY", "-n*", "-t*"], "しくなかった"),
        (&["-SKIU", "-ntk*"], "くて"),
        (&["-SKIU", "ntk-t*"], "ければ"),
    ] {
        let mut session = Session::new();
        session.set_postfix(true);
        let mut text = String::new();
        for stroke in strokes {
            apply(&mut text, input(&mut session, stroke));
        }
        assert_eq!(text, expected, "{strokes:?}");
    }
}

#[test]
fn fixed_endings_apply_conditional_and_listing_to_grammatical_tails() {
    for (strokes, expected) in [
        (&["-TKNA"][..], "ば"),
        (&["-STA"], "ら"),
        (&["-STIU"], "り"),
        (&["TKA-NA*", "-TKNA"], "はなせば"),
        (&["TKA-NA*", "-STA"], "はなしたら"),
        (&["TKA-NAt*", "-STIU"], "はなしたり"),
        (&["YAU-KNU*", "-STIU"], "およいだり"),
        (&["-SY", "-TKNA"], "しければ"),
        (&["-SY", "-STA"], "しかったら"),
        (&["-SY", "-STA", "-TKNA"], "しかったらば"),
        (&["-SY", "-t*", "-STA", "-TKNA"], "しかったらば"),
        (&["-SY", "-STIU"], "しかったり"),
        (&["-SI", "-TKNA"], "しければ"),
        (&["-SIU", "-STA"], "しかったら"),
        (&["-SKIU", "-STA"], "かったら"),
        (&["-SNn", "-STIU"], "じゃなかったり"),
    ] {
        let mut session = Session::new();
        session.set_postfix(true);
        let mut text = String::new();
        for stroke in strokes {
            apply(&mut text, input(&mut session, stroke));
        }
        assert_eq!(text, expected, "{strokes:?}");
    }
}

#[test]
fn particles_and_nested_endings_preserve_the_existing_scope() {
    for (strokes, expected) in [
        (&["-SNn", "k-k"][..], "じゃないのが"),
        (&["-SNn", "k-tk"], "じゃないので"),
        (&["-SNn", "k-ntk"], "じゃないのを"),
        (&["-SNnt", "#k-k"], "じゃなかったのが、"),
        (&["-TNt", "k-tk"], "でしたので"),
        (&["TKA-NAntk*", "-t"], "はなしては"),
        (&["TKA-NAntk*", "-tk"], "はなしても"),
        (&["-SY", "k-k"], "しいのが"),
        (&["-SY", "k-t"], "しいのは"),
        (&["-SY", "#k-k"], "しいのが、"),
        (&["-SY", "k-nt"], "しいのに"),
        (&["-SY", "k-", "t-"], "しいのに"),
        (&["-SY", "#k-nt"], "しいのに、"),
        (&["-SY", "k-tk"], "しいので"),
        (&["-SY", "nk-"], "しいのを"),
        (&["-SY", "k-ntk"], "しいのを"),
        (&["-SY", "nk-", "-tk"], "しいのをも"),
        (&["-SY", "-tk"], "しいも"),
        (&["-SY", "k-", "-tk"], "しいのも"),
        (&["-SY", "-k"], "しいが"),
        (&["-SY", "nt-"], "しいと"),
        (&["-SY", "k-", "nt-"], "しいのと"),
        (&["-SY", "k-nk"], "しいのか"),
        (&["-SY", "k-", "-k"], "しいのが"),
        (&["-SY", "-t"], "しいは"),
        (&["-SY", "k-", "tk-"], "しいので"),
        (&["-SI", "-t"], "しくは"),
        (&["TKA-NAt*", "-t"], "はなしたは"),
        (&["TKA-NAn*", "tk-"], "はなさないで"),
        (&["YAU-KNUt*", "-t"], "およいだは"),
        (&["TKA-NAt*", "-n*"], "はなしたりはしない"),
        (&["TKA-NA*", "-n*", "-t*"], "はなさなかった"),
        (&["TKA-NAt*", "-t*"], "はなしたった"),
        (&["TKA-NAt*", "-STIU", "-t*"], "はなしたりした"),
        (&["TKA-NAt*", "n-*"], "はなしたりしている"),
        (&["TKA-NAt*", "n-*", "-t*"], "はなしたりしていた"),
        (&["TKA-NAt*", "-n*", "-t*"], "はなしたりはしなかった"),
        (&["TKA-NA*", "-TKNA", "-n*", "-n*"], "はなさなくなければ"),
        (&["TKA-NA*", "-TKNA", "-t*"], "はなしたりすれば"),
        (&["-SY", "-STA", "-TKNA"], "しかったらば"),
        (
            &["-SY", "-STIU", "-TKNA", "-n*", "-n*"],
            "しかったりしなくなければ",
        ),
    ] {
        let mut session = Session::new();
        session.set_postfix(true);
        let mut text = String::new();
        for stroke in strokes {
            apply(&mut text, input(&mut session, stroke));
        }
        assert_eq!(text, expected, "{strokes:?}");
    }
}

#[test]
fn completed_predicates_keep_explicit_nominalizing_particles() {
    for (prefix, attributive) in [
        (&["-SNn"][..], "じゃない"),
        (&["-SNnt"], "じゃなかった"),
        (&["-TN"], "です"),
        (&["-TNt"], "でした"),
        (&["-SY"], "しい"),
        (&["-SKIU"], "い"),
        (&["TKA-NA*"], "はなす"),
        (&["TKA-NAt*"], "はなした"),
        (&["TKA-NAn*"], "はなさない"),
        (&["TKA-NA*", "nt-t*", "-n*"], "はなしたくない"),
    ] {
        for (stroke, ending) in [
            ("k-k", "のが"),
            ("k-t", "のは"),
            ("k-nt", "のに"),
            ("k-tk", "ので"),
            ("k-ntk", "のを"),
            ("k-nk", "のか"),
        ] {
            let mut session = Session::new();
            session.set_postfix(true);
            let mut text = String::new();
            for raw in prefix.iter().copied().chain([stroke]) {
                apply(&mut text, input(&mut session, raw));
            }
            assert_eq!(
                text,
                format!("{attributive}{ending}"),
                "{prefix:?}/{stroke}"
            );
        }
    }
}

#[test]
fn particle_postfix_preserves_explicit_forms_across_the_particle_table() {
    use mejiro_engine::{Context, particle, postfix::particle_tail};

    let keys = ["", "n", "t", "k", "tk", "nt", "nk", "ntk"];
    let contexts = [
        Context::Unknown,
        Context::Noun,
        Context::Place,
        Context::IndefiniteNoun,
        Context::Nominalizable,
        Context::AttributiveNa,
        Context::Incomplete,
        Context::QuestionPredicate,
        Context::QuestionParticle,
    ];
    for left in keys {
        for right in keys {
            for context in contexts {
                let output = particle(left, right, context).unwrap();
                if !output.operations().is_empty() {
                    continue;
                }
                let ending = output.text.as_str();
                let particle = ending.strip_suffix('、').unwrap_or(ending);
                for (base, copula) in [("たのしい", false), ("べんりだ", true)] {
                    let expected = match (copula, particle) {
                        (false, "を" | "をも") => format!("たのしいの{ending}"),
                        (true, "を" | "をも") => format!("べんりなの{ending}"),
                        (true, "では" | "でも") => format!("べんり{ending}"),
                        (
                            true,
                            "の" | "のが" | "のは" | "のも" | "のに" | "ので" | "のと" | "のを"
                            | "のか",
                        ) => {
                            format!("べんりな{ending}")
                        }
                        _ => format!("{base}{ending}"),
                    };
                    let actual = particle_tail::<128>(base, ending, copula).map_or_else(
                        || format!("{base}{ending}"),
                        |result| result.as_str().to_owned(),
                    );
                    assert_eq!(actual, expected, "{base}/{left}-{right} ({context:?})");
                }
            }
        }
    }
}

#[test]
fn plain_adjective_endings_have_matching_inflection_paradigms() {
    for (input_ending, stem) in [("-SY", "し"), ("-SKIU", "")] {
        for (modifier, expected) in [
            ("ntk-*", "く"),
            ("-n*", "くない"),
            ("-t*", "かった"),
            ("-nt*", "くなかった"),
            ("-ntk*", "くて"),
            ("-TKNA", "ければ"),
            ("ntk-t*", "ければ"),
            ("-STA", "かったら"),
            ("-STIU", "かったり"),
            ("ntk-nt*", "くなければ"),
        ] {
            let mut session = Session::new();
            session.set_postfix(true);
            let mut text = String::new();
            apply(&mut text, input(&mut session, input_ending));
            apply(&mut text, input(&mut session, modifier));
            assert_eq!(
                text,
                format!("{stem}{expected}"),
                "{input_ending}/{modifier}"
            );
        }
    }
}

#[test]
fn direct_adjective_inflections_accept_postfix() {
    for (strokes, expected) in [
        (&["-SYt", "-STIU"][..], "しかったり"),
        (&["-SYt", "-n*"], "しかったりはしない"),
        (&["-SYn", "-t*"], "しくなかった"),
        (&["-SYnt", "-STIU"], "しくなかったり"),
        (&["-SYnk", "-ntk*"], "しくなくて"),
        (&["-SKIUnk", "-ntk*"], "くなくて"),
        (&["-SYntk", "SKA-STA*"], "しくてわらう"),
        (&["-SYk", "-n*"], "しくなければ"),
        (&["-SYtk", "-TKNA"], "しかったらば"),
        (&["-SI", "-tk"], "しくも"),
    ] {
        let mut session = Session::new();
        session.set_postfix(true);
        let mut text = String::new();
        for raw in strokes {
            apply(&mut text, input(&mut session, raw));
        }
        assert_eq!(text, expected, "{strokes:?}");
    }
}

// Exercise all left/right thumb combinations with and without the number bar.
// The direct translator supplies the unchanged path and the rewrite descriptor
// supplies the replacement. The Session must emit exactly that result.
#[test]
fn every_ending_pairs_with_every_postfix_stroke() {
    use mejiro_engine::{Context, Request, RuleKind, postfix::advance};

    let mut verbs = Vec::new();
    let mut modifiers = vec!["-TKNA".into(), "-STA".into(), "-STIU".into()];
    let keys = ["", "n", "t", "k", "tk", "nt", "nk", "ntk"];
    for hash in ["", "#"] {
        for left in keys {
            for right in keys {
                modifiers.push(format!("{hash}{left}-{right}*"));
                if hash.is_empty() {
                    modifiers.push(format!("{left}-{right}"));
                }
                for (stem_left, stem_right) in [
                    ("TKA", "NA"),  // 話す
                    ("TKA", "KU"),  // 働く
                    ("YAU", "KNU"), // 泳ぐ
                    ("TA", "NAU"),  // 楽しむ
                    ("U", "TKNU"),  // 浮かぶ
                    ("KA", "TKNU"), // 被る
                    ("A", "U"),     // 洗う
                    ("A", "TNA"),   // 慌てたつ
                    ("SI", "NU"),   // 焼け死ぬ
                    ("AU", "SYA"),  // おっしゃる
                    ("AU", "YU"),   // 落ちゆく
                    ("KU", ""),     // くれる
                    ("TA", "KIA"),  // 助ける
                    ("KA", "SNI"),  // 感じる
                    ("SAU", ""),    // そうする
                    ("K", ""),      // 来る
                    ("I", "K"),     // 行く
                    ("A", "ST"),    // ある
                ] {
                    verbs.push(format!("{hash}{stem_left}{left}-{stem_right}{right}*"));
                }
            }
        }
    }
    let mut starts = verbs;
    // Exercise each explicit adjective ending as well as adjective forms
    // derived by the verb table above.
    for adjective in ["-SY", "-SKIU", "-SI", "-SIU"] {
        starts.extend(keys.map(|thumb| format!("{adjective}{thumb}")));
    }
    starts.extend(
        [
            "-TN", "-TNn", "-TNt", "-TNk", "-TNtk", "-TNnt", "-TNnk", "-TNntk", "-SN", "-SNn",
            "-SNt", "-SNk", "-SNtk", "-SNnt", "-SNnk", "-SNntk", "SK-TN", "SK-SNn",
        ]
        .map(String::from),
    );

    let assert_pair = |prefix: &[&str], modifier: &str, overlay: Option<(&str, &str)>| {
        let mut session = Session::new();
        session.set_postfix(true);
        if let Some((stem, row)) = overlay {
            session
                .set_rule(RuleKind::Verb, "KA-KNA", stem, row, Context::Unknown)
                .unwrap();
        }
        let mut base = String::new();
        let mut pending = None;
        for &stroke in prefix {
            let translation = session.preview(stroke, true).unwrap();
            let update =
                advance(stroke, session.state(), session.rules(), pending.as_ref()).unwrap();
            let event = input(&mut session, stroke);
            if translation.request != Request::Output || !event.output.operations().is_empty() {
                return;
            }
            apply(&mut base, event);
            pending = update.pending;
            if let Some(tail) = pending.as_ref() {
                assert!(
                    base.ends_with(tail.text()),
                    "{prefix:?}: {base} / {}",
                    tail.text()
                );
            }
        }
        let expected = session.preview(modifier, true).unwrap();
        if expected.request != Request::Output {
            return;
        }
        let update = advance(modifier, session.state(), session.rules(), pending.as_ref()).unwrap();
        let event = input(&mut session, modifier);
        if let Some(replacement) = update.replacement {
            let tail = pending.as_ref().expect("a rewrite needs a previous tail");
            let keep = base.len() - tail.text().len() + replacement.common_bytes;
            assert!(base.is_char_boundary(keep), "{prefix:?}/{modifier}");
            let expected = format!("{}{}", &base[..keep], replacement.suffix());
            apply(&mut base, event);
            assert_eq!(base, expected, "{prefix:?}/{modifier}");
        } else if expected.output.operations().is_empty() {
            let expected = format!("{base}{}", expected.output.text.as_str());
            apply(&mut base, event);
            assert_eq!(base, expected, "{prefix:?}/{modifier}");
        }
    };
    for start in &starts {
        for modifier in &modifiers {
            assert_pair(&[start], modifier, None);
        }
    }
    for (stem, row) in [
        ("て", "k-sokuon"),
        ("と", "w-u"),
        ("あい", "sh-sa"),
        ("きん", "zh"),
    ] {
        for hash in ["", "#"] {
            for left in keys {
                for right in keys {
                    let start = format!("{hash}KA{left}-KNA{right}*");
                    for modifier in &modifiers {
                        assert_pair(&[&start], modifier, Some((stem, row)));
                    }
                }
            }
        }
    }
    for adjective in ["-SY", "-SKIU", "-SI", "-SIU"] {
        for first in &modifiers {
            for second in &modifiers {
                assert_pair(&[adjective, first], second, None);
            }
        }
    }
}

#[test]
fn polite_postfix_preserves_each_auxiliary_series() {
    for (strokes, expected) in [
        (&["TKA-NAk*", "-t*"][..], "はなしました"),
        (&["TKAn-NAk*", "-t*"], "はなしていました"),
        (&["TKAt-NA*", "-k*", "-t*"], "はなさせました"),
        (&["TKAk-NAk*", "-t*"], "はなされました"),
        (&["TKAtk-NA*", "-k*", "-t*"], "はなせました"),
        (&["TKAnk-NA*", "-k*", "-t*"], "はなしてしまいました"),
    ] {
        let mut session = Session::new();
        session.set_postfix(true);
        let mut text = String::new();
        for stroke in strokes {
            apply(&mut text, input(&mut session, stroke));
        }
        assert_eq!(text, expected, "{strokes:?}");
    }
}

#[test]
fn derived_predicates_keep_their_own_inflection_paradigms() {
    for (strokes, expected) in [
        (&["tk-*", "-n*"][..], "できない"),
        (&["tk-*", "-tk*"], "できました"),
        (&["tk-*", "-ntk*"], "できて"),
        (&["tk-*", "-TKNA"], "できれば"),
        (&["TKAtk-NA*", "-n*"], "はなせない"),
        (&["TKA-NA*", "tk-*", "-n*"], "はなせない"),
        (&["SAUtk-*", "-n*"], "そうできない"),
        (&["TKAt-NA*", "-n*"], "はなさせない"),
        (&["TKAk-NA*", "-n*"], "はなされない"),
        (&["TKAn-NA*", "-n*"], "はなしていない"),
    ] {
        let mut session = Session::new();
        session.set_postfix(true);
        let mut text = String::new();
        for raw in strokes {
            apply(&mut text, input(&mut session, raw));
        }
        assert_eq!(text, expected, "{strokes:?}");
    }
}

#[test]
fn rewrite_undo_restores_previous_stroke_and_continuity_in_romaji() {
    let mut session = Session::new();
    session.set_postfix(true);
    input(&mut session, "#-*");
    assert_eq!(
        input(&mut session, "TKA-NA*").output.text.as_str(),
        "hanasu"
    );
    let edit = input(&mut session, "AU-*");
    assert_eq!(edit.erase_units, 1);
    assert_eq!(edit.inserted_units, Some(5));
    assert_eq!(edit.output.text.as_str(), "shiteomou");
    let undo = input(&mut session, "-U");
    assert_eq!(undo.kind, EventKind::UndoRewrite);
    assert_eq!(undo.erase_units, 5);
    assert_eq!(undo.output.text.as_str(), "su");
    assert_eq!(input(&mut session, "TNA-S").output.text.as_str(), "shidasu");
}

#[test]
fn literal_enter_and_an_explicit_boundary_interrupt_the_rewrite() {
    for boundary in [Some("KA-"), Some("-n"), None] {
        let mut session = Session::new();
        session.set_postfix(true);
        input(&mut session, "TKA-NA*");
        if let Some(stroke) = boundary {
            input(&mut session, stroke);
        } else {
            session.break_postfix();
        }
        let event = input(&mut session, "AU-*");
        assert_eq!(event.erase_units, 0);
        assert_eq!(event.inserted_units, None);
        assert_eq!(event.output.text.as_str(), "おもう");
    }
}

#[test]
fn automatic_verb_connections_choose_one_continuative_or_te_form() {
    for (strokes, expected) in [
        (&["TKA-NA*", "A-U"][..], "はなしあう"),
        (&["TKA-NA*", "A-U", "-t*"], "はなしあった"),
        (&["TKAntk-NA*", "A-U"], "はなしあう"),
        (&["AU-U", "KAU-SKN*"], "おいこむ"),
        (&["AU-U", "KAU-SKN*", "-t*"], "おいこんだ"),
        (&["YA-ST", "TKA-*"], "やりはじめる"),
        (&["AU-*", "TNA-S"], "おもいだす"),
        (&["SKNAU-T*", "KA-IA*"], "もちかえる"),
        (&["SKNAU-Tntk*", "KA-IA*"], "もってかえる"),
        (&["TKA-NA*", "-SKNI"], "はなしてみる"),
        (&["A-U", "AU-*"], "あうおもう"),
        (&["YA-ST", "TAU-ntk*"], "やるとして"),
    ] {
        let mut session = Session::new();
        session.set_postfix(true);
        let mut text = String::new();
        for stroke in strokes {
            apply(&mut text, input(&mut session, stroke));
        }
        assert_eq!(text, expected, "{strokes:?}");
    }
}

#[test]
fn independent_predicates_preserve_the_preceding_verb() {
    for (stroke, reading) in [
        ("KI-KNA*", "きがする"),
        ("KI-NA*", "きになる"),
        ("NI-SU*", "きにする"),
        ("KI-NI*", "きにいる"),
        ("KI-TU*", "きをつける"),
        ("KAU-TNIA*", "ことができる"),
        ("TAU-NI*", "ことにする"),
        ("KAU-NI*", "ことになる"),
        ("YAU-NI*", "ようにする"),
        ("YAU-*", "ようになる"),
        ("TAU-SA*", "とされる"),
        ("TAU-AU*", "とおもう"),
        ("I-IA*", "といえる"),
        ("KNA-IA*", "とかんがえる"),
        ("NI-I*", "にたいする"),
        ("NI-KA*", "にかんする"),
        ("NI-TA*", "にあたる"),
        ("NI-SKA*", "にかかわる"),
        ("NI-*", "にする"),
        ("SKNA-NI*", "まにあう"),
        ("KIAU-*", "こうする"),
        ("SIAU-*", "そうする"),
        ("TNIAU-*", "どうする"),
        ("#TAU-*", "とする"),
    ] {
        for (preceding, expected) in [("I-K", "いく"), ("I-Kntk", "いって")] {
            let mut session = Session::new();
            session.set_postfix(true);
            assert_eq!(
                input(&mut session, preceding).output.text.as_str(),
                expected
            );
            let event = input(&mut session, stroke);
            assert_eq!(event.erase_units, 0, "{preceding}/{stroke}");
            assert_eq!(event.output.text.as_str(), reading, "{preceding}/{stroke}");
        }
    }
}

#[test]
fn independent_predicates_take_their_own_postfix_endings() {
    for (strokes, expected) in [
        (&["I-K", "KI-KNA*", "-t*"][..], "いくきがした"),
        (&["I-K", "KI-NA*", "-n*"], "いくきにならない"),
        (&["I-K", "KAU-TNIA*", "-n*"], "いくことができない"),
        (&["I-K", "TAU-AU*", "-t*"], "いくとおもった"),
    ] {
        let mut session = Session::new();
        session.set_postfix(true);
        let mut text = String::new();
        for stroke in strokes {
            apply(&mut text, input(&mut session, stroke));
        }
        assert_eq!(text, expected, "{strokes:?}");
    }
}

#[test]
fn lexical_endings_with_restricted_predecessors_do_not_join_indiscriminately() {
    use mejiro_engine::{Context, RuleKind};
    for (first, row, expected) in [("ま", "t", "まちわびる"), ("た", "be", "たべてわびる")]
    {
        let mut session = Session::new();
        session.set_postfix(true);
        session
            .set_rule(RuleKind::Verb, "KA-KNA", first, row, Context::Unknown)
            .unwrap();
        session
            .set_rule(RuleKind::Verb, "KI-KNA", "わ", "bi", Context::Unknown)
            .unwrap();
        let mut text = String::new();
        for stroke in ["KA-KNA*", "KI-KNA*"] {
            apply(&mut text, input(&mut session, stroke));
        }
        assert_eq!(text, expected);
    }
}

#[test]
fn special_keys_do_not_rewrite_inflected_or_adjectival_text() {
    for raw in ["#-t*", "#-k*", "#k-n*", "#n-n*"] {
        for start in ["-SY", "-SKIU", "TKAn-NA*", "TKAnt-NAt*", "#TKAnt-NAn*"] {
            let mut s = Session::new();
            s.set_postfix(true);
            input(&mut s, start);
            let ev = input(&mut s, raw);
            assert_eq!(ev.erase_units, 0);
            assert!(ev.output.text.as_str().is_empty());
            assert!(!ev.output.operations().is_empty());
            assert!(s.acknowledged_postfix().is_none());
        }
    }
}

#[test]
fn contracted_progressive_follows_the_te_form_including_voiced_forms() {
    for (key, tail) in [
        ("", "る"),
        ("n", "ない"),
        ("t", "た"),
        ("k", "ます"),
        ("tk", "ました"),
        ("nt", "なかった"),
        ("nk", "ません"),
        ("ntk", "て"),
    ] {
        for (base, te) in [
            ("TKA-NA*", "はなして"),
            ("YAU-SKN*", "よんで"),
            ("KA-K", "かいて"),
            ("K-", "きて"),
            ("I-K", "いって"),
        ] {
            let modifier = format!("-{key}*");
            let strokes = [base, "-ntk*", modifier.as_str()];
            {
                let mut s = Session::new();
                s.set_postfix(true);
                let mut text = String::new();
                for raw in strokes {
                    apply(&mut text, input(&mut s, raw));
                }
                assert_eq!(text, format!("{te}{tail}"), "{strokes:?}");
            }
        }
    }
    for (strokes, expected) in [
        (&["#TKAn-NA*", "-t*"][..], "はなしていた"),
        (&["YAU-SKN*", "-ntk*", "-k*", "-t*"], "よんでました"),
        (&["TKA-NAt*", "-ntk*", "-n*"], "はなしたりしてない"),
        (&["TKA-NA*", "-STIU", "-ntk*", "-k*"], "はなしたりしてます"),
        (&["YAU-SKNntk*", "-n*"], "よんでない"),
    ] {
        let mut s = Session::new();
        s.set_postfix(true);
        let mut text = String::new();
        for raw in strokes {
            apply(&mut text, input(&mut s, raw));
        }
        assert_eq!(text, expected, "{strokes:?}");
    }
}

#[test]
fn explicit_continuatives_survive_the_next_verb() {
    for (path, expected) in [
        ("TKIntk-K/TUntk-KN/TNIA-*", "ひきつぎできる"),
        ("TKIntk-K/TUntk-KN/TNIA-*/-k*", "ひきつぎできます"),
        ("TKIntk-K/TUntk-KN/TNIA-*/-n*", "ひきつぎできない"),
        (
            "TKIntk-K/TUntk-KN/TNIA-*/-k*/-U/-U/TNIA-*",
            "ひきつぎできる",
        ),
        ("TKIntk-K/TUntk-KN/-*", "ひきつぎする"),
        ("TKIntk-K/TUntk-KN/-k*", "ひきつぎします"),
        ("TKIntk-K/TUntk-KN/tk-*", "ひきつぎできる"),
        ("TKIntk-KNU*/tk-*/-k*", "ひきつぎできます"),
        ("YAUntk-SKN*/KAntk-K", "よみかき"),
        ("KAntk-S/KAntk-STI*/TNIA-*", "かしかりできる"),
        ("AU-/SKNAntk-T/I-TNA*", "おまちいただく"),
        ("AU-/NIAntk-*/-k*", "おねがいします"),
        ("NUntk-KN/ntk-KI*", "ぬぎき"),
        ("SKNAU-T*/KA-IA*", "もちかえる"),
        ("TKI-K/TU-KN/TNIA-*", "ひきついでできる"),
        ("TKA-NA*/-SKNI", "はなしてみる"),
        ("TKA-NA*/-k*", "はなします"),
        ("TKA-NA*/ntk-*/TNIA-*", "はなしできる"),
        ("TKAntk-NA*/A-U/-t*", "はなしあった"),
    ] {
        let mut session = Session::new();
        session.set_postfix(true);
        let mut text = String::new();
        for stroke in path.split('/') {
            apply(&mut text, input(&mut session, stroke));
        }
        assert_eq!(text, expected, "{path}");
    }
}

#[test]
fn explicit_continuatives_do_not_capture_cursor_commands() {
    let mut session = Session::new();
    session.set_postfix(true);
    input(&mut session, "TKIntk-KNU*");
    let event = input(&mut session, "-K");
    assert_eq!(event.erase_units, 0);
    assert_eq!(event.output.operations()[0].key, mejiro_engine::Key::Right);
    assert!(session.acknowledged_postfix().is_none());
}
