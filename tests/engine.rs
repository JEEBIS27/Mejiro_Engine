use mejiro_engine::*;

fn preview(raw: &str, state: State) -> Translation {
    translate(raw, state, false).unwrap()
}

#[test]
fn revised_minor_vowels_and_exception_kana() {
    for (stroke, expected) in [
        ("Yk-", "うぁ"),
        ("YInk-", "うぃん"),
        ("YIAntk-", "うぇー"),
        ("YIAUtk-", "うぉっ"),
        ("IAUtk-", "いぇっ"),
        ("Yt-", "いい"),
        ("IUnt-", "おいん"),
        ("YIUnt-", "よいん"),
        ("IAUt-", "あう"),
        ("YIAUt-", "いぇい"),
        ("KYk-", "くぁ"),
        ("TYIAUk-", "つぉ"),
        ("TKYIAk-", "ふぇ"),
        ("STKNYk-", "ゔぁ"),
        ("STKNYIk-", "ゔぃ"),
        ("STKNYIAk-", "ゔぇ"),
        ("STKNYIAUntk-", "ゔぉー"),
        ("STKNU-", "ゔ"),
        ("STKNYU-", "ふゅ"),
        ("STKNIU-", "てゅ"),
        ("STKNYIUntk-", "ゔゅー"),
        ("TNIU-", "とぅ"),
        ("TNYIUtk-", "どぅっ"),
        ("TNYIUntk-", "どぅー"),
        ("TNYIAUntk-", "づぉー"),
        ("TNYA-", "てぃ"),
        ("TNYU-", "でゅ"),
        ("TNYAU-", "でぃ"),
        ("SKU-", "ゎ"),
        ("SKYA-", "ゐ"),
        ("SKYU-", "いう"),
        ("SKYAU-", "ゑ"),
        ("SKYk-", "うぁ"),
        ("SKIAUk-", "うぃぇ"),
        ("STNYk-", "ぅぁ"),
        // IU/YIU t/nt still select minor vowels, while n/tk/ntk extend exceptions.
        ("TNIUn-", "とぅん"),
        ("TNIUt-", "どい"),
        ("TNYIUnt-", "ぢょいん"),
    ] {
        assert_eq!(
            preview(stroke, State::default()).output.text.as_str(),
            expected,
            "{stroke}"
        );
    }
}
fn input<const H: usize>(s: &mut Session<H>, raw: &str) -> Event {
    let event = s.process(raw).unwrap();
    if let Some(ticket) = event.ticket {
        // Test host emits kana directly. Firmware must count its actual IME
        // input units; never copy this test host's character metric blindly.
        let units = event.output.text.as_str().chars().count() as u32
            + event.output.operations().len() as u32;
        if !event.output.is_empty() {
            s.acknowledge(ticket, units).unwrap();
        }
    }
    event
}

#[test]
fn grammar_uses_classified_output_not_suffix_guessing() {
    let mut s = Session::<20>::new();
    assert_eq!(input(&mut s, "n-*").output.text.as_str(), "している");
    assert_eq!(input(&mut s, "k-k").output.text.as_str(), "のが");
    assert_eq!(input(&mut s, "k-k").output.text.as_str(), "のが");
    input(&mut s, "n-*");
    input(&mut s, "KA-STU");
    assert_eq!(input(&mut s, "k-k").output.text.as_str(), "のが");
}
#[test]
fn demonstrative_extended_general_abbreviations() {
    for (stroke, expected) in [
        ("KY-KAU*", "こんなこと"),
        ("SY-KAU*", "そんなこと"),
        ("SKY-KAU*", "あんなこと"),
        ("TNY-KAU*", "どんなこと"),
        ("Y-KAU*", "なこと"),
        ("YI-KAU*", "ようなこと"),
        ("KIU-KAU*", "こういうこと"),
        ("KYIU-KAU*", "こういうようなこと"),
        ("YIU-TKA*", "いうようなはなし"),
        ("IAU-TKA*", "ああしたはなし"),
        ("YIAU-TKA*", "いうふうなはなし"),
        ("KYIU-TKA*", "こういうようなはなし"),
        ("SYIU-TKA*", "そういうようなはなし"),
        ("SKYIU-TKA*", "ああいうようなはなし"),
        ("TNYIU-TKA*", "どういうようなはなし"),
        ("KIAU-KAU*", "こうしたこと"),
        ("SIAU-KAU*", "そうしたこと"),
        ("SKIAU-KAU*", "ああしたこと"),
        ("TNIAU-KAU*", "どうしたこと"),
        ("KIAU-TKA*", "こうしたはなし"),
        ("SIAU-TKA*", "そうしたはなし"),
        ("SKIAU-TKA*", "ああしたはなし"),
        ("TNIAU-TKA*", "どうしたはなし"),
        ("KYIAU-TKA*", "こういうふうなはなし"),
        ("SYIAU-TKA*", "そういうふうなはなし"),
        ("SKYIAU-TKA*", "ああいうふうなはなし"),
        ("TNYIAU-TKA*", "どういうふうなはなし"),
    ] {
        assert_eq!(
            preview(stroke, State::default()).output.text.as_str(),
            expected,
            "{stroke}"
        );
    }
}

