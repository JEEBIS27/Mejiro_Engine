use mejiro_engine::{
    Context, RuleKind, RuleStore, State,
    conjugation::Conjugation,
    ime::{self, SegmentKind, VerbClass},
};

#[test]
fn explicit_overlays_and_legacy_rows_keep_their_selected_class_on_reload() {
    for (stem, row, canonical, stroke, class, expected) in [
        ("てい", "k", "iku", "KA-KNAt*", VerbClass::Iku, "ていった"),
        (
            "てい",
            "godan-k",
            "godan-k",
            "KA-KNAt*",
            VerbClass::GodanK,
            "ていいた",
        ),
        ("あ", "r", "aru", "KA-KNAn*", VerbClass::Aru, "ない"),
        (
            "あ",
            "godan-r",
            "godan-r",
            "KA-KNAn*",
            VerbClass::GodanR,
            "あらない",
        ),
        (
            "て",
            "k-sokuon",
            "k-sokuon",
            "KA-KNAt*",
            VerbClass::GodanKSokuon,
            "てった",
        ),
        ("ゆ", "yuku", "yuku", "KA-KNAt*", VerbClass::Yuku, "ゆいた"),
        (
            "と",
            "w-u",
            "w-u",
            "KA-KNAt*",
            VerbClass::GodanWUonbin,
            "とうた",
        ),
        (
            "あい",
            "sh-sa",
            "sh-sa",
            "KA-KNAn*",
            VerbClass::SuruSa,
            "あいさない",
        ),
        ("きん", "zh", "zh", "KA-KNAt*", VerbClass::Zuru, "きんじた"),
        (
            "くださ",
            "r",
            "r-hon",
            "KA-KNAk*",
            VerbClass::GodanRHonorific,
            "くださいます",
        ),
        (
            "くださ",
            "godan-r",
            "godan-r",
            "KA-KNAk*",
            VerbClass::GodanR,
            "くださります",
        ),
    ] {
        let mut store = RuleStore::new();
        store
            .set(RuleKind::Verb, "KA-KNA", stem, row, Context::Unknown)
            .unwrap();
        let saved = store.entries()[0];
        assert_eq!(saved.row.as_str(), canonical);
        let mut restored = RuleStore::new();
        restored
            .set(
                saved.kind,
                saved.key.as_str(),
                saved.value.as_str(),
                saved.row.as_str(),
                saved.context,
            )
            .unwrap();
        let a = ime::analyze(stroke, State::default(), true, &restored).unwrap();
        assert_eq!(a.canonical_text.as_str(), expected, "{stem}/{row}");
        assert_eq!(a.segments()[0].verb.unwrap().class, Some(class));
    }

    let mut store = RuleStore::new();
    store
        .set(RuleKind::Verb, "KA-KNA", "あ", "godan-k", Context::Unknown)
        .unwrap();
    let before = store.entries()[0];
    for (stem, row) in [
        ("あ", "iku"),
        ("から", "aru"),
        ("ゆ", "kureru"),
        ("い", "yuku"),
    ] {
        assert!(
            store
                .set(RuleKind::Verb, "KA-KNA", stem, row, Context::Unknown)
                .is_err()
        );
        assert_eq!(store.entries(), [before]);
    }
}

#[test]
fn honorific_strokes_keep_the_imperative_and_distinguish_masu_and_nagara() {
    let rules = RuleStore::new();
    for (stroke, expected, form) in [
        ("KU-TNAk*", "くださいます", 4),
        ("KUntk-TNAtk*", "くださりながら", 4),
        ("KUntk-TNA*", "ください", 10),
        ("NA-SAk*", "なさいます", 4),
        ("KNAU-SNAk*", "ございます", 4),
    ] {
        let a = ime::analyze(stroke, State::default(), true, &rules).unwrap();
        assert_eq!(a.canonical_text.as_str(), expected, "{stroke}");
        let info = a.segments()[0].verb.unwrap();
        assert_eq!(info.form, form);
        assert_eq!(info.class, Some(VerbClass::GodanRHonorific));
    }
    let a = ime::analyze("SIAU-*", State::default(), true, &rules).unwrap();
    let segment = a.segments()[0];
    assert_eq!(segment.kind, SegmentKind::FixedKana);
    assert_eq!(segment.verb.unwrap().class, Some(VerbClass::Suru));
    let (conjugation, prefix) = Conjugation::for_lemma(VerbClass::Kureru, "くれる").unwrap();
    assert_eq!(
        conjugation.inflect::<64>(prefix, 10, "").unwrap().as_str(),
        "くれ"
    );
}

#[test]
fn release_endings_are_available_on_normal_verb_strokes() {
    use mejiro_engine::translate;

    for (stroke, expected, context) in [
        ("YAUt-SKNk*", "よんでください", Context::Incomplete),
        ("YAUt-SKNtk*", "よみなさい", Context::Incomplete),
        ("YAUt-SKNnt*", "よんでくれ", Context::Incomplete),
        ("YAUt-SKNnk*", "よまないでください", Context::Incomplete),
        ("YAUnt-SKNk*", "よんでいい", Context::Nominalizable),
        ("YAUnt-SKNtk*", "よんだら", Context::Incomplete),
        ("YAUnt-SKNnk*", "よまなくていい", Context::Nominalizable),
        ("YAUnt-SKNntk*", "よまないで", Context::Incomplete),
        ("YAUnk-SKNn*", "よんじゃう", Context::Nominalizable),
        ("YAUnk-SKNnt*", "よんじゃった", Context::Nominalizable),
        ("YAUnk-SKNnk*", "よんじゃいけない", Context::Nominalizable),
        ("YAUntk-SKNnk*", "よみませんか?", Context::QuestionPredicate),
        (
            "KUntk-TNAnk*",
            "くださいませんか?",
            Context::QuestionPredicate,
        ),
        ("YAU-SKNntk*", "よんで", Context::Incomplete),
        ("YAUn-SKN*", "よんでいる", Context::Nominalizable),
        ("#YAUn-SKN*", "よんでいる", Context::Nominalizable),
    ] {
        let translation = translate(stroke, State::default(), true).unwrap();
        assert_eq!(translation.output.text.as_str(), expected, "{stroke}");
        assert_eq!(translation.output.context, context, "{stroke}");
    }
}

#[cfg(feature = "reverse")]
#[test]
fn reverse_lookup_replays_explicit_sokuon_registration() {
    let mut store = RuleStore::new();
    store
        .set(RuleKind::Verb, "KA-KNA", "て", "k-sokuon", Context::Unknown)
        .unwrap();
    let result = mejiro_engine::reverse::lookup("てった", &[], &store).unwrap();
    assert!(
        result
            .all
            .iter()
            .any(|candidate| candidate.strokes == "KA-KNAt*")
    );
}
