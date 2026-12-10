use mejiro_engine::{Context, EventKind, RuleKind, Session, State, ime::analyze};

#[test]
fn lexical_forms_win_and_unlisted_verbs_use_productive_forms() {
    let rules = mejiro_engine::RuleStore::new();
    for (stroke, expected) in [
        ("It-SKk", "おっしゃる"),
        ("#It-SKk", "もうしあげる"),
        ("#I-SKk", "もうす"),
        ("Kt-k", "いらっしゃる"),
        ("#Kt-k", "うかがう"),
        ("#Kt-ntk", "おこしください"),
        ("It-Kk", "いらっしゃる"),
        ("t-SKIk", "いらっしゃる"),
        ("It-STk", "おいりになる"), // 要る, not 居る
        ("#I-STk", "いらせていただく"),
        ("t-SUk*", "おすりになる"), // 擦る, not する
        ("t-k*", "なさる"),
        ("#t-k*", "いたす"),
        ("#-k*", "いたす"),
        ("#t-ntk*", "してください"),
        ("KUt-k*", "くださる"),
        ("#KUt-ntk*", "ください"),
        ("#SKNAUt-k*", "いただく"),
        ("#TAt-TKNIAk*", "いただく"),
        ("#NAUt-SKNk", "いただく"),
        ("t-SKNIk", "ごらんになる"),
        ("#t-SKNIk", "はいけんする"),
        ("#t-SKNIntk", "ごらんください"),
        ("KAt-Kk", "おかきになる"),
        ("#KAt-Kk", "おかきする"),
        ("#KA-Kk", "かかせていただく"),
        ("#KAt-Kntk", "おかきください"),
        ("t-KIk", "きられる"),
        ("#t-KIk", "きさせていただく"),
        ("#t-KIntk", "きてください"),
        ("SAUt-k*", "そうなさる"),
        ("#SAUt-ntk*", "そうしてください"),
        ("NIt-SUk*", "きになさる"),
        ("#At-KAUk*", "あこがれさせていただく"),
        ("#KIt-TUntk*", "おきをつけください"),
        ("AUt-SYAk*", "おっしゃる"),
        ("#AU-SYAtk*", "おっしゃいませんでした"),
        ("TIA-SYAk*", "てらっしゃいます"),
    ] {
        let analysis = analyze(stroke, State::default(), true, &rules).unwrap();
        assert_eq!(analysis.canonical_text.as_str(), expected, "{stroke}");
    }
}

#[test]
fn overlay_verbs_use_the_same_rules_and_known_sino_japanese_prefixes() {
    let mut session: Session = Session::new();
    session
        .set_rule(RuleKind::Verb, "KA-KNA", "あんない", "sh", Context::Unknown)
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

fn compose(strokes: &[&str]) -> String {
    let mut session: Session = Session::new();
    session.set_postfix(true);
    let mut text = String::new();
    for stroke in strokes {
        let e = session.process(stroke).unwrap();
        for _ in 0..e.erase_units {
            text.pop().unwrap();
        }
        if matches!(e.kind, EventKind::Emit | EventKind::UndoRewrite) {
            text.push_str(e.output.text.as_str());
        }
        if let Some(ticket) = e.ticket.filter(|_| !e.output.is_empty()) {
            let units = e
                .inserted_units
                .map_or_else(|| e.output.text.as_str().chars().count() as u32, u32::from);
            session.acknowledge(ticket, units).unwrap();
        }
    }
    text
}

#[test]
fn the_same_humble_form_is_available_directly_or_by_composition() {
    for (strokes, expected) in [
        (&["KAt-Kntk", "I-TNA*"][..], "かかせていただく"),
        (&["KAt-Kntk", "I-TNA*", "-k*"], "かかせていただきます"),
        (&["TAt-TKNIAntk*", "I-TNA*"], "たべさせていただく"),
        (&["t-ntk*", "I-TNA*"], "させていただく"),
        (&["Kt-ntk", "I-TNA*"], "こさせていただく"),
        (&["#KA-Kk", "-n*"], "かかせていただかない"),
        (&["#KA-Kk", "-k*"], "かかせていただきます"),
        (&["KA-Kk"], "かきます"),
        (&["It-SKk", "#-tk*"], "おっしゃいませんでした"),
    ] {
        assert_eq!(compose(strokes), expected, "{strokes:?}");
    }
}

#[cfg(feature = "reverse")]
#[test]
fn reverse_lookup_includes_the_reserved_hash_shortcuts() {
    let rules = mejiro_engine::RuleStore::new();
    for (reading, alternatives) in [
        ("おはなしする", &["#TKAt-NAk*"][..]),
        ("かかせていただく", &["#KA-Kk", "#KA-Kk*", "#K-Kk", "#K-Kk*"][..]),
        ("おはなしください", &["#TKAt-NAntk*"][..]),
        ("もうす", &["#I-SKk", "#I-SKk*", "#-IUk*"][..]),
    ] {
        let result = mejiro_engine::reverse::lookup(reading, &[], &rules).unwrap();
        assert!(
            result.all.iter().any(|a| alternatives.contains(&a.strokes.as_str())),
            "{reading}: {:?}", result.all,
        );
    }
}