#[test]
fn direct_nau_general_abbreviations() {
    use mejiro_engine::ime::{SegmentKind, analyze};

    for stroke in ["-IU", "-KAU", "-NA", "-NAU", "-STA", "-STIA", "-TI", "n-NA"] {
        let analysis = analyze(
            stroke,
            State::default(),
            true,
            &mejiro_engine::RuleStore::new(),
        )
        .unwrap();
        assert!(
            analysis.segments().iter().all(|segment| !matches!(
                segment.kind,
                SegmentKind::GeneralAbbreviation | SegmentKind::Copula
            )),
            "{stroke}"
        );
    }

    for (stroke, reading) in [
        ("SK-NAU", "あの"),
        ("SK-KAU", "あそこ"),
        ("SK-NA", "あんな"),
        ("SK-STA", "あちら"),
        ("SK-STIA", "あれ"),
        ("SK-TI", "あっち"),
        ("K-NAU", "この"),
        ("S-NAU", "その"),
        ("TN-NAU", "どの"),
        ("N-NAU", "なんの"),
        ("T-NAU", "との"),
        ("SKY-NAU", "あんなの"),
        ("KY-NAU", "こんなの"),
        ("SY-NAU", "そんなの"),
        ("TNY-NAU", "どんなの"),
        ("NY-NAU", "なんなの"),
    ] {
        let state = State::default();
        let result = preview(stroke, state);
        assert_eq!(result.output.text.as_str(), reading, "{stroke}");
        let analysis = analyze(stroke, state, true, &mejiro_engine::RuleStore::new()).unwrap();
        assert_eq!(
            analysis.segments()[0].kind,
            SegmentKind::GeneralAbbreviation,
            "{stroke}"
        );
    }
}

#[test]
fn general_readings_follow_the_directly_attached_particle() {
    for (stroke, expected) in [
        ("S-", "さら"),
        ("St-", "さらに"),
        ("St-t", "さらには"),
        ("St-tk", "さらにも"),
        ("S-tk", "すらも"),
        ("#S-tk", "すらも、"),
        ("N-", "なに"),
        ("Nk-", "なんの"),
        ("Ntk-", "なんで"),
        ("Nnk-nk", "なんか"),
        ("Ntk-t", "なんでは"),
        ("Nntk-k", "なになの"),
        ("N-n", "なんだ"),
        ("N-k", "なにが"),
        ("Nnk-", "なにを"),
        ("N-tk", "なにも"),
        ("Ntk-N", "なにで"),
        ("Nnk-Nnk", "なにか"),
        ("Nk-N", "なにの"),
        ("STK-", "よう"),
        ("STKt-", "ように"),
        ("STKntk-", "ような"),
        ("STKnk-", "さまを"),
        ("STNnk-YI*", "ようを"),
        ("TK-", "ほう"),
        ("TKt-", "ほうに"),
        ("TKntk-", "ふうな"),
        ("#TKntk-", "ふうな、"),
        ("TK-U", "ふう"),
        ("TKt-U", "ふうに"),
        ("S-U", "そう"),
        ("TN-", "だから"),
        ("TN-k", "だが"),
        ("#TN-k", "だが、"),
        ("TNnk-nk", "だからか"),
        ("TKN-", "べき"),
        ("TKNnk-nk", "べきか"),
        ("TKN-n", "べきだ"),
        ("TKN-tk", "べくも"),
        ("#TKN-tk", "べくも、"),
        ("K-TKN", "ことば"),
    ] {
        let result = translate(stroke, State::default(), true).unwrap();
        assert_eq!(result.output.text.as_str(), expected, "{stroke}");
    }
}

#[test]
fn noun_no_in_general_abbreviations_and_after_na() {
    for (stroke, expected) in [
        ("K-NAU*", "こんなの"),
        ("SK-NAU*", "あんなの"),
        ("S-NAU*", "そんなの"),
        ("TN-NAU*", "どんなの"),
        ("N-NAU*", "なんなの"),
        ("KIU-NAU*", "こういうの"),
        ("N-TKYIAU*", "なんのふう"),
        ("K-TKYIAU*", "こんなふう"),
        ("Y-NAU*", "なの"),
        ("YI-NAU*", "ようなの"),
        ("TK-NAU*", "ほうの"),
        ("TKY-NAU*", "ふうなの"),
        ("SK-KA*", "あのかんじ"),
        ("SK-YI*", "あのよう"),
        ("SK-TKYIAU*", "あんなふう"),
        ("Y-KA*", "なかんじ"),
        ("YI-KA*", "ようなかんじ"),
        ("TK-KA*", "ほうのかんじ"),
        ("TKY-KA*", "ふうなかんじ"),
        ("TK-", "ほう"),
        ("K-KA*", "このかんじ"),
        ("KY-KA*", "こんなかんじ"),
    ] {
        let result = preview(stroke, State::default());
        assert_eq!(result.output.text.as_str(), expected, "{stroke}");
        assert_eq!(result.output.context, Context::Noun, "{stroke}");
    }
    let attributive = preview("TK-NA", State::default());
    assert_eq!(attributive.output.text.as_str(), "ふうな");
    assert_eq!(attributive.output.context, Context::AttributiveNa);
    for (stroke, reading) in [("Y-STN*", "な"), ("YI-STN*", "ような")] {
        let result = preview(stroke, State::default());
        assert_eq!(result.output.text.as_str(), reading);
        assert_eq!(result.output.context, Context::AttributiveNa);
    }
    let mut session = Session::<20>::new();
    assert_eq!(input(&mut session, "ntk-nk").output.text.as_str(), "なのか");
    assert_eq!(
        input(&mut session, "#ntk-nk").output.text.as_str(),
        "なのか、"
    );
}
#[test]
fn thumb_particles_are_fixed_and_the_number_bar_adds_a_comma() {
    for context in [
        Context::Unknown,
        Context::Place,
        Context::Noun,
        Context::Incomplete,
        Context::QuestionPredicate,
        Context::QuestionParticle,
        Context::Nominalizable,
        Context::AttributiveNa,
        Context::IndefiniteNoun,
    ] {
        for (left, right, expected) in [
            ("t", "k", "にたいして"),
            ("tk", "k", "での"),
            ("nt", "k", "との"),
            ("ntk", "k", "なの"),
            ("k", "k", "のが"),
            ("k", "tk", "ので"),
            ("k", "nk", "のか"),
            ("", "k", "が"),
            ("n", "k", "まで"),
        ] {
            assert_eq!(
                particle(left, right, context).unwrap().text.as_str(),
                expected
            );
            let mut state = State::default();
            state.context = context;
            let translation = preview(&format!("#{left}-{right}"), state);
            assert_eq!(translation.output.text.as_str(), format!("{expected}、"));
            assert!(!translation.dynamic_particle);
        }
    }
}

