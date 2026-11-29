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
        ("N-TKNA", "ならば", GeneralAbbreviation),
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
    for (reading, raw) in [("ば", "-TKNA"), ("ならば", "N-TKNA")] {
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
