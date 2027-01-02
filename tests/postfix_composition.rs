//! Compose independently supplied Japanese stems and endings, then check the
//! visible session text for each spelling and each permitted order of input.
use mejiro_engine::{EventKind, Session};

fn check(first: &str, paths: &[&str], expected: &str) {
    for path in paths {
        let mut session = Session::<4>::new();
        session.set_postfix(true);
        let mut visible = String::new();
        for stroke in std::iter::once(first).chain(path.split('/')) {
            let event = session
                .process(stroke)
                .unwrap_or_else(|e| panic!("{first}/{path} at {stroke}: {e:?}"));
            for _ in 0..event.erase_units {
                visible.pop().expect("cannot erase beyond the current text");
            }
            if matches!(event.kind, EventKind::Emit | EventKind::UndoRewrite) {
                visible.push_str(event.output.text.as_str());
            }
            if let Some(ticket) = event.ticket.filter(|_| !event.output.is_empty()) {
                let units = event.inserted_units.map_or_else(
                    || event.output.text.as_str().chars().count() as u32,
                    u32::from,
                );
                session.acknowledge(ticket, units).unwrap();
            }
        }
        assert_eq!(visible, expected, "{first}/{path}");
    }
}

// Stroke, continuative, te-form, plain negative, causative continuative.
// 行く and 来る need different stems. つないで contains a lexical ない.
const VERBS: &[(&str, &str, &str, &str, &str)] = &[
    ("TKA-NA*", "はなし", "はなして", "はなさない", "はなさせ"),
    ("YAU-SKN*", "よみ", "よんで", "よまない", "よませ"),
    ("NA-KNU*", "つなぎ", "つないで", "つながない", "つながせ"),
    ("KA-K*", "かき", "かいて", "かかない", "かかせ"),
    ("I-K*", "いき", "いって", "いかない", "いかせ"),
    ("TA-KIA*", "たすけ", "たすけて", "たすけない", "たすけさせ"),
    ("K-*", "き", "きて", "こない", "こさせ"),
    ("-*", "し", "して", "しない", "させ"),
];

#[test]
fn an_invitation_keeps_volition_and_a_request_keeps_the_requested_action() {
    for &(first, stem, te, negative, _) in VERBS {
        check(first, &["ntk-nk*"], &format!("{stem}ませんか?"));
        check(
            first,
            &[
                "ntk-ntk*/ntk-nk*",
                "ntk-k*/ntk-nk*",
                "ntk-nk*/ntk-k*",
                "ntk-nk*/ntk-ntk*",
            ],
            &format!("{stem}ましょうか?"),
        );
        check(
            first,
            &["t-k*/ntk-nk*", "-ntk*/t-k*/ntk-nk*"],
            &format!("{te}くださいませんか?"),
        );
        check(
            first,
            &[
                "t-k*/-n*/ntk-nk*",
                "-ntk*/t-k*/-n*/ntk-nk*",
                "-n*/t-k*/ntk-nk*",
                "t-nk*/ntk-nk*",
            ],
            &format!("{negative}でくださいませんか?"),
        );
    }
}

#[test]
fn inner_action_can_be_composed_before_or_after_the_outer_modal() {
    for &(first, _, te, _, causative) in VERBS {
        check(
            first,
            &["t-*/nt-t*/-n*/-t*", "nt-t*/t-*/-n*/-t*"],
            &format!("{causative}たくなかった"),
        );
        check(
            first,
            &["t-*/nt-nk*/-t*", "nt-nk*/t-*/-t*", "-n*/nt-nk*/t-*/-t*"],
            &format!("{causative}なくてよかった"),
        );
        check(
            first,
            &["n-*/nt-nt*/-k*/-n*/-t*", "nt-nt*/n-*/-k*/-n*/-t*"],
            &format!("{te}いてほしくなかったです"),
        );
        check(
            first,
            &["n-*/nt-k*/-t*", "nt-k*/n-*/-t*"],
            &format!("{te}いてよかった"),
        );
    }
}

#[test]
fn switching_register_preserves_voicing_tense_and_politeness() {
    for &(first, _, te, _, _) in VERBS {
        let contracted = if let Some(stem) = te.strip_suffix('で') {
            format!("{stem}じゃ")
        } else {
            format!("{}ちゃ", te.strip_suffix('て').unwrap())
        };
        check(
            first,
            &["nk-*/-k*/-t*/nk-n*", "nk-*/nk-n*/-k*/-t*", "nk-k*/nk-nt*"],
            &format!("{contracted}いました"),
        );
        check(
            first,
            &["nk-n*/-k*/-t*/nk-*", "nk-n*/nk-*/-k*/-t*"],
            &format!("{te}しまいました"),
        );
        check(
            first,
            &["n-*/-k*/-t*", "#n-*/-t*/-k*"],
            &format!("{te}いました"),
        );
        check(
            first,
            &["n-*/-n*/n-ntk*", "-ntk*/-n*/n-ntk*"],
            &format!("{te}いなくて"),
        );
    }
}