#[test]
fn thumb_controls_and_literal_kana_are_distinct_from_verb_endings() {
    for (stroke, key) in [("#-n", Key::F6), ("#n-", Key::F7), ("#n-n", Key::F8)] {
        let output = preview(stroke, State::default()).output;
        assert_eq!(
            output.operations(),
            [Operation {
                byte_offset: 0,
                key
            }]
        );
        assert!(output.text.as_str().is_empty());
    }
    for mode in [Mode::Kana, Mode::Romaji, Mode::Jis] {
        let mut state = State::default();
        state.mode = mode;
        let translation = preview("#n-ntk", state);
        assert_eq!(translation.output.text.as_str(), "っ");
        assert!(!translation.next.pending_sokuon());
    }
    for (stroke, expected) in [
        ("-ntk", "って"),
        ("n-ntk", "じゃ"),
        ("tk-t", "では"),
        ("n-ntk*", "していて"),
        ("TKn-Sntk", "はなしじゃ"),
        ("-ntk*", "して"),
        ("ntk-nk", "なのか"),
        ("ntk-nk*", "しませんか?"),
        ("#SNt-k", "かんじにたいして、"),
    ] {
        assert_eq!(
            preview(stroke, State::default()).output.text.as_str(),
            expected,
            "{stroke}",
        );
    }
}

#[test]
fn particle_grid_is_explicit_in_every_context() {
    let keys = ["", "n", "t", "k", "tk", "nt", "nk", "ntk"];
    #[rustfmt::skip]
    let expected = [
        ["", "", "は", "が", "も", "。", "、", "って"],
        ["", "", "ては", "まで", "ても", "?", "!", "じゃ"],
        ["に", "にして", "には", "にたいして", "にも", "について", "にかんして", "によって"],
        ["の", "から", "のは", "のが", "ので", "のに", "のか", "のを"],
        ["で", "だけ", "では", "での", "でも", "こそ", "しか", "ではない"],
        ["と", "や", "とは", "との", "とも", "という", "とか", "として"],
        ["を", "より", "へ", "への", "よりも", "くらい", "か", "による"],
        ["な", "など", "なのは", "なの", "なので", "なのに", "なのか", "なら"],
    ];
    for (left, row) in keys.into_iter().zip(expected) {
        for (right, reading) in keys.into_iter().zip(row) {
            for context in [
                Context::Unknown,
                Context::Nominalizable,
                Context::Place,
                Context::IndefiniteNoun,
            ] {
                let mut state = State::default();
                state.context = context;
                let stroke = format!("{left}-{right}");
                let t = preview(&stroke, state);
                assert_eq!(t.output.text.as_str(), reading, "{stroke} {context:?}");
                assert!(!t.dynamic_particle, "{stroke}");
                let shifted = preview(&format!("#{stroke}"), state);
                match stroke.as_str() {
                    "-" => assert_eq!(shifted.request, Request::Repeat),
                    "n-" | "-n" | "n-n" => {
                        let key = match stroke.as_str() {
                            "n-" => Key::F7,
                            "-n" => Key::F6,
                            _ => Key::F8,
                        };
                        assert_eq!(
                            shifted.output.operations(),
                            &[Operation {
                                byte_offset: 0,
                                key
                            }]
                        );
                    }
                    "-nt" | "-nk" | "n-nt" | "n-nk" | "n-ntk" => {
                        let expected = match stroke.as_str() {
                            "-nt" => "…",
                            "-nk" => "・",
                            "n-nt" => "〜",
                            "n-nk" => "ー",
                            _ => "っ",
                        };
                        assert_eq!(shifted.output.text.as_str(), expected, "{stroke}");
                    }
                    _ => {
                        assert_eq!(
                            shifted.output.text.as_str(),
                            format!("{reading}、"),
                            "{stroke}"
                        );
                        assert!(shifted.output.operations().is_empty(), "{stroke}");
                    }
                }
            }
        }
    }
}

