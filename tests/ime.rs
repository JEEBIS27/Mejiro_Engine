use mejiro_engine::{
    ime::{SegmentKind, VerbClass, analyze},
    *,
};

#[test]
fn ba_and_naraba_preserve_explicit_sound_and_verb_routes() {
    use SegmentKind::*;

    let rules = RuleStore::default();
    for (raw, reading, kind) in [
        ("-TKNA", "ば", FixedKana),
        ("N-TKN", "ならば", GeneralAbbreviation),
        ("NA-TKNA", "なば", Sound),
        ("NA-TKNA*", "どなりとばす", Verb),
    ] {
        let analysis = analyze(raw, State::default(), true, &rules).unwrap();
        assert_eq!(analysis.canonical_text.as_str(), reading, "{raw}");
        assert_eq!(analysis.segments()[0].kind, kind, "{raw}");
    }
}

#[cfg(feature = "reverse")]
#[test]
fn reverse_finds_ba_and_naraba_strokes() {
    use mejiro_engine::reverse::{Kind, lookup};

    let rules = RuleStore::default();
    for (reading, raw) in [("ば", "-TKNA"), ("ならば", "N-TKN")] {
        let results = lookup(reading, &[], &rules).unwrap();
        let candidate = results
            .all
            .iter()
            .find(|candidate| candidate.strokes == raw)
            .unwrap_or_else(|| panic!("{reading}: {:?}", results.all));
        assert_eq!(candidate.stroke_count, 1);
        assert_eq!(candidate.segments[0].kind, Kind::General);
    }
}

#[test]
fn four_ambiguous_sentences_keep_explicit_information() {
    for (first, verb, particle, class) in [
        ("KYI-TKA", "I-Kt", false, VerbClass::Iku),
        ("KYI-t", "I-Kt", true, VerbClass::Iku),
        ("KYI-TKA", "I-SKt", false, VerbClass::GodanW),
        ("KYI-t", "I-SKt", true, VerbClass::GodanW),
    ] {
        let mut state = State::default();
        let mut reading = String::new();
        let mut particles = Vec::new();
        let mut classes = Vec::new();
        for raw in [first, "I-SYA", "t-", verb] {
            let a = analyze(raw, state, true, &RuleStore::new()).unwrap();
            for s in a.segments() {
                if s.kind == SegmentKind::Particle {
                    particles.push(a.canonical_text.as_str()[s.start..s.end].to_owned());
                }
                if let Some(v) = s.verb {
                    classes.push(v.class.unwrap());
                    assert_eq!(v.stem_bytes, Some(3));
                }
            }
            reading.push_str(a.canonical_text.as_str());
            state = a.translation.next;
        }
        assert_eq!(reading, "きょうはいしゃにいった");
        assert_eq!(
            particles,
            if particle {
                vec!["は", "に"]
            } else {
                vec!["に"]
            }
        );
        assert_eq!(classes, vec![class]);
    }
}

#[test]
fn demonstrative_verb_shortcuts_are_fixed_kana_in_both_and_one_hand_modes() {
    let rules = RuleStore::new();
    for (keys, particle, expected) in [
        ("SAU", "", "そうする"),
        ("SAU", "ntk", "そして"),
        ("SAU", "t", "そうした"),
        ("SAU", "n", "そうしない"),
        ("TNAU", "", "どうする"),
        ("TNAU", "ntk", "どうして"),
        ("TNAU", "t", "どうした"),
    ] {
        for (input_mode, stroke) in [
            (InputMode::Both, format!("{keys}-{particle}*")),
            (InputMode::Left, format!("#{keys}{particle}-")),
            (InputMode::Right, format!("-{keys}{particle}*")),
        ] {
            let mut state = State::default();
            state.input_mode = input_mode;
            let analysis = analyze(&stroke, state, true, &rules).unwrap();
            assert_eq!(
                analysis.translation.output.text.as_str(),
                expected,
                "{stroke}"
            );
            assert_eq!(analysis.canonical_text.as_str(), expected, "{stroke}");
            let [segment] = analysis.segments() else {
                panic!("{stroke}: {:?}", analysis.segments());
            };
            assert_eq!(segment.kind, SegmentKind::FixedKana, "{stroke}");
            assert_eq!(
                (segment.start, segment.end),
                (0, expected.len()),
                "{stroke}"
            );
        }
    }
}