#[test]
fn tense_and_negation_have_different_scopes_when_reversed() {
    for &(first, stem, te, negative, _) in VERBS {
        check(first, &["-k*/-t*", "-tk*"], &format!("{stem}ました"));
        check(
            first,
            &["-n*/-t*"],
            &format!("{}かった", negative.strip_suffix('い').unwrap()),
        );
        let past = if let Some(base) = te.strip_suffix('で') {
            format!("{base}だ")
        } else {
            format!("{}た", te.strip_suffix('て').unwrap())
        };
        check(first, &["-t*/-n*/-t*"], &format!("{past}りはしなかった"));
        for (tail, paths) in [
            ("らば", &["-t*/-TKNA", "-t*/ntk-t*", "-STA/-TKNA"][..]),
            ("りすれば", &["-TKNA/-t*", "-STIU/-TKNA"]),
            ("る", &["-t*/-*"]),
            ("った", &["-t*/-t*", "-t*/-*/-t*"]),
            ("ります", &["-t*/-k*", "-t*/-*/-k*"]),
            ("りました", &["-t*/-tk*", "-t*/-k*/-t*", "-t*/-t*/-k*"]),
            ("りたい", &["-t*/nt-t*"]),
            ("りたくない", &["-t*/nt-t*/-n*"]),
            ("ろう", &["-t*/ntk-ntk*"]),
            ("りましょう", &["-t*/ntk-k*", "-t*/ntk-ntk*/-k*"]),
            ("りします", &["-t*/-STIU/-k*"]),
            ("りしました", &["-t*/-STIU/-tk*"]),
        ] {
            check(first, paths, &format!("{past}{tail}"));
        }
    }
}

#[test]
fn explicit_adjective_continuatives_keep_suru_as_the_next_predicate() {
    for (stem, ending, base) in [
        ("TA-NAU", "-SI", "たのしく"),
        ("TA-NAU", "-SIU", "たのしく"),
        ("TA-NAU", "-SY/ntk-*", "たのしく"),
        ("TA-NAU", "-SYntk/ntk-*", "たのしく"),
        ("YA-SU", "-SKIU/ntk-*", "やすく"),
        ("YA-SU", "-SKIU/-k*/ntk-*", "やすく"),
    ] {
        for (direct, staged, tail) in [
            ("-k*", "-*/-k*", "します"),
            ("-t*", "-*/-t*", "した"),
            ("-ntk*", "-*/-ntk*", "して"),
            ("-n*", "-*/-n*", "しない"),
            ("-tk*", "-k*/-t*", "しました"),
            ("tk-*", "-*/tk-*", "できる"),
            ("-k*/-U/-n*", "-n*/-U/-n*", "しない"),
        ] {
            check(
                stem,
                &[&format!("{ending}/{direct}"), &format!("{ending}/{staged}")],
                &format!("{base}{tail}"),
            );
        }
    }
    check("TA-NAU", &["-SY/-k*"], "たのしいです");
    check("TA-NAU", &["-SY/-n*", "-SIn"], "たのしくない");
    check("TA-NAU", &["-SY/-t*", "-SIUt"], "たのしかった");
    check("TA-NAU", &["-SY/-ntk*", "-SIntk"], "たのしくて");
    check("TA-NAU", &["-SYnk/-ntk*"], "たのしくなくて");
    check("YA-SU", &["-SKIU/-k*"], "やすいです");
}

#[test]
fn adjective_and_copula_endings_keep_their_scope_across_multiple_rewrites() {
    // Only しい and い can precede ですか directly.
    for (first, prefix) in [("-SY", "し"), ("-SKIU", "")] {
        check(
            first,
            &["-TNtk/-n*/-t*", "-n*/-TNtk/-t*"],
            &format!("{prefix}くなかったですか?"),
        );
        check(
            first,
            &["-TNk/-n*/-t*", "-n*/-TNk/-t*"],
            &format!("{prefix}くなかったでしょう"),
        );
    }
    for (first, prefix) in [("-SY", "し"), ("-SKIU", ""), ("-SI", "し"), ("-SIU", "し")] {
        let past = if matches!(first, "-SI" | "-SIU") {
            format!("{prefix}くしたらば")
        } else {
            format!("{prefix}かったらば")
        };
        check(first, &["-t*/-STA/-TKNA"], &past);
        check(first, &["-STA/-TKNA"], &format!("{prefix}かったらば"));
        check(
            first,
            &["-STIU/-TKNA/-n*/-n*"],
            &format!("{prefix}かったりしなくなければ"),
        );
    }
    check("-TNtk", &["-t*/-n*", "-n*/-t*"], "ではありませんでしたか?");
    check("-TNn", &["-t*/-n*", "-n*/-t*"], "ではありませんでしたね");
}