#[test]
fn desu_uses_particle_or_the_selected_abbreviation() {
    for (stroke, expected) in [
        ("-TN", "です"),
        ("N-TN", "なんです"),
        ("N-TNk", "なんでしょう"),
        ("N-TNn", "なんですね"),
        ("N-TNnk", "なんですが、"),
        ("N-TNnt", "なんです。"),
        ("N-TNntk", "なんでして、"),
        ("N-TNt", "なんでした"),
        ("N-TNtk", "なんですか?"),
        ("N-", "なに"),
        ("k-TN", "のです"),
        ("t-TN", "にです"),
        ("ST-TN", "からです"),
        ("ST-TNt", "からでした"),
        ("S-", "さら"),
        ("S-tk", "すらも"),
        ("S-TNt", "するのでした"),
        ("Sn-TNt", "するんでした"),
        ("TN-TN", "だからです"),
        ("TNt-TN", "っていうからです"),
        ("TNk-TN", "いうからです"),
        ("TNtk-TNt", "っていうからでした"),
        ("TNnt-TN", "っていうからなんです"),
        ("TNnk-TN", "いうからなんです"),
        ("TNntk-TN", "っていうからなんです"),
        ("TNt-SN", "っていうからだ"),
        ("SKt-TN", "ってわけです"),
        ("SKk-TN", "いうわけです"),
        ("KI-TN*", "ときです"),
        ("KI-TNt*", "ときでした"),
        ("TAU-TN*", "ところです"),
    ] {
        assert_eq!(
            preview(stroke, State::default()).output.text.as_str(),
            expected,
            "{stroke}"
        );
    }
    assert_eq!(
        preview("ST-TN", State::default()).output.context,
        Context::Nominalizable
    );
}
#[test]
fn he_ka_and_attached_particles() {
    for word in ["n-*", "-TNk", "K-T", "K-KAU", "N-N", "KA-"] {
        let mut s = Session::<20>::new();
        input(&mut s, word);
        assert_eq!(input(&mut s, "nk-t").output.text.as_str(), "へ", "{word}");
    }
    assert_eq!(
        preview("Knk-Tk", State::default()).output.text.as_str(),
        "ことへの"
    );
    assert_eq!(
        preview("Nnk-Nk", State::default()).output.text.as_str(),
        "なにへの"
    );
}
#[test]
fn noun_and_copula_thumb_combinations() {
    for (stroke, expected) in [
        ("Knk-Tk", "ことへの"),
        ("Nnk-Nnk", "なにか"),
        ("TKt-Sk", "はなしにたいして"),
        ("#TKt-Snk", "はなしにかんして、"),
        ("TKnk-Sn", "はなしより"),
        ("TKnk-Stk", "はなしよりも"),
        ("#TKnk-Snt", "はなしくらい、"),
        ("#TK-Snk", "はなし・"),
        ("SKn-", "わけである"),
        ("SK-n", "わけだ"),
        ("SKn-n", "わけだった"),
        ("#SKn-", "わけである、"),
        ("#SK-n", "わけだ、"),
        ("#SKn-n", "わけだった、"),
        ("SKtk-ntk", "わけではない"),
        ("#SKtk-ntk", "わけではない、"),
    ] {
        let t = preview(stroke, State::default());
        assert_eq!(t.output.text.as_str(), expected, "{stroke}");
        assert!(t.output.operations().is_empty(), "{stroke}");
    }
}

