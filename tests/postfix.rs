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
        (&["TKAt-NAk*", "-tk*"], "おっしゃいました"),
        (&["#TKAt-NAk*", "-tk*"], "おはなししました"),
        (&["#TKAt-NAntk*"], "おはなしください"),
        (&["TKA-NA*", "nt-t*", "ntk-*", "-n*"], "はなしたくない"),
        (&["TKA-NA*", "#-nt*"], "はなさなくて"),
        (&["TKA-NA*", "#-ntk*"], "はなさないで"),
        (&["TKA-NA*", "#nk-n*", "-t*"], "はなしといた"),
        (&["#TKAnk-NA*", "-k*"], "はなしちゃいます"),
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
        (&["-SYntk", "-t*"], "しくてした"),
        (&["-SY", "-ntk*", "-t*"], "しくてした"),
        (&["n-*", "-t*"], "していた"),
        (&["TKA-NAk*", "-t*"], "はなしました"),
        (&["TKA-NAk*", "ntk-*", "-t*"], "はなしました"),
        (&["TKA-NAk*", "ntk-t*"], "はなしますれば"),
        (&["TKA-NAk*", "#ntk-ntk*"], "はなしませ"),
        (&["TKA-NAnk*", "-ntk*"], "はなしませんで"),
        (&["TKA-NAtk*", "#ntk-t*"], "はなしましたら"),
        (&["TKA-NAk*", "-n*", "-t*"], "はなしませんでした"),
        (&["TKA-NAk*", "-nt*"], "はなしませんでした"),
        (&["TKA-NAnk*", "#ntk-t*"], "はなしませんでしたら"),
        (&["TKA-NAtk*", "-n*"], "はなしましたりはしない"),
        (&["TKA-NAk*", "-ntk*"], "はなしまして"),
        (&["TKA-NAk*", "ntk-ntk*"], "はなしましょう"),
        (&["TKAnk-NA*", "-tk*"], "はなしてしまいました"),
        (&["#TKAnk-NA*", "-tk*"], "はなしちゃいました"),
        (&["TKAk-NA*", "t-t*", "-tk*"], "はなさせられました"),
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
fn copulas_and_explicit_adjective_endings_take_postfix_forms() {
    for (strokes, expected) in [
        (&["-TN", "-t*"][..], "でした"),
        (&["-SN", "-n*"], "じゃない"),
        (&["n-SY", "k-tk"], "しいのなので"),
        (&["SK-TN", "-t*"], "わけでした"),
        (&["-TN", "-n*", "-t*"], "ではありませんでした"),
        (&["-SN", "-t*"], "だった"),
        (&["SK-SN", "-n*", "-t*"], "わけじゃなかった"),
        (&["-SN", "-ntk*"], "で"),
        (&["-SNn", "ntk-*", "-ntk*"], "じゃなくて"),
        (&["-SY", "-t*"], "しかった"),
        (&["-SY", "ntk-*", "-n*", "-t*"], "しくなかった"),
        (&["-SKIU", "-ntk*"], "くて"),
        (&["-SKIU", "ntk-t*"], "ければ"),
        (&["-SKIU", "nt-k*"], "そう"),
        (&["TKAnt-NAt*", "S-U"], "はなしたいそう"),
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
        (&["-SN", "-STA"], "だったら"),
        (&["-SNn", "-STIU"], "じゃなかったり"),
        (&["#TKAnk-NA*", "-STA"], "はなしちゃったら"),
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
fn treatment_and_nominalization_work_directly_and_as_modifiers() {
    for (strokes, expected) in [
        (&["t-IUk*"][..], "おっしゃる"),
        (&["-IU*", "t-k*", "-tk*"], "おっしゃいました"),
        (&["-IU*", "#t-k*", "-t*"], "もうしあげた"),
        (&["TKAt-NAk*"], "おっしゃる"),
        (&["TKA-NA*", "t-k*"], "おっしゃる"),
        (&["TKA-NA*", "t-k*", "-tk*"], "おっしゃいました"),
        (&["TKA-NA*", "NA-ST"], "おはなしになる"),
        (&["YAUt-SKNk*"], "およみになる"),
        (&["TKA-NA*", "#t-k*", "-tk*"], "おはなししました"),
        (&["TKAntk-NA*", "-t*"], "はなした"),
        (&["TKAntk-NA*", "-TKNA"], "はなせば"),
        (&["TKAn-NA*", "t-k*"], "はなしていらっしゃる"),
        (&["TKA-NA*", "#t-ntk*"], "おはなしください"),
        (&["SAUt-k*"], "そうなさる"),
        (&["SAU-*", "t-k*", "-k*"], "そうなさいます"),
        (&["#SAU-k*"], "そういたす"),
        (&["NIt-SUk*"], "おきになさる"),
        (&["NI-SU*", "t-k*", "-k*"], "おきになさいます"),
        (&["KUt-k*"], "くださる"),
        (&["#SKNAUt-k*"], "いただく"),
        (&["#Kt-ntk*"], "おこしください"),
        (&["#t-SKNIk*"], "はいけんする"),
        (&["#TKA-NAk*"], "はなさせていただく"),
        (&["#TKA-NAk*", "-t*"], "はなさせていただいた"),
        (&["AUt-SYAk*"], "おっしゃる"),
        (&["It-SKk", "#-tk*"], "おっしゃいませんでした"),
        (&["#AU-SYAtk*"], "おっしゃいませんでした"),
        (&["TIA-SYAk*"], "てらっしゃいます"),
        (&["KAt-Kntk", "I-TNA*", "-k*"], "かかせていただきます"),
        (&["#KA-Kk", "-k*"], "かかせていただきます"),
        (&["#KA-Kk", "-n*"], "かかせていただかない"),
        (&["KA-Kk"], "かきます"),
        (&["t-SKIk"], "いらっしゃる"),
        (&["t-SKNIk"], "ごらんになる"),
        (&["t-KIk"], "おめしになる"),
        (&["It-STk"], ""), // 要る
        (&["#I-STk"], ""),
        (&["#KUt-ntk*"], "ください"),
        (&["#KIt-TUntk*"], "おきをつけください"),
        (&["#At-KAUk*"], "あこがれさせていただく"),
        (&["#t-KIk"], "きさせていただく"),
        (&["#t-KIntk"], "きてください"),
        (&["TIAt-KNIAk*"], "おそだてあげになる"),
        (&["#TKAk-NA*"], "はなし"),
    ] {
        let mut session = Session::new();
        session.set_postfix(true);
        let mut text = String::new();
        for raw in strokes {
            apply(&mut text, input(&mut session, raw));
        }
        assert_eq!(text, expected, "{strokes:?}");
    }
    let analysis =
        mejiro_engine::ime::analyze("#TKAk-NA*", Default::default(), true, &Default::default())
            .unwrap();
    assert_eq!(
        analysis.segments()[0].kind,
        mejiro_engine::ime::SegmentKind::GeneralAbbreviation
    );
    assert_eq!(analysis.segments()[0].context, mejiro_engine::Context::Noun);
}

#[test]
fn lexical_treatments_extend_beyond_the_first_choice_and_keep_copula_state() {
    for (strokes, expected) in [
        (&["t-KIk*"][..], "おめしになる"),
        (&["Kt-k*"], "いらっしゃる"),
        (&["K-*", "t-k*"], "いらっしゃる"),
        (&["#KIt-Kk*"], "うかがう"),
        (&["t-NIAk*"], "おやすみになる"),
        (&["SI-ST*", "n-*", "t-k*"], "ごぞんじだ"),
        (&["SI-ST*", "n-*", "t-k*", "-k*"], "ごぞんじです"),
        (&["SI-ST*", "n-*", "#t-k*", "-k*"], "ぞんじあげています"),
        (&["K-STI*", "#t-k*", "-t*"], "はいしゃくした"),
        (&["-NI", "t-k*", "-k*"], "にられます"),
        (&["Y-*", "t-k*", "-k*"], "あいされます"),
        (&["TKNI-*", "t-k*"], "びっくりなさる"),
        (&["#TKAt-NAnk*", "t-k*", "-tk*"], "はなしてくださいました"),
        (&["#YAUt-KNUnt*", "#t-k*", "-t*"], "およいでいただいた"),
        (&["TKAt-NAn*", "#t-k*", "-t*"], "はなしてさしあげた"),
    ] {
        let mut session = Session::new();
        session.set_postfix(true);
        let mut text = String::new();
        for raw in strokes {
            apply(&mut text, input(&mut session, raw));
        }
        assert_eq!(text, expected, "{strokes:?}");
    }
    let rules = mejiro_engine::RuleStore::new();
    let initial = mejiro_engine::postfix::advance("K-*", Default::default(), &rules, None).unwrap();
    let update = mejiro_engine::postfix::advance(
        "t-k*",
        Default::default(),
        &rules,
        initial.pending.as_ref(),
    )
    .unwrap();
    let lookup = update.honorific.unwrap();
    assert_eq!(lookup.source_reading(), "くる");
    assert_eq!(lookup.candidates(None).count(), 5);
    assert_eq!(
        lookup.candidates(None).next().unwrap().reading,
        "いらっしゃる"
    );
}

#[test]
fn derived_endings_apply_the_correct_rules_to_each_base() {
    for (strokes, expected) in [
        (&["ntk-SKNInk*"][..], "みりゃ"),
        (&["-SKNI*", "ntk-nk*"], "みりゃ"),
        (&["TKAntk-NAnk*"], "はなしゃ"),
        (&["#TKAk-NAn*"], "はなしたさ"),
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
fn new_verb_derivations_keep_their_own_conjugation() {
    for (strokes, expected) in [
        (&["#TKAn-NAnk*", "-t*"][..], "はなしてった"),
        (&["TKAn-NAnt*", "-n*"], "はなしてこない"),
        (&["TKAt-NAnt*", "-t*"], "はなしていただいた"),
        (&["#TKAt-NAnt*", "-t*"], "はなしてもらった"),
        (&["TKAnt-NAtk*", "-n*"], "はなしすぎない"),
        (&["#TKAnt-NAn*", "-TKNA"], "はなしづらければ"),
        (&["TKAt-NAt*", "-tk*"], "はなさせられました"),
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
        (&["-SN", "tk-"][..], "だで"),
        (&["-SN", "-t"], "だは"),
        (&["-SN", "k-tk"], "なので"),
        (&["-SN", "#k-tk"], "なので、"),
        (&["-SNn", "k-k"], "じゃないのが"),
        (&["-SNn", "k-tk"], "じゃないので"),
        (&["-SNn", "k-ntk"], "じゃないのを"),
        (&["-SNnt", "#k-k"], "じゃなかったのが、"),
        (&["#TKAnt-NAn*", "k-k"], "はなしづらいのが"),
        (&["TKAnt-NAtk*", "k-tk"], "はなしすぎるので"),
        (&["TKAn-NAntk*", "k-k"], "はなしていらっしゃるのが"),
        (&["TKAnk-NAntk*", "k-tk"], "はなしちまうので"),
        (&["-TNt", "k-tk"], "でしたので"),
        (&["TKA-NAntk*", "-t"], "はなしては"),
        (&["TKA-NAntk*", "-tk"], "はなしても"),
        (&["-SN", "k-k"], "なのが"),
        (&["-SN", "#k-k"], "なのが、"),
        (&["-SN", "k-", "-k"], "なのが"),
        (&["-SN", "k-", "tk-"], "なので"),
        (&["-SN", "k-nt"], "なのに"),
        (&["-SN", "k-", "nt-"], "なのと"),
        (&["-SN", "k-nk"], "なのか"),
        (&["-SN", "tk-t"], "では"),
        (&["-SN", "tk-tk"], "でも"),
        (&["-SN", "-k"], "だが"),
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
        (&["TKA-NAt*", "-t*"], "はなしたりした"),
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
        (&["-SN"][..], "な"),
        (&["-SNt"], "だった"),
        (&["-SNn"], "じゃない"),
        (&["-SNnt"], "じゃなかった"),
        (&["-TN"], "です"),
        (&["-TNt"], "でした"),
        (&["-SY"], "しい"),
        (&["-SKIU"], "い"),
        (&["TKA-NA*"], "はなす"),
        (&["TKA-NAt*"], "はなした"),
        (&["TKA-NAn*"], "はなさない"),
        (&["#TKAnt-NA*"], "はなしがたい"),
        (&["#TKAnt-NAn*"], "はなしづらい"),
        (&["TKAnt-NAtk*"], "はなしすぎる"),
        (&["TKAtk-NAt*"], "はなしかねる"),
        (&["TKAn-NAntk*"], "はなしていらっしゃる"),
        (&["#TKAn-NAntk*"], "はなしてらっしゃる"),
        (&["TKAnk-NAntk*"], "はなしちまう"),
        (&["TKA-NA*", "nt-t*", "-n*"], "はなしたくない"),
    ] {
        for (strokes, ending) in [
            (&["k-k"][..], "のが"),
            (&["k-t"], "のは"),
            (&["k-", "-tk"], "のも"),
            (&["k-nt"], "のに"),
            (&["k-tk"], "ので"),
            (&["k-", "nt-"], "のと"),
            (&["k-ntk"], "のを"),
            (&["k-nk"], "のか"),
        ] {
            let mut session = Session::new();
            session.set_postfix(true);
            let mut text = String::new();
            for raw in prefix.iter().chain(strokes).copied() {
                apply(&mut text, input(&mut session, raw));
            }
            assert_eq!(
                text,
                format!("{attributive}{ending}"),
                "{prefix:?}/{strokes:?}"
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
fn explicit_adjective_endings_have_matching_inflection_paradigms() {
    for (input_ending, stem) in [("-SY", "し"), ("-SKIU", ""), ("-SI", "し"), ("-SIU", "し")] {
        for (modifier, expected) in [
            ("ntk-*", "く"),
            ("-n*", "くない"),
            ("-t*", "かった"),
            ("-nt*", "くなかった"),
            ("-ntk*", "くて"),
            ("#-nt*", "くなくて"),
            ("#-ntk*", "くないで"),
            ("-TKNA", "ければ"),
            ("ntk-t*", "ければ"),
            ("-STA", "かったら"),
            ("#ntk-t*", "かったら"),
            ("-STIU", "かったり"),
            ("ntk-nt*", "くなければ"),
            ("#ntk-nt*", "くなきゃ"),
            ("#ntk-nk*", "くなけりゃ"),
            ("nt-k*", "そう"),
            ("#nt-k*", "げ"),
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
            "-SNt", "-SNk", "-SNtk", "-SNnt", "-SNnk", "-SNntk", "SK-TN", "SK-SN",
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
        (&["#TKAn-NAk*", "-t*"], "はなしてました"),
        (&["TKAt-NA*", "-k*", "-t*"], "はなさせました"),
        (&["TKAk-NAk*", "-t*"], "はなされました"),
        (&["TKAtk-NA*", "-k*", "-t*"], "はなせました"),
        (&["TKAnk-NA*", "-k*", "-t*"], "はなしてしまいました"),
        (&["#TKAnk-NA*", "-k*", "-t*"], "はなしちゃいました"),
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
        (&["#TKAtk-NAn*", "-n*"], "はなしえない"),
        (&["#TKAtk-NAn*", "-TKNA"], "はなしえれば"),
        (&["TKAn-NA*", "-n*"], "はなしていない"),
        (&["#TKAn-NA*", "-t*"], "はなしてた"),
        (&["#TKAnk-NAn*", "-t*"], "はなしといた"),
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
    for raw in ["#-t*", "#-k*", "#n-n*", "#k-n*"] {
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