#[test]
fn demonstrative_suru_generated_by_iau_is_fixed_kana() {
    let rules = RuleStore::new();
    for (stroke, reading, kind) in [
        ("KIAU-*", "こうする", SegmentKind::FixedKana),
        ("KIAU-t*", "こうした", SegmentKind::FixedKana),
        ("SIAU-*", "そうする", SegmentKind::FixedKana),
        ("SIAU-ntk*", "そうして", SegmentKind::FixedKana),
        ("TNIAU-*", "どうする", SegmentKind::FixedKana),
        ("TNIAU-ntk*", "どうして", SegmentKind::FixedKana),
        ("TNIAUn-*", "どうしている", SegmentKind::FixedKana),
        (
            "TNIAU-KAU*",
            "どうしたこと",
            SegmentKind::GeneralAbbreviation,
        ),
        ("TAU-SU*", "とする", SegmentKind::Verb),
    ] {
        let analysis = analyze(stroke, State::default(), true, &rules).unwrap();
        assert_eq!(analysis.canonical_text.as_str(), reading, "{stroke}");
        let [segment] = analysis.segments() else {
            panic!("{stroke}: {:?}", analysis.segments());
        };
        assert_eq!(segment.kind, kind, "{stroke}");
    }
}

#[test]
fn observed_translation_preserves_existing_outputs_states_and_requests() {
    let rules = RuleStore::new();
    for input_mode in [InputMode::Both, InputMode::Left, InputMode::Right] {
        for mode in [Mode::Kana, Mode::Romaji, Mode::Jis] {
            for raw in [
                "KA",
                "KYI-t",
                "I-SKt",
                "K-",
                "KAU-",
                "k-k",
                "n-*",
                "#",
                "-U",
                "#-n",
                "#STKNYIAUntk-",
                "-STKNYIAUntk*",
                "KAUntk*",
                "-KAUntk*",
                "#KAUntk-",
                "TNt*",
                "-TNt*",
                "#TNt-",
            ] {
                let mut state = State::default();
                state.input_mode = input_mode;
                state.mode = mode;
                let ordinary = translate_with_rules(raw, state, true, &rules);
                let observed = analyze(raw, state, true, &rules);
                match (ordinary, observed) {
                    (Ok(t), Ok(a)) => {
                        assert_eq!(t.next, a.translation.next, "{raw} {mode:?} {input_mode:?}");
                        assert_eq!(t.request, a.translation.request);
                        assert_eq!(t.output, a.translation.output);
                        assert_eq!(t.dynamic_particle, a.translation.dynamic_particle);
                    }
                    (Err(e), Err(f)) => assert_eq!(e, f),
                    (a, b) => panic!("{raw} {mode:?} {input_mode:?}: {a:?} vs {b:?}"),
                }
            }
        }
    }
}

#[test]
fn canonical_reading_is_independent_of_output_encoding() {
    for mode in [Mode::Kana, Mode::Romaji, Mode::Jis] {
        let a = analyze(
            "I-Kt",
            {
                let mut state = State::default();
                state.mode = mode;
                state
            },
            true,
            &RuleStore::new(),
        )
        .unwrap();
        assert_eq!(a.canonical_text.as_str(), "いった");
        assert_eq!(a.segments()[0].verb.unwrap().class, Some(VerbClass::Iku));
    }
}