#[test]
fn fixed_hiragana_is_not_transliterated_or_carried_into_the_next_stroke() {
    for mode in [Mode::Kana, Mode::Romaji, Mode::Jis] {
        let mut state = State::default();
        state.mode = mode;
        let kana = preview("#n-ntk", state);
        assert!(!kana.next.pending_sokuon());
        let punctuation = preview("n-nk", kana.next);
        assert_eq!(
            format!(
                "{}{}",
                kana.output.text.as_str(),
                punctuation.output.text.as_str()
            ),
            "っ!",
            "{mode:?}"
        );
        let noun = preview("#TKn-Sntk", state);
        assert!(noun.output.text.as_str().ends_with('っ'), "{mode:?}");
        assert!(!noun.next.pending_sokuon());
    }
    let state = State::default();
    for stroke in ["n-ntk", "TKn-Sntk"] {
        let analysis = ime::analyze(stroke, state, true, &RuleStore::default()).unwrap();
        assert_eq!(
            analysis.segments().last().unwrap().kind,
            ime::SegmentKind::Particle
        );
    }
    for stroke in ["#n-ntk", "#TKn-Sntk"] {
        let analysis = ime::analyze(stroke, state, true, &RuleStore::default()).unwrap();
        assert_eq!(
            analysis.segments().last().unwrap().kind,
            ime::SegmentKind::FixedKana
        );
    }
    let unseparated = preview("#n", state);
    assert_eq!(unseparated.output, preview("#n-", state).output);
    assert_eq!(unseparated.request, Request::Output);
    assert_eq!(preview("#n-U*", state).request, Request::Output);
}
#[test]
fn undo_restores_context_and_actual_receipt() {
    let mut s = Session::<20>::new();
    input(&mut s, "n-*");
    let e = s.process("k-k").unwrap();
    s.acknowledge(e.ticket.unwrap(), 17).unwrap();
    let e = s.process("-U").unwrap();
    assert_eq!(e.kind, EventKind::Undo);
    assert_eq!(e.erase_units, 17);
    assert_eq!(input(&mut s, "#k-k").output.text.as_str(), "のが、");
}
#[test]
fn undo_never_guesses_delete_counts() {
    let mut s = Session::<20>::new();
    let e = s.process("KA-").unwrap();
    let state = s.state();
    assert_eq!(s.process("-U").unwrap_err(), Error::Unacknowledged);
    assert_eq!(s.state(), state);
    assert_eq!(s.history_len(), 1);
    s.acknowledge(e.ticket.unwrap(), 2).unwrap();
    assert_eq!(s.process("-U").unwrap().erase_units, 2);
}
#[test]
fn undo_without_history_erases_two_host_units() {
    let mut s = Session::<1>::new();
    let empty = s.process("-U").unwrap();
    assert_eq!(empty.kind, EventKind::Undo);
    assert_eq!(empty.erase_units, 2);
    assert!(empty.output.is_empty());
    assert_eq!(s.history_len(), 0);

    input(&mut s, "KA-");
    assert_eq!(s.process("-U").unwrap().erase_units, 1);
    assert_eq!(s.process("-U").unwrap().erase_units, 2);
    assert_eq!(s.process("-U").unwrap().erase_units, 2);

    input(&mut s, "n-*");
    input(&mut s, "-An"); // cursor operation clears the history
    assert_eq!(s.history_len(), 0);
    assert_eq!(s.process("-U").unwrap().erase_units, 2);
    assert_eq!(s.state().context, Context::Unknown);
    assert_eq!(s.state().last_vowel(), "A");

    let mut no_history = Session::<0>::new();
    assert_eq!(no_history.process("-U").unwrap().erase_units, 2);
}
#[test]
fn undo_restores_vowel_and_pending_tsu() {
    let mut s = Session::<20>::new();
    input(&mut s, "KI-");
    let before = s.state();
    input(&mut s, "KA-");
    input(&mut s, "-U");
    assert_eq!(s.state(), before);
    s.set_typing_mode(Mode::Romaji).unwrap();
    input(&mut s, "#-*");
    assert_eq!(input(&mut s, "KAtk-").output.text.as_str(), "ka");
    assert!(s.state().pending_sokuon());
    assert_eq!(input(&mut s, "KA-").output.text.as_str(), "kka");
    input(&mut s, "-U");
    assert!(s.state().pending_sokuon());
    assert_eq!(input(&mut s, "TA-").output.text.as_str(), "tta");
}
#[test]
fn undo_does_not_revert_user_mode_selection() {
    let mut s = Session::<20>::new();
    input(&mut s, "KA-");
    input(&mut s, "#-*");
    input(&mut s, "-U");
    assert_eq!(s.state().mode, Mode::Romaji);
}
#[test]
fn repeat_uses_resolved_output() {
    let mut s = Session::<20>::new();
    input(&mut s, "n-*");
    input(&mut s, "k-k");
    for _ in 0..3 {
        assert_eq!(input(&mut s, "#-").output.text.as_str(), "のが");
    }
    assert_eq!(input(&mut s, "k-k").output.text.as_str(), "のが");
    input(&mut s, "-U");
    assert_eq!(input(&mut s, "#-").output.text.as_str(), "のが");
}
#[test]
fn ring_history_wraps_and_zero_depth_is_valid() {
    let mut s = Session::<2>::new();
    input(&mut s, "KA-");
    input(&mut s, "KI-");
    let expected = s.state();
    input(&mut s, "KU-");
    assert_eq!(s.history_len(), 2);
    input(&mut s, "-U");
    assert_eq!(s.state(), expected);
    input(&mut s, "-U");
    let fallback = s.process("-U").unwrap();
    assert_eq!(fallback.kind, EventKind::Undo);
    assert_eq!(fallback.erase_units, 2);
    let mut s = Session::<0>::new();
    assert_eq!(input(&mut s, "KA-").output.text.as_str(), "か");
    assert_eq!(s.history_len(), 0);
}
#[test]
fn repeat_preserves_rendered_output_across_mode_changes() {
    for (mode, expected) in [(Mode::Romaji, "noga,"), (Mode::Jis, "kt@<")] {
        let mut s = Session::<20>::new();
        s.set_typing_mode(mode).unwrap();
        input(&mut s, "#-*");
        input(&mut s, "n-*");
        let saved = input(&mut s, "#k-k").output;
        assert_eq!(saved.text.as_str(), expected);
        input(&mut s, "#-*");
        assert_eq!(input(&mut s, "#").output, saved);
    }
}
#[test]
fn queries_are_pure_and_invalid_input_is_atomic() {
    let mut s = Session::<20>::new();
    input(&mut s, "n-*");
    let before = s.state();
    for _ in 0..10 {
        let t = translate("k-k", before, true).unwrap();
        assert_eq!(t.output.text.as_str(), "のが");
    }
    assert_eq!(s.state(), before);
    for raw in ["", "garbage", "KA-xyz", "KA-**", "か", "--", "KK-"] {
        assert_eq!(s.process(raw).unwrap_err(), Error::InvalidStroke, "{raw}");
        assert_eq!(s.state(), before);
    }
}
#[test]
fn cursor_barriers_prevent_stale_undo() {
    let mut s = Session::<20>::new();
    input(&mut s, "n-*");
    let e = input(&mut s, "-A");
    assert_eq!(e.output.operations()[0].key, Key::Left);
    assert_eq!(s.history_len(), 0);
    assert_eq!(input(&mut s, "k-k").output.text.as_str(), "のが");
    input(&mut s, "n-*");
    s.reset();
    assert_eq!(input(&mut s, "ntk-").output.text.as_str(), "な");
}
#[test]
fn key_operations_and_text_are_distinct() -> Result<()> {
    let t = translate("n-", State::default(), true).unwrap();
    assert!(t.output.text.as_str().is_empty());
    assert_eq!(t.output.operations()[0].key, Key::Space);
    let t = translate("-TYI", State::default(), true).unwrap();
    assert_eq!(t.output.text.as_str(), "（）");
    assert_eq!(
        t.output.operations()[0],
        Operation {
            byte_offset: 6,
            key: Key::Left
        }
    );
    let mut out = Output::new();
    out.push_text("を")?;
    let mut state = State::default();
    state.mode = Mode::Jis;
    render(&mut out, &mut state)?;
    assert_eq!(out.operations()[0].key, Key::Shift0);
    Ok(())
}

#[test]
fn sokuon_flushes_before_key_operations_and_can_be_undone() {
    let mut s = Session::<20>::new();
    input(&mut s, "#-*");
    input(&mut s, "KAtk-");
    let e = input(&mut s, "-n");
    assert_eq!(e.output.text.as_str(), "ltsu");
    assert_eq!(
        e.output.operations()[0],
        Operation {
            byte_offset: 4,
            key: Key::Return
        }
    );
    assert!(!s.state().pending_sokuon());
    input(&mut s, "-U");
    assert!(s.state().pending_sokuon());
}
#[test]
fn sokuon_stops_before_commands_without_changing_their_canonical_text() {
    for (mode, tsu, ta) in [(Mode::Romaji, "ltsu", "ta"), (Mode::Jis, "Z", "q")] {
        for (key, literal, operation) in [
            ("-YI", "（", None),
            ("-K", "", Some(Key::Right)),
            ("-AU", "", Some(Key::Backspace)),
            ("-KNA", "「」", Some(Key::Left)),
            ("#-k*", "", Some(Key::SelectAlternateSystem)),
        ] {
            let mut session = Session::<4>::new();
            session.set_postfix(true);
            session.set_typing_mode(mode).unwrap();
            input(&mut session, "#-*");
            input(&mut session, "KAtk-");
            let state = session.state();
            assert!(state.pending_sokuon());
            let a = ime::analyze(key, state, true, session.rules()).unwrap();
            assert_eq!(a.canonical_text.as_str(), literal, "{key}");
            // The firmware counts the previous stroke's pending kana separately.
            let mut kana = state;
            kana.mode = Mode::Kana;
            let probe = translate(key, kana, true).unwrap();
            assert_eq!(probe.output.text.as_str(), literal, "{key}");
            let preview = session.preview(key, true).unwrap();
            assert_eq!(session.state(), state);
            assert_eq!(a.translation.output, preview.output);
            let command = input(&mut session, key);
            assert_eq!(command.output, preview.output);
            assert_eq!(command.output.text.as_str(), format!("{tsu}{literal}"));
            if let Some(key) = operation {
                assert_eq!(
                    command.output.operations()[0],
                    Operation {
                        key,
                        byte_offset: tsu.len() + literal.len()
                    }
                );
                assert_eq!(session.history_len(), 0);
            } else {
                input(&mut session, "-U");
                assert!(session.state().pending_sokuon());
                input(&mut session, key);
            }
            assert!(!session.state().pending_sokuon());
            assert_eq!(input(&mut session, "TA-").output.text.as_str(), ta);
        }
    }
}

#[test]
fn sokuon_is_emitted_in_the_old_mode_before_switching() {
    for (mode, tsu, ta) in [(Mode::Romaji, "ltsu", "ta"), (Mode::Jis, "Z", "q")] {
        for toggle in ["#-*", "#*"] {
            let mut session = Session::<4>::new();
            session.set_typing_mode(mode).unwrap();
            input(&mut session, toggle);
            input(&mut session, "KAtk-");
            let preview = session.preview(toggle, true).unwrap();
            assert_eq!(preview.request, Request::ToggleTyping);
            assert_eq!(preview.output.text.as_str(), tsu);
            assert!(!preview.next.pending_sokuon());
            let event = input(&mut session, toggle);
            assert_eq!(event.kind, EventKind::Emit);
            assert_eq!(event.output, preview.output);
            assert_eq!(event.inserted_units, Some(1));
            assert_eq!(session.state().mode, Mode::Kana);
            assert!(!session.state().pending_sokuon());
            assert_eq!(input(&mut session, "KA-").output.text.as_str(), "か");
            assert_eq!(input(&mut session, toggle).kind, EventKind::Control);
            assert_eq!(input(&mut session, "TA-").output.text.as_str(), ta);
        }
        let mut session = Session::<4>::new();
        session.set_typing_mode(mode).unwrap();
        input(&mut session, "#-*");
        input(&mut session, "KAtk-");
        input(&mut session, "#-*");
        input(&mut session, "-U");
        assert_eq!(session.state().mode, Mode::Kana);
        assert!(!session.state().pending_sokuon());
    }
}

#[test]
fn pending_sokuon_cannot_be_reassigned_to_a_new_typing_mode_or_later_word() {
    let mut session = Session::<4>::new();
    input(&mut session, "#-*");
    input(&mut session, "KAtk-");
    let before = session.state();
    assert_eq!(session.set_typing_mode(Mode::Jis), Err(Error::InvalidState));
    assert_eq!(session.state(), before);
    assert_eq!(input(&mut session, "#").output.text.as_str(), "ltsuka");
    assert!(!session.state().pending_sokuon());
    input(&mut session, "-U");
    assert_eq!(session.state(), before);
    assert_eq!(input(&mut session, "#-*").output.text.as_str(), "ltsu");
    session.set_typing_mode(Mode::Jis).unwrap();
    input(&mut session, "#-*");
    assert_eq!(input(&mut session, "TA-").output.text.as_str(), "q");
}

#[test]
fn sokuon_stops_at_explicit_hand_selection_and_one_hand_backspace() {
    for (select, key, backspace) in [
        ("#STKNYIAUntk-", "KAtk-", "#AU-"),
        ("-STKNYIAUntk*", "-KAtk", "-AU*"),
    ] {
        let mut s = Session::<4>::new();
        input(&mut s, "#-*");
        input(&mut s, "KAtk-");
        assert_eq!(input(&mut s, select).output.text.as_str(), "ltsu");
        assert!(!s.state().pending_sokuon());
        assert_eq!(input(&mut s, key).output.text.as_str(), "ka");
        let e = input(&mut s, backspace);
        assert_eq!(e.output.text.as_str(), "ltsu");
        assert_eq!(
            e.output.operations()[0],
            Operation {
                key: Key::Backspace,
                byte_offset: 4
            }
        );
        assert!(!s.state().pending_sokuon());
        assert_eq!(s.history_len(), 0);
    }
}