#[test]
fn grammar_branch_matrix_preserves_translation() {
    let rules = RuleStore::new();
    for mode in [InputMode::Both, InputMode::Left, InputMode::Right] {
        for consonant in ["", "K", "S", "ST", "TK", "TN", "SK", "STN"] {
            for vowel in ["", "A", "I", "IA", "U", "YI", "IU"] {
                for particle in ["", "n", "t", "k", "nt", "nk", "tk", "ntk"] {
                    for star in ["", "*"] {
                        let raw = match mode {
                            InputMode::Both => format!("I-{consonant}{vowel}{particle}{star}"),
                            InputMode::Left if star == "*" => {
                                format!("#{consonant}{vowel}{particle}-")
                            }
                            InputMode::Left => format!("{consonant}{vowel}{particle}"),
                            InputMode::Right => format!("-{consonant}{vowel}{particle}{star}"),
                        };
                        let mut state = State::default();
                        state.input_mode = mode;
                        let t = translate_with_rules(&raw, state, true, &rules);
                        let a = analyze(&raw, state, true, &rules);
                        match (t, a) {
                            (Ok(t), Ok(a)) => {
                                assert_eq!(t.output, a.translation.output);
                                assert_eq!(t.next, a.translation.next);
                            }
                            (Err(t), Err(a)) => assert_eq!(t, a),
                            (t, a) => panic!("{mode:?} {raw}: {t:?} vs {a:?}"),
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn explanatory_verbs_join_every_polite_copula_form() {
    use SegmentKind::{Copula, Particle, Verb};
    use mejiro_engine::ime::VerbClass::{Kuru, Suru};

    let rules = RuleStore::default();
    for (left, lemma, link, class) in [
        ("K", "くる", "の", Kuru),
        ("Kn", "くる", "ん", Kuru),
        ("S", "する", "の", Suru),
        ("Sn", "する", "ん", Suru),
    ] {
        for (right, ending) in [
            ("TN", "です"),
            ("TNt", "でした"),
            ("TNk", "でしょう"),
            ("TNn", "ですね"),
            ("TNnk", "ですが、"),
            ("TNnt", "です。"),
            ("TNtk", "ですか?"),
            ("TNntk", "でして、"),
        ] {
            let stroke = format!("{left}-{right}");
            let analysis = analyze(&stroke, State::default(), true, &rules).unwrap();
            let text = analysis.canonical_text.as_str();
            let spans = analysis.segments();
            let segments: Vec<_> = spans
                .iter()
                .map(|span| (&text[span.start..span.end], span.kind))
                .collect();
            assert_eq!(
                segments,
                [(lemma, Verb), (link, Particle), (ending, Copula)],
                "{stroke}"
            );
            assert_eq!(spans[0].verb.unwrap().class, Some(class), "{stroke}");
        }
    }
}

#[test]
fn abbreviation_predicates_keep_lexical_and_grammar_spans_separate() {
    use SegmentKind::*;

    let rules = RuleStore::default();
    for (raw, expected) in [
        (
            "SK-TN",
            &[("わけ", GeneralAbbreviation), ("です", Copula)][..],
        ),
        (
            "T-TNt",
            &[("ため", GeneralAbbreviation), ("でした", Copula)],
        ),
        ("T-TNA", &[("ただ", GeneralAbbreviation)]),
        ("N-TN", &[("なん", GeneralAbbreviation), ("です", Copula)]),
        ("Nn-TN", &[("なん", Particle), ("です", Copula)]),
        ("NAn-TN", &[("なん", Sound), ("です", Copula)]),
        ("n-TN", &[("ん", Particle), ("です", Copula)]),
        (
            "TNt-TN",
            &[("っていう", Particle), ("から", Particle), ("です", Copula)],
        ),
        (
            "TNk-SN",
            &[("いう", Particle), ("から", Particle), ("だ", Copula)],
        ),
        ("-SN", &[("だ", Copula)]),
        ("-SNt", &[("だった", Copula)]),
        ("-SNk", &[("だろう", Copula)]),
        ("-SNtk", &[("だっけ？", Copula)]),
        ("-SNn", &[("じゃない", Copula)]),
        ("-SNnt", &[("じゃなかった", Copula)]),
        ("-SNnk", &[("じゃなく", Copula)]),
        ("-SNntk", &[("じゃね？", Copula)]),
        (
            "SK-SNnt",
            &[("わけ", GeneralAbbreviation), ("じゃなかった", Copula)],
        ),
        (
            "SK-SNnk",
            &[("わけ", GeneralAbbreviation), ("じゃなく", Copula)],
        ),
        (
            "SNnt-TN",
            &[
                ("って", Particle),
                ("かんじ", GeneralAbbreviation),
                ("なん", Particle),
                ("です", Copula),
            ],
        ),
        (
            "SKnk-SNntk",
            &[
                ("いう", Particle),
                ("わけ", GeneralAbbreviation),
                ("なん", Particle),
                ("じゃね？", Copula),
            ],
        ),
    ] {
        let analysis = analyze(raw, State::default(), true, &rules).unwrap();
        let text = analysis.canonical_text.as_str();
        let actual: Vec<_> = analysis
            .segments()
            .iter()
            .map(|span| (&text[span.start..span.end], span.kind))
            .collect();
        assert_eq!(actual, expected, "{raw}");
    }
}

#[test]
fn new_abbreviations_preserve_explicit_sound_and_verb_routes() {
    use SegmentKind::*;

    let rules = RuleStore::default();
    for (raw, reading, kind) in [
        ("K-STY", "くらい", GeneralAbbreviation),
        ("KU-STY", "くらい", Sound),
        ("KN-STY", "ぐらい", GeneralAbbreviation),
        ("S-K", "しか", GeneralAbbreviation),
        ("S-K*", "さく", Verb),
        ("SA-K", "さく", Verb),
        ("S-KI", "さき", GeneralAbbreviation),
        ("S-ST", "すら", GeneralAbbreviation),
        ("SA-STt", "さった", Verb),
        ("K-SNI", "かんじ", GeneralAbbreviation),
        ("KAn-SNI", "かんじ", Sound),
        ("N-ST", "なら", GeneralAbbreviation),
        ("N-ST*", "なる", Verb),
        ("NA-ST", "なる", Verb),
        ("NA-STt", "なった", Verb),
        ("NA-STA", "なら", Sound),
        ("N-STA", "ながら", GeneralAbbreviation),
        ("T-TKN", "たとえば", GeneralAbbreviation),
        ("T-TKNI", "たび", GeneralAbbreviation),
        ("Tt-TKNt", "たとえばには", GeneralAbbreviation),
        ("Y-ST", "より", GeneralAbbreviation),
        ("YAU-ST", "よる", Verb),
        ("SK-TA", "あたり", GeneralAbbreviation),
        ("A-ST", "ある", Verb),
        ("ST-IU", "っていう", GeneralAbbreviation),
        ("ST-TI*", "ってきもち", GeneralAbbreviation),
        ("STA-TI*", "らちる", Verb),
        ("STIU-STN*", "るいする", Verb),
        ("-KI*", "きる", Verb),
        ("SK-KI*", "あのとき", GeneralAbbreviation),
        ("STN-KI*", "とき", GeneralAbbreviation),
        ("-SKNI*", "みる", Verb),
        ("-SKNIU", "み", FixedKana),
        ("-SKNI", "みる", Verb),
        ("-SKNIAU", "め", FixedKana),
        ("-SKNIA", "める", Verb),
        ("-SKNIA*", "める", Verb),
        ("-SKNIt*", "みた", Verb),
        ("-SKNIt", "みた", Verb),
        ("-It", "いた", Verb),
        ("-NIAt", "ねた", Verb),
        ("-NIAt*", "ねた", Verb),
        ("-KI", "きる", Verb),
        ("-SY", "しい", FixedKana),
        ("-SI", "しく", FixedKana),
        ("-SIU", "しく", FixedKana),
        ("-SI*", "しる", Verb),
        ("-SKIU", "い", FixedKana),
        ("-SKI", "いる", Verb),
        ("-SKI*", "いる", Verb),
        ("SKI-", "うぃ", Sound),
        ("SYt-", "しい", Sound),
        ("-NIAU", "ね", FixedKana),
        ("-NIA", "ねる", Verb),
        ("-NYIA", "〈", CommandLiteral),
        ("-NA", "「", CommandLiteral),
        ("-NAU", "な", FixedKana),
        ("STN-NAU*", "の", GeneralAbbreviation),
        ("-STA", "ら", FixedKana),
        ("-SA", "さ", FixedKana),
        ("-YAU", "よ", FixedKana),
        ("-STIU", "り", FixedKana),
        ("-STI", "りる", Verb),
        ("-STI*", "りる", Verb),
        ("KA-STI*", "かりる", Verb),
        ("TA-STI*", "たりる", Verb),
        ("-NIA*", "ねる", Verb),
        ("-YAU*", "よる", Verb),
    ] {
        let analysis = analyze(raw, State::default(), true, &rules).unwrap();
        assert_eq!(analysis.canonical_text.as_str(), reading, "{raw}");
        assert_eq!(analysis.segments()[0].kind, kind, "{raw}");
    }
}

#[test]
fn fixed_endings_take_particles_and_nominalized_copulas() {
    use SegmentKind::*;

    let rules = RuleStore::default();
    for (raw, expected) in [
        (
            "k-SYt",
            [("しい", FixedKana), ("のは", Particle)].as_slice(),
        ),
        ("k-SY", &[("しい", FixedKana), ("の", Particle)]),
        ("k-SKIUt", &[("い", FixedKana), ("のは", Particle)]),
        ("k-SKIUk", &[("い", FixedKana), ("のが", Particle)]),
        ("#k-SYt", &[("しい", FixedKana), ("のは、", Particle)]),
        ("-NIAUnt", &[("ね", FixedKana), ("。", Particle)]),
        ("ntk-SIU", &[("しく", FixedKana), ("な", Particle)]),
        ("k-SItk", &[("しく", FixedKana), ("ので", Particle)]),
        ("k-SIUtk", &[("しく", FixedKana), ("ので", Particle)]),
        ("-STIUt", &[("り", FixedKana), ("は", Particle)]),
        (
            "n-SY",
            &[("しい", FixedKana), ("の", Particle), ("だ", Copula)],
        ),
        (
            "n-SYn",
            &[("しい", FixedKana), ("の", Particle), ("だった", Copula)],
        ),
        (
            "n-SKNIAU",
            &[("め", FixedKana), ("の", Particle), ("だ", Copula)],
        ),
    ] {
        let analysis = analyze(raw, State::default(), true, &rules).unwrap();
        assert!(analysis.translation.output.operations().is_empty(), "{raw}");
        let text = analysis.canonical_text.as_str();
        let actual: Vec<_> = analysis
            .segments()
            .iter()
            .map(|span| (&text[span.start..span.end], span.kind))
            .collect();
        assert_eq!(actual, expected, "{raw}");
    }
}

#[test]
fn unassigned_right_hand_chords_stay_empty() {
    for raw in ["-KAU", "-SKNYI", "-NYIAU"] {
        let a = analyze(raw, State::default(), true, &RuleStore::default()).unwrap();
        assert!(a.canonical_text.as_str().is_empty(), "{raw}");
        assert!(a.segments().is_empty(), "{raw}");
    }
}

#[test]
fn honorific_analysis_keeps_distinct_outputs_and_filters_source_senses() {
    use mejiro_engine::{RuleStore, State, ime::VerbClass};

    let rules = RuleStore::default();
    let analysis = mejiro_engine::ime::analyze("Kt-k*", State::default(), true, &rules).unwrap();
    let lookup = analysis.honorific_lookup().unwrap();
    assert_eq!(lookup.source_reading(), "くる");
    assert_eq!(lookup.source_class, Some(VerbClass::Kuru));
    assert_eq!(
        lookup
            .candidates(Some("来る"))
            .map(|entry| entry.surface)
            .collect::<Vec<_>>(),
        [
            "いらっしゃる",
            "お越しになる",
            "お見えになる",
            "おいでになる",
            "おいでなさる"
        ],
    );
    assert_eq!(lookup.candidates(Some("繰る")).count(), 0);
    assert_eq!(
        analysis.canonical_text.as_str(),
        lookup.candidates(None).next().unwrap().reading
    );

    let hearing = mejiro_engine::ime::analyze("#KIt-Kk*", State::default(), true, &rules).unwrap();
    let lookup = hearing.honorific_lookup().unwrap();
    assert_eq!(hearing.canonical_text.as_str(), "うかがう");
    assert_eq!(
        lookup
            .candidates(None)
            .map(|entry| entry.surface)
            .collect::<Vec<_>>(),
        ["伺う", "拝聴する", "承る"],
    );
    assert_eq!(lookup.candidates(Some("効く")).count(), 0);
    assert_eq!(
        lookup
            .candidates(Some("聴く"))
            .map(|entry| entry.surface)
            .collect::<Vec<_>>(),
        ["拝聴する"],
    );
    assert!(
        lookup
            .treatment
            .apply_for_source::<128>("きく", "きき", Some(VerbClass::GodanK), Some("効く"))
            .is_none()
    );

    let leaving = mejiro_engine::ime::analyze("t-TNIAk*", State::default(), true, &rules).unwrap();
    assert_eq!(leaving.canonical_text.as_str(), "おでになる");

    let seated = mejiro_engine::conjugation::HonorificLookup::new(
        mejiro_engine::conjugation::Honorific::Respectful,
        "すわる",
        Some(VerbClass::GodanR),
    )
    .unwrap();
    assert_eq!(
        seated.candidates(Some("座る")).next().unwrap().surface,
        "お掛けになる"
    );

    let driving = mejiro_engine::conjugation::Honorific::Respectful
        .apply_for_source::<128>(
            "うんてんする",
            "うんてんし",
            Some(VerbClass::Suru),
            Some("運転する"),
        )
        .unwrap();
    assert_eq!(driving.0.as_str(), "うんてんなさる");
    let mut registered = RuleStore::default();
    registered
        .set(
            mejiro_engine::RuleKind::Verb,
            "KA-KNA",
            "た",
            "be",
            mejiro_engine::Context::Unknown,
        )
        .unwrap();
    let eating =
        mejiro_engine::ime::analyze("KAt-KNAk*", State::default(), true, &registered).unwrap();
    assert_eq!(eating.canonical_text.as_str(), "めしあがる");
    assert_eq!(
        eating.honorific_lookup().unwrap().source_class,
        Some(VerbClass::IchidanLower)
    );
    let lookup = eating.honorific_lookup().unwrap();
    assert_eq!(
        lookup
            .candidates(Some("食べる"))
            .map(|entry| entry.surface)
            .collect::<Vec<_>>(),
        ["召し上がる", "お召し上がりになる", "召す"]
    );
    assert_eq!(lookup.candidates(Some("飲む")).count(), 0);

    use mejiro_engine::conjugation::{Honorific, HonorificLookup};
    for (lemma, stem, written, expected) in [
        ("にる", "に", "煮る", Some("にられる")),
        ("にる", "に", "烹る", Some("にられる")),
        ("にる", "に", "にる", Some("にられる")),
        ("にる", "に", "似る", None),
        ("いる", "い", "射る", Some("いられる")),
        ("いる", "い", "居る", Some("いらっしゃる")),
        ("みる", "み", "診る", Some("みられる")),
    ] {
        let actual = Honorific::Respectful.apply_for_source::<128>(
            lemma,
            stem,
            Some(VerbClass::IchidanUpper),
            Some(written),
        );
        assert_eq!(
            actual.as_ref().map(|(reading, _)| reading.as_str()),
            expected,
            "{written}"
        );
    }
    for (lemma, stem, class, written, expected) in [
        ("あく", "あき", VerbClass::GodanK, "空く", None),
        ("あける", "あけ", VerbClass::IchidanLower, "明ける", None),
        (
            "あける",
            "あけ",
            VerbClass::IchidanLower,
            "開ける",
            Some("おあけになる"),
        ),
        ("さける", "さけ", VerbClass::IchidanLower, "裂ける", None),
        (
            "さける",
            "さけ",
            VerbClass::IchidanLower,
            "避ける",
            Some("おさけになる"),
        ),
        ("つく", "つき", VerbClass::GodanK, "点く", None),
        ("いる", "いり", VerbClass::GodanR, "要る", None),
        (
            "いる",
            "いり",
            VerbClass::GodanR,
            "炒る",
            Some("おいりになる"),
        ),
        (
            "つく",
            "つき",
            VerbClass::GodanK,
            "着く",
            Some("おつきになる"),
        ),
    ] {
        let actual =
            Honorific::Respectful.apply_for_source::<128>(lemma, stem, Some(class), Some(written));
        assert_eq!(
            actual.as_ref().map(|(reading, _)| reading.as_str()),
            expected,
            "{written}"
        );
    }
    let going = HonorificLookup::new(Honorific::Respectful, "いく", Some(VerbClass::Iku)).unwrap();
    assert_eq!(
        going.candidates(None).next().unwrap().surface,
        "いらっしゃる"
    );
    assert_eq!(
        going
            .candidates(Some("逝く"))
            .map(|entry| entry.surface)
            .collect::<Vec<_>>(),
        ["お亡くなりになる"]
    );
    let liking = mejiro_engine::ime::analyze("KIt-NIk*", State::default(), true, &rules).unwrap();
    assert_eq!(liking.canonical_text.as_str(), "おきにめす");
    let buying =
        HonorificLookup::new(Honorific::Respectful, "かう", Some(VerbClass::GodanW)).unwrap();
    assert_eq!(
        buying.candidates(None).next().unwrap().surface,
        "お買い求めになる"
    );
    assert_eq!(buying.candidates(Some("飼う")).count(), 0);
    let living =
        HonorificLookup::new(Honorific::Respectful, "すむ", Some(VerbClass::GodanM)).unwrap();
    assert_eq!(
        living.candidates(Some("住む")).next().unwrap().surface,
        "お住まいになる"
    );
    assert_eq!(living.candidates(Some("済む")).count(), 0);
    let care = Honorific::Respectful
        .apply_for_source::<128>(
            "せわする",
            "せわし",
            Some(VerbClass::Suru),
            Some("世話する"),
        )
        .unwrap();
    assert_eq!(care.0.as_str(), "おせわなさる");
    for (surface, expected) in [("気がする", None), ("帰臥する", Some("きがされる"))] {
        let actual = Honorific::Respectful.apply_for_source::<128>(
            "きがする",
            "きがし",
            Some(VerbClass::Suru),
            Some(surface),
        );
        assert_eq!(
            actual.as_ref().map(|(reading, _)| reading.as_str()),
            expected
        );
    }
    assert!(
        Honorific::Respectful
            .apply_for_source::<128>(
                "なくなる",
                "なくなり",
                Some(VerbClass::GodanR),
                Some("無くなる")
            )
            .is_none()
    );
    assert!(
        Honorific::Respectful
            .apply_for_source::<128>("めす", "めし", Some(VerbClass::GodanS), Some("召す"))
            .is_none()
    );

    let cutting = mejiro_engine::ime::analyze("KIt-STk*", State::default(), true, &rules).unwrap();
    let lookup = cutting.honorific_lookup().unwrap();
    assert_eq!(lookup.source_class, Some(VerbClass::GodanR));
    assert_eq!(lookup.candidates(None).count(), 0);
    assert_eq!(cutting.canonical_text.as_str(), "おきりになる");
}

#[cfg(feature = "reverse")]
#[test]
fn reverse_includes_lexical_and_productive_treatment_shortcuts() {
    let rules = RuleStore::default();
    for (reading, strokes) in [
        ("もうしあげる", &["#t-IUk*"][..]),
        ("おはなしする", &["#TKAt-NAk*"][..]),
        ("おはなしください", &["#TKAt-NAntk*"][..]),
        (
            "かかせていただく",
            &["#KA-Kk", "#KA-Kk*", "#Kt-Kk*", "#K-Kk*"][..],
        ),
    ] {
        let result = mejiro_engine::reverse::lookup(reading, &[], &rules).unwrap();
        assert!(
            result
                .all
                .iter()
                .any(|candidate| strokes.contains(&candidate.strokes.as_str())),
            "{reading}: {:?}",
            result.all,
        );
    }
}

#[test]
fn overlay_verbs_share_lexical_and_productive_honorific_rules() {
    let mut session: mejiro_engine::Session = mejiro_engine::Session::new();
    session
        .set_rule(
            mejiro_engine::RuleKind::Verb,
            "KA-KNA",
            "あんない",
            "sh",
            Context::Unknown,
        )
        .unwrap();
    for (stroke, expected) in [
        ("KAt-KNAk*", "ごあんないになる"),
        ("#KAt-KNAk*", "ごあんないする"),
        ("#KA-KNAk*", "ごあんないいたす"),
        ("#KAt-KNAntk*", "ごあんないください"),
    ] {
        let output = session.preview(stroke, true).unwrap().output;
        assert_eq!(output.text.as_str(), expected, "{stroke}");
    }
}

#[cfg(feature = "reverse")]
#[test]
fn reverse_finds_new_abbreviations_predicates_and_fixed_endings() {
    use mejiro_engine::reverse::{Kind, lookup};

    let rules = RuleStore::default();
    for (reading, raw) in [
        ("けれど", "ST-TNAU"),
        ("わけじゃない", "SK-SNn"),
        ("ね", "-NIAU"),
        ("ね。", "-NIAUnt"),
        ("しいの", "k-SY"),
        ("しいのは", "k-SYt"),
        ("しいのだ", "n-SY"),
        ("い", "-SKIU"),
        ("くなく", "-SKIUnk"),
        ("しかった", "-SYt"),
        ("しく", "-SI"),
        ("なら", "N-ST"),
        ("たとえば", "T-TKN"),
    ] {
        let results = lookup(reading, &[], &rules).unwrap();
        let candidate = results
            .all
            .iter()
            .find(|candidate| candidate.strokes == raw)
            .unwrap_or_else(|| panic!("{reading}: {:?}", results.all));
        assert_eq!(candidate.stroke_count, 1);
        assert_eq!(candidate.segments[0].kind, Kind::General);
        if matches!(raw, "SK-SN" | "-NIAUnt" | "k-SY" | "k-SYt" | "n-SY") {
            assert_eq!(
                candidate.segments[0].end,
                if raw == "-NIAUnt" { 1 } else { 2 }
            );
            assert_eq!(candidate.segments[1].kind, Kind::Particle);
        }
    }
}

#[test]
fn adjective_endings_preserve_their_form_and_provenance() {
    use mejiro_engine::ime::AdjectiveEnding::*;

    let rules = RuleStore::default();
    for (key, stem) in [("-SY", "し"), ("-SKIU", ""), ("-SI", "し"), ("-SIU", "し")] {
        for (thumb, form, ending) in [
            ("t", Past, "かった"),
            ("n", Negative, "くない"),
            ("nt", NegativePast, "くなかった"),
            ("nk", NegativeContinuative, "くなく"),
            ("ntk", Te, "くて"),
            ("k", Conditional, "ければ"),
            ("tk", Tara, "かったら"),
        ] {
            let stroke = format!("{key}{thumb}");
            let analysis = analyze(&stroke, State::default(), true, &rules).unwrap();
            assert_eq!(
                analysis.canonical_text.as_str(),
                format!("{stem}{ending}"),
                "{stroke}"
            );
            assert_eq!(analysis.adjective_ending(0), Some(form), "{stroke}");
            assert_eq!(analysis.segments().len(), 1, "{stroke}");
            assert_eq!(
                analysis.segments()[0].kind,
                SegmentKind::FixedKana,
                "{stroke}"
            );
        }
    }
    for (stroke, expected) in [
        ("-SY", Some(Plain)),
        ("-SKIU", Some(Plain)),
        ("-SI", Some(Continuative)),
        ("-SIU", Some(Continuative)),
        ("k-SYt", Some(Plain)),
        ("-STIU", None),
        ("-SKI", None),
        ("SYt-", None),
    ] {
        let analysis = analyze(stroke, State::default(), true, &rules).unwrap();
        assert_eq!(analysis.adjective_ending(0), expected, "{stroke}");
        assert_eq!(analysis.adjective_ending(1), None, "{stroke}");
        assert_eq!(analysis.adjective_ending(usize::MAX), None);
    }
}