#[test]
fn stn_without_vowel_emits_only_extra_sound() {
    for (raw, kana, romaji) in [
        ("STN-", "", ""),
        ("STNtk-", "っ", "ltsu"),
        ("STNntk-", "ー", "-"),
        ("KAntk-STNtk", "かーっ", "ka-ltsu"),
    ] {
        let t = preview(raw, State::default());
        assert_eq!(t.output.text.as_str(), kana, "{raw} in Kana");
        let mut state = State::default();
        state.mode = Mode::Romaji;
        let t = preview(raw, state);
        assert_eq!(t.output.text.as_str(), romaji, "{raw} in Romaji");
        assert!(!t.next.pending_sokuon(), "{raw} left a pending sokuon");
    }
    let mut state = State::default();
    state.mode = Mode::Jis;
    let t = preview("STNtk-", state);
    assert_eq!(t.output.text.as_str(), "Z");
    assert!(!t.next.pending_sokuon());
    // A regular trailing small-tsu still carries to the next stroke.
    let mut state = State::default();
    state.mode = Mode::Romaji;
    let t = preview("KAtk-", state);
    assert_eq!(t.output.text.as_str(), "ka");
    assert!(t.next.pending_sokuon());
}
#[test]
fn empty_stn_output_preserves_committed_context() {
    let mut state = preview("n-*", State::default()).next;
    state.mode = Mode::Romaji;
    let t = preview("STN-", state);
    assert_eq!(t.output.text.as_str(), "");
    assert!(!t.next.pending_sokuon());
    assert_eq!(t.next.context, Context::Nominalizable);
}
#[test]
fn c_interface_matches_rust_and_rejects_invalid_states() {
    use mejiro_engine::ffi::*;
    let raw = b"Knk-Tk";
    let state = CState::default();
    let mut out = core::mem::MaybeUninit::<CTranslation>::uninit();
    let rc = unsafe { mejiro_core_translate(raw.as_ptr(), raw.len(), &state, 1, out.as_mut_ptr()) };
    assert_eq!(rc, 0);
    let out = unsafe { out.assume_init() };
    assert_eq!(&out.text[..out.text_len as usize], "ことへの".as_bytes());
    assert_eq!(core::mem::size_of::<CState>(), 4);
    assert_eq!(core::mem::size_of::<COperation>(), 4);
    assert_eq!(core::mem::size_of::<CTranslation>(), 556);
    let invalid = CState {
        vowel: 255,
        ..state
    };
    let rc = unsafe {
        mejiro_core_translate(raw.as_ptr(), raw.len(), &invalid, 1, core::ptr::null_mut())
    };
    assert_eq!(rc, -1);
    let mut sentinel = out;
    sentinel.text_len = 123;
    let rc = unsafe { mejiro_core_translate(raw.as_ptr(), raw.len(), &invalid, 1, &mut sentinel) };
    assert_eq!(rc, -1);
    assert_eq!(sentinel.text_len, 123);
    let raw = b"-U";
    assert_eq!(
        unsafe { mejiro_core_translate(raw.as_ptr(), raw.len(), &state, 1, &mut sentinel) },
        0
    );
    assert_eq!(sentinel.request, 1);
}

#[test]
fn overrides_break_context_and_undo_restores_it() {
    let mut s = Session::<20>::new();
    input(&mut s, "n-*");
    let before = s.state();
    let e = s.process_override("しいたけ").unwrap();
    s.acknowledge(e.ticket.unwrap(), 4).unwrap();
    assert_eq!(s.state().context, Context::Unknown);
    input(&mut s, "-U");
    assert_eq!(s.state(), before);
    let e = s.process_override("きれい").unwrap();
    s.acknowledge(e.ticket.unwrap(), 3).unwrap();
    assert_eq!(input(&mut s, "k-k").output.text.as_str(), "のが");
}
#[test]
fn c_runtime_uses_common_history_without_allocator() {
    use mejiro_engine::ffi::*;
    let mut storage = core::mem::MaybeUninit::<Session<20>>::uninit();
    let ptr = storage.as_mut_ptr().cast::<u8>();
    assert_eq!(
        mejiro_core_session_size(),
        core::mem::size_of::<Session<20>>()
    );
    assert_eq!(
        unsafe { mejiro_core_session_init(ptr, mejiro_core_session_size()) },
        0
    );
    let mut event = core::mem::MaybeUninit::<CEvent>::uninit();
    let raw = b"KA-";
    assert_eq!(
        unsafe { mejiro_core_session_process(ptr, raw.as_ptr(), raw.len(), event.as_mut_ptr()) },
        0
    );
    let e = unsafe { event.assume_init() };
    assert_eq!(e.has_ticket, 1);
    assert_eq!(unsafe { mejiro_core_session_ack(ptr, e.ticket, 2) }, 0);
    let raw = b"-U";
    assert_eq!(
        unsafe { mejiro_core_session_process(ptr, raw.as_ptr(), raw.len(), event.as_mut_ptr()) },
        0
    );
    let e = unsafe { event.assume_init() };
    assert_eq!(e.kind, 1);
    assert_eq!(e.erase_units, 2);
    assert_eq!(
        unsafe { mejiro_core_session_process(ptr, raw.as_ptr(), raw.len(), event.as_mut_ptr()) },
        0
    );
    let fallback = unsafe { event.assume_init() };
    assert_eq!(fallback.kind, 1);
    assert_eq!(fallback.erase_units, 2);
    assert_eq!(fallback.has_ticket, 0);
}

#[test]
fn special_chords_take_priority_over_postfix_edits() {
    for (stroke, keys) in [
        ("#n-n*", &[Key::ShiftReturn][..]),
        ("#nn*", &[Key::ShiftReturn][..]),
        ("#k-n*", &[Key::CtrlReturn][..]),
        ("#kn*", &[Key::CtrlReturn][..]),
        ("#-t*", &[Key::ImeOn][..]),
        ("#-k*", &[Key::SelectAlternateSystem, Key::ImeOff][..]),
    ] {
        let expected: Vec<_> = keys
            .iter()
            .map(|&key| Operation {
                byte_offset: 0,
                key,
            })
            .collect();
        let translation = translate(stroke, State::default(), true).unwrap();
        assert!(translation.output.text.as_str().is_empty());
        assert_eq!(translation.output.operations(), expected);
        let mut session = Session::<20>::new();
        assert_eq!(input(&mut session, stroke).output.operations(), expected);
        session.set_postfix(true);
        input(&mut session, "I-K");
        let event = input(&mut session, stroke);
        assert_eq!(event.erase_units, 0, "{stroke}");
        assert!(event.output.text.as_str().is_empty(), "{stroke}");
        assert_eq!(event.output.operations(), expected, "{stroke}");
        assert!(session.acknowledged_postfix().is_none(), "{stroke}");
    }
}

#[test]
fn rebuilt_verb_vocabulary_and_shortcuts() {
    for (stroke, expected) in [
        ("AU-SNU*", "おとずれる"),
        ("SNU-*", "ずれる"),
        ("SNU-STIA*", "ずれる"),
        ("SNU-STIAn*", "ずれない"),
        ("SNU-STIAntk*", "ずれて"),
        ("I-TNA*", "いただく"),
        ("I-TA*", "いたる"),
        ("KA-SNI*", "かんじる"),
        ("TNU-KU*", "つづく"),
        ("TU-TNU*", "つづける"),
        ("TA-TNA*", "ただす"),
        ("TA-NAU*", "たのしむ"),
        ("NI-SU*", "きにする"),
        ("NI-SUn*", "きにしない"),
        ("SAU-TIA*", "そだてる"),
        ("KA-TKNU*", "かぶる"),
        ("KA-TKNUn*", "かぶらない"),
        ("KA-TKNUntk*", "かぶって"),
        ("U-TKNU*", "うかぶ"),
        ("KI-TU*", "きをつける"),
        ("TA-KIA*", "たすける"),
        ("TKA-KU*", "はたらく"),
        ("AU-SU*", "とおす"),
        ("IA-SU*", "かえす"),
        ("SKA-SU*", "かわす"),
        ("SNAU-SKNU*", "のぞむ"),
        ("KI-NA*", "きになる"),
        ("KI-NAn*", "きにならない"),
        ("KI-KNA*", "きがする"),
        ("KI-KNAn*", "きがしない"),
        ("SA-SIA*", "させる"),
        ("SA-STIA*", "される"),
        ("SA-TKNI*", "さびる"),
        ("TAU-*", "とする"),
        ("TAU-ST", "とる"),
        ("SAU-*", "そうする"),
        ("SAU-t*", "そうした"),
        ("SAU-n*", "そうしない"),
        ("SAU-ntk*", "そして"),
        ("SAUn-*", "そうしている"),
        ("SAUnk-ntk*", "そうしてしまって"),
        ("TNAU-*", "どうする"),
        ("TNAU-t*", "どうした"),
        ("TNAU-ntk*", "どうして"),
        ("A-ST", "ある"),
        ("A-STn", "ない"),
        ("KA-*", "かんがえる"),
    ] {
        assert_eq!(
            preview(stroke, State::default()).output.text.as_str(),
            expected,
            "{stroke}"
        );
    }
}

#[test]
fn eager_romaji_sokuon_is_per_stroke_and_opt_in() {
    let mut s = Session::<20>::new();
    assert_eq!(s.process("KAtk-").unwrap().output.text.as_str(), "かっ");
    s.set_typing_mode(Mode::Romaji).unwrap();
    s.process("#-*").unwrap();
    assert_eq!(s.process("KAtk-").unwrap().output.text.as_str(), "ka");
    assert_eq!(s.process("TA-").unwrap().output.text.as_str(), "tta");

    s.set_eager_romaji_sokuon(true);
    let preview = s.preview("KAtk-", true).unwrap();
    assert_eq!(preview.output.text.as_str(), "kaltsu");
    assert!(!preview.next.pending_sokuon());
    let event = s.process("KAtk-").unwrap();
    assert_eq!(event.output, preview.output);
    s.acknowledge(event.ticket.unwrap(), 2).unwrap();
    assert_eq!(s.process("-U").unwrap().erase_units, 2);
    assert!(!s.state().pending_sokuon());
    assert_eq!(s.process("TA-").unwrap().output.text.as_str(), "ta");
    assert_eq!(s.process("#-").unwrap().output.text.as_str(), "ta");
    s.reset();
    assert_eq!(s.process("KAtk-").unwrap().output.text.as_str(), "kaltsu");
    assert_eq!(
        s.process_override("まっ").unwrap().output.text.as_str(),
        "maltsu"
    );
    assert_eq!(s.process("STNtk-").unwrap().output.text.as_str(), "ltsu");
}

#[test]
fn hash_star_thumb_chords_select_controls_or_verb_endings() {
    let keys = ["", "n", "t", "k", "tk", "nt", "nk", "ntk"];
    for left in keys {
        for right in keys {
            let raw = format!("#{left}-{right}*");
            let t = translate(&raw, State::default(), true).unwrap();
            assert!(conjugation::Honorific::modifier(&raw, InputMode::Both).is_none());
            let ordinary = format!("{left}-{right}*");
            let verb = translate(&ordinary, State::default(), true).unwrap();
            assert_eq!(verb.request, Request::Output, "{ordinary}");
            assert!(verb.output.operations().is_empty(), "{ordinary}");
            match raw.as_str() {
                "#-*" => assert_eq!(t.request, Request::ToggleTyping),
                "#-t*" | "#-k*" | "#k-n*" | "#n-n*" => {
                    assert!(!t.output.operations().is_empty(), "{raw}");
                    assert_eq!(preview(&raw, State::default()).output, verb.output, "{raw}");
                }
                _ => {
                    assert_eq!(t.request, Request::Output, "{raw}");
                    assert_eq!(t.output, verb.output, "{raw}");
                }
            }
            let stem = format!("TKA{left}-NA{right}*");
            let with_hash = translate(&format!("#{stem}"), State::default(), true).unwrap();
            assert_eq!(with_hash.request, Request::Output);
            let normal = translate(&stem, State::default(), true).unwrap().output;
            assert_eq!(with_hash.output, normal, "{stem}");
        }
    }
    for raw in ["#-Yn*", "#-Yt*", "#-Yk*", "#n-Yn*", "#-Ynk*"] {
        let t = translate(raw, State::default(), true).unwrap();
        assert_eq!(t.request, Request::Output, "{raw}");
        assert!(t.output.operations().is_empty(), "{raw}");
    }
}
