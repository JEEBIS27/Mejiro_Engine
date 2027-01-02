//! These expectations contain kana, not outputs of the conjugation engine.
//! Columns are standalone postfix strokes. Each row is an independent first
//! stroke, followed by the expected reading and the text after each column.
use mejiro_engine::{EventKind, Session};

const CASES: &str = include_str!("data/postfix-ja.tsv");
const KEYS: [&str; 8] = ["", "n", "t", "k", "tk", "nt", "nk", "ntk"];

fn type_sequence(strokes: &[&str]) -> String {
    let mut session = Session::<4>::new();
    session.set_postfix(true);
    let mut text = String::new();
    for &stroke in strokes {
        let ev = session
            .process(stroke)
            .unwrap_or_else(|e| panic!("{strokes:?}: {e:?}"));
        for _ in 0..ev.erase_units {
            text.pop().expect("rewrite exceeded visible text");
        }
        if matches!(ev.kind, EventKind::Emit | EventKind::UndoRewrite) {
            text.push_str(ev.output.text.as_str());
        }
        if let Some(ticket) = ev.ticket.filter(|_| !ev.output.is_empty()) {
            let units = ev
                .inserted_units
                .map_or_else(|| ev.output.text.as_str().chars().count() as u32, u32::from);
            session.acknowledge(ticket, units).unwrap();
        }
    }
    text
}

fn modifiers() -> Vec<(String, usize)> {
    let mut v = Vec::new();
    for hash in ["", "#"] {
        for (l, left) in KEYS.iter().enumerate() {
            for (r, right) in KEYS.iter().enumerate() {
                let raw = format!("{hash}{left}-{right}*");
                if matches!(raw.as_str(), "#-*" | "#-t*" | "#-k*" | "#k-n*" | "#n-n*") {
                    continue;
                }
                let idx = 8 * l + r;
                v.push((raw, idx));
            }
        }
    }
    for (i, raw) in ["-TKNA", "-STA", "-STIU"].iter().enumerate() {
        v.push((raw.to_string(), 64 + i));
    }
    assert_eq!(v.len(), 126);
    v
}

#[test]
fn kana_after_direct_and_nested_endings() {
    let mut lines = CASES.lines();
    let headers: Vec<_> = lines.next().unwrap().split('\t').skip(2).collect();
    assert_eq!(headers.len(), 67);
    let modifiers = modifiers();
    let paradigms = read_paradigms(&headers);
    let mut seen = std::collections::BTreeSet::new();
    for (row, line) in lines.enumerate() {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 69);
        let (start, base) = (fields[0], fields[1]);
        assert!(seen.insert(start));
        assert_eq!(type_sequence(&[start]), base, "{start}");
        for (modifier, col) in &modifiers {
            let expected = fields[2 + col];
            assert_eq!(
                type_sequence(&[start, modifier]),
                expected,
                "{start} / {modifier}"
            );
            // The same predicate assembled one layer at a time must behave
            // exactly like its single-stroke spelling.
            if row < 64 {
                assert_eq!(
                    type_sequence(&["TKA-NA*", headers[row], modifier]),
                    expected,
                    "TKA-NA* / {} / {modifier}",
                    headers[row]
                );
                {
                    let shifted = format!("#{start}");
                    assert_eq!(
                        type_sequence(&[&shifted, modifier]),
                        expected,
                        "{shifted} / {modifier}"
                    );
                }
            }
            if (64..72).contains(&row) {
                for ending in ["-SKIU", "-SI", "-SIU"] {
                    let key = format!("{ending}{}", KEYS[row - 64]);
                    let expected = match (ending, row) {
                        ("-SKIU", _) => expected.strip_prefix('し').unwrap(),
                        // Bare -SI and -SIU specify しく. With a thumb
                        // they select the same adjective ending as -SY.
                        ("-SI" | "-SIU", 64) => paradigms["しく"][*col],
                        _ => expected,
                    };
                    assert_eq!(
                        type_sequence(&[&key, modifier]),
                        expected,
                        "{key} / {modifier}"
                    );
                }
            }
        }
    }
    assert_eq!(seen.len(), 88);
}

#[test]
fn later_modifiers_keep_the_active_word_and_scope() {
    for (strokes, expected) in [
        ("TKAt-NAk*/-n*", "はなさないでください"),
        ("TKAt-NAtk*/-n*", "はなすな"),
        ("TKAntk-NAk*/ntk-nk*", "はなしましょうか?"),
        ("TKAntk-NAntk*/ntk-nk*", "はなしましょうか?"),
        ("TKAntk-NAnk*/ntk-k*", "はなしましょうか?"),
        ("TKA-NA*/ntk-nk*", "はなしませんか?"),
        ("TKA-NA*/t-nt*/ntk-nk*/ntk-k*", "はなしてくれませんか?"),
        ("TKA-NA*/t-k*/-n*/ntk-nk*", "はなさないでくださいませんか?"),
        ("-SY/-TNtk/-t*", "しかったですか?"),
        ("TKA-NA*/nt-t*/-TNn/-n*/-t*", "はなしたくなかったですね"),
        ("-SNn/-TNk/-t*", "じゃなかったでしょう"),
        ("-TNtk/-t*/-n*", "ではありませんでしたか?"),
        ("-TNn/-n*/-t*", "ではありませんでしたね"),
        ("-SNtk/-t*", "だったっけ？"),
        ("-TNk/-n*/-t*", "じゃなかったでしょう"),
        ("TKA-NA*/nt-t*/-TNk/-n*", "はなしたくないでしょう"),
        ("TKA-NA*/nt-t*/t-*/-t*", "はなさせたかった"),
        ("TKA-NA*/nt-t*/-k*/t-*", "はなさせたいです"),
        ("TKA-NA*/-n*/nt-nk*/t-*", "はなさせなくていい"),
        ("TKA-NA*/nt-nt*/-n*", "はなしてほしくない"),
        ("YAU-SKN*/nt-nt*/n-*", "よんでいてほしい"),
        ("YAU-SKN*/n-n*/n-ntk*", "よんでいなくて"),
        ("YAU-SKN*/nk-*/nk-n*/-k*/-t*/nk-*", "よんでしまいました"),
        ("YAU-SKN*/nk-n*/-k*/nk-*", "よんでしまいます"),
        ("YAU-SKN*/nk-*/-k*/nk-nt*", "よんじゃいました"),
        ("-TNk/-t*", "だったでしょう"),
        ("-SNk/-t*", "だっただろう"),
        ("SK-TNk/-t*", "わけだったでしょう"),
        ("TKA-NA*/-TNk/-t*", "はなしたでしょう"),
        ("TKA-NA*/nt-t*/ntk-k*/-t*", "はなしたかったでしょう"),
        ("-SY/-TNk/-t*", "しかったでしょう"),
        ("YAU-SKN*/-ntk*/t-k*/-n*", "よまないでください"),
        ("NA-KNU*/-ntk*/-*", "つないでる"),
        ("NA-KNU*/-SKI/#n-*", "つないでいる"),
        ("NA-KNU*/-ntk*/-t*", "つないでた"),
        ("NA-KNU*/-ntk*/-nt*", "つないでなかった"),
        ("NA-KNU*/#n-t*/-k*", "つないでいました"),
        ("NA-KNU*/-ntk*/-n*", "つないでない"),
        ("NA-KNU*/-ntk*/-k*", "つないでます"),
        ("NA-KNU*/-ntk*/-ntk*", "つないでて"),
        ("TKNIA-KNU*/-ntk*/-*", "たべつないでる"),
        ("NA-KNU*/t-k*/-n*", "つながないでください"),
        ("TKA-NA*/nt-ntk*/n-*/#n-*", "はなさないでいる"),
        ("TKA-NA*/t-nk*/-n*", "はなさないでください"),
        ("TKA-NAt*/-TKNA", "はなしたらば"),
        ("TKA-NAtk*/-TKNA", "はなしましたらば"),
        ("TKA-NA*/-n*/-t*/-TKNA", "はなさなかったらば"),
        ("-SYt/-TKNA", "しかったらば"),
        ("-SNt/-TKNA", "だったらば"),
        ("-TNt/-TKNA", "でしたらば"),
        ("TKA-NAt*/-k*", "はなしたります"),
        ("TKA-NAt*/-tk*", "はなしたりました"),
        ("TKA-NAt*/-k*/-t*", "はなしたりました"),
        ("TKA-NAk*/-t*", "はなしました"),
        ("TKA-NAt*/k-TN", "はなしたのです"),
        ("TKA-NA*/-t*/-k*", "はなしたります"),
        ("-t*/-k*", "したります"),
        ("YAU-SKN*/-t*/-k*", "よんだります"),
        ("I-K*/-t*/-k*", "いったります"),
        ("K-*/-t*/-k*", "きたります"),
        ("TKA-NA*/n-t*/-k*", "はなしていました"),
        ("TKA-NA*/nk-nt*/-k*", "はなしちゃいました"),
        ("TKA-NA*/nt-t*/-t*/-k*", "はなしたかったです"),
        ("-SYt/-k*", "しかったです"),
        ("-SNt/-k*", "でした"),
        ("-SNnt/-k*", "ではありませんでした"),
        ("-t*/-t*", "したった"),
        ("TKA-NA*/nt-t*/-ntk*/#n-*", "はなしたくて"),
        ("TKA-NA*/nt-t*/-ntk*/#n-*/-n*", "はなしたくない"),
        ("TKA-NA*/nt-t*/nt-t*", "はなしたい"),
        ("TKA-NA*/nt-nt*/nt-nt*", "はなしてほしい"),
        ("-n*/-n*", "しなくない"),
        ("-k*/-k*", "します"),
        ("-t*/-t*/-t*/-STA", "したったら"),
        ("YAU-SKN*/-t*/-t*", "よんだった"),
        ("TKA-NA*/-t*/-t*/-U/-k*/-t*", "はなしたりました"),
        ("TKA-NA*/-t*/-k*/-n*", "はなしたりません"),
        ("TKA-NA*/-t*/-n*/-n*", "はなしたりはしなくない"),
        ("TKA-NA*/-n*/-t*/-t*", "はなさなかった"),
        ("-SY/-t*/-t*", "しかった"),
        ("-SN/-t*/-t*", "だった"),
        ("TKA-NA*/nt-t*/n-*/-t*", "はなしていたかった"),
        ("TKA-NA*/nt-t*/-k*/n-*/-t*", "はなしていたかったです"),
        ("TKA-NA*/ntk-ntk*/-t*/-k*", "はなしましょう"),
        ("TKA-NA*/t-nt*/t-k*", "はなしてください"),
        ("TKA-NA*/t-nt*/-k*", "はなしてくれます"),
        ("TKA-NA*/t-nt*/-k*/nk-nk", "はなしてくれますか"),
        ("TKA-NA*/t-nt*/-t*", "はなしてくれた"),
        ("TKA-NA*/t-nt*/-n*/-t*", "はなしてくれなかった"),
        ("TKA-NA*/t-nt*/ntk-nk*", "はなしてくれませんか?"),
        ("TKA-NA*/t-k*/-ntk", "はなしてくださいって"),
        ("TKA-NA*/ntk-ntk*/nt-", "はなそうと"),
        ("TKA-NA*/nt-t*/TAU-AU*/-t*", "はなしたいとおもった"),
        ("TA-KIA*/k-k*/t-*/-t*", "たすけさせられました"),
        ("K-*/k-k*/t-*/-t*", "こさせられました"),
        ("TKA-NA*/-nk*/n-t*/-n*", "はなしていなかったりはしません"),
        ("TKA-NA*/-TKNA/-t*/-t*", "はなしたりしたりすれば"),
        ("TKA-NA*/-k*/-ntk*/-t*", "はなしました"),
        ("-TN/-ntk*/-t*", "でした"),
        ("TKA-NA*/ntk-n*/n-*/#n-*/-n*", "はなさずにいない"),
        ("TKA-NA*/n-t*/-STA/-n*", "はなしていなかったら"),
        ("TKA-NA*/-k*/-k*/-t*", "はなしました"),
        ("TKA-NA*/nt-t*/-k*/-t*", "はなしたかったです"),
        ("TKA-NA*/nt-t*/-n*/-k*/-t*", "はなしたくなかったです"),
        ("TKA-NA*/-ntk*/-n*/-t*", "はなしてなかった"),
        ("TKA-NA*/-ntk*/-k*/-t*", "はなしてました"),
        ("TKA-NA*/-t*/-n*/-t*", "はなしたりはしなかった"),
        ("TKA-NA*/-TKNA/-t*/-n*/-n*", "はなしたりしなくなければ"),
        ("-SY/-STIU/-TKNA/-n*/-n*", "しかったりしなくなければ"),
        ("-SY/-ntk*/-t*/-STA/-TKNA", "しかったらば"),
        ("-SY/-k*/-n*/-t*", "しくなかったです"),
        ("-SKIU/-k*/-t*", "かったです"),
        ("SK-TN/-k*/-n*/-t*", "わけではありませんでした"),
        ("SK-SN/-k*/-t*", "わけでした"),
        ("-SN/-t*/-STIU/-TKNA/-n*", "だったりしなければ"),
        ("TKA-NA*/t-k*/-t*/-n*", "はなさないでください"),
        ("TKA-NA*/ntk-ntk*/-t*", "はなそう"),
        ("TKA-NA*/t-*/k-*/-n*/-t*", "はなさせられなかった"),
        ("TKA-NA*/k-*/t-*/-k*/-t*", "はなさせられました"),
        ("TKA-NA*/tk-*/t-*/-k*/-t*", "はなせるようにさせました"),
        ("TKA-NA*/tk-k*/t-*/-t*", "はなせるようにさせました"),
        ("TKA-NA*/tk-*/tk-*/-n*", "はなせない"),
        ("TKA-NA*/t-*/t-*/-n*", "はなさせない"),
        ("TKA-NA*/k-*/k-*/-t*", "はなされた"),
        ("YAU-SKN*/-ntk*/-*/-k*/-t*", "よんでました"),
        ("YAU-SKN*/nk-n*/-k*/-t*", "よんじゃいました"),
        ("YAU-SKN*/nt-ntk*/t-k*/-t*", "よまないでください"),
        ("YAU-SKN*/-n*/t-k*/-t*", "よまないでください"),
        ("TKA-NA*/-k*/ntk-*/-U/-n*", "はなしません"),
        ("TKA-NA*/-k*/-t*/-U/-n*", "はなしません"),
    ] {
        assert_eq!(
            type_sequence(&strokes.split('/').collect::<Vec<_>>()),
            expected,
            "{strokes}"
        );
    }
}

type Paradigms = std::collections::BTreeMap<&'static str, Vec<&'static str>>;

fn read_paradigms(headers: &[&str]) -> Paradigms {
    let mut endings = include_str!("data/postfix-ja-next.tsv").lines();
    assert!(
        endings
            .next()
            .unwrap()
            .split('\t')
            .skip(1)
            .eq(headers.iter().copied())
    );
    let mut paradigms = std::collections::BTreeMap::new();
    for line in endings {
        let mut cols = line.split('\t');
        let key = cols.next().unwrap();
        let readings: Vec<_> = cols.collect();
        assert_eq!(readings.len(), headers.len());
        assert!(paradigms.insert(key, readings).is_none());
    }
    paradigms
}

fn expected_ending<'a>(
    middle: &'a str,
    paradigms: &'a Paradigms,
) -> (&'a str, &'a str, &'a [&'static str]) {
    middle
        .char_indices()
        .find_map(|(index, _)| {
            let (prefix, ending) = middle.split_at(index);
            Some((prefix, ending, paradigms.get(ending)?.as_slice()))
        })
        .unwrap_or_else(|| panic!("missing Japanese paradigm: {middle}"))
}

// Match the most specific kana ending of the independently expected
// intermediate text. For example ていました and てしまいました have
// different plain pasts. Each column gives the entire replacement for
// that ending, including auxiliaries, negation and any linking words.
#[test]
fn third_stroke_matches_japanese_paradigms() {
    use mejiro_engine::{RuleStore, State, postfix::advance, translate};
    let rules = RuleStore::default();
    let mut lines = CASES.lines();
    let headers: Vec<_> = lines.next().unwrap().split('\t').skip(2).collect();
    let grid: Vec<Vec<_>> = lines.map(|line| line.split('\t').collect()).collect();
    let paradigms = read_paradigms(&headers);
    let mut used = std::collections::BTreeSet::new();
    let mut total = 0;
    for row in &grid {
        let start = row[0];
        if row[1].ends_with(['。', '、']) {
            continue;
        }
        let state = State::default();
        let first = advance(start, state, &rules, None)
            .unwrap()
            .pending
            .unwrap();
        let next = translate(start, state, true).unwrap().next;
        for (i, &b) in headers.iter().enumerate() {
            let second = advance(b, next, &rules, Some(&first)).unwrap();
            let p = second
                .pending
                .unwrap_or_else(|| panic!("missing predicate: {start}/{b}"));
            let middle = row[2 + i];
            assert_eq!(p.text(), middle, "{start}/{b}");
            let (prefix, ending, expected) = expected_ending(middle, &paradigms);
            used.insert(ending);
            let same = grid.iter().find(|row| row[1] == middle);
            let third = translate(b, next, true).unwrap().next;
            for (k, &c) in headers.iter().enumerate() {
                let change = advance(c, third, &rules, Some(&p))
                    .unwrap_or_else(|e| panic!("{start}/{b}/{c}: {e:?}"));
                let edit = change
                    .replacement
                    .unwrap_or_else(|| panic!("literal concatenation: {start}/{b}/{c}"));
                let tail = change
                    .pending
                    .unwrap_or_else(|| panic!("lost predicate: {start}/{b}/{c}"));
                let actual = format!("{}{}", &middle[..edit.common_bytes], edit.suffix());
                assert_eq!(actual, tail.text(), "{start}/{b}/{c}");
                let japanese = format!("{prefix}{}", expected[k]);
                assert_eq!(actual, japanese, "{start}/{b}/{c} ({middle})");
                if let Some(next_row) = same {
                    assert_eq!(
                        japanese,
                        next_row[2 + k],
                        "inconsistent reference: {middle}/{c}"
                    );
                }
                total += 1;
            }
        }
    }
    assert_eq!(total, 85 * 67 * 67);
    assert_eq!(used.len(), paradigms.len());
}

// A listing introduces a fresh する after a frozen prefix. Check the
// *visible* sentence after two more modifiers, also beyond Session<4>'s
// undo history. Each column of the ながら row supplies an independent
// Japanese spelling of する, including the three fixed endings.
#[test]
fn every_pair_inside_a_later_listing() {
    let mut cases = CASES.lines();
    let columns: Vec<_> = cases.next().unwrap().split('\t').skip(2).collect();
    let listing = cases.find(|row| row.starts_with("TKAntk-NAtk*\t")).unwrap();
    let suru: Vec<_> = listing
        .split('\t')
        .skip(2)
        .map(|cell| cell.strip_prefix("はなしながら").unwrap())
        .collect();
    let paradigms = read_paradigms(&columns);
    assert_eq!(suru.len(), columns.len());
    for (path, prefix) in [
        ("TKA-NA*/-STIU", "はなしたり"),
        ("YAU-SKN*/-t*/-STIU", "よんだり"),
        ("-SY/-t*/-STIU", "しかったり"),
        ("-SN/-n*/-t*/-STIU", "じゃなかったり"),
        ("TKA-NA*/-t*/-n*/-t*/-STIU", "はなしたりはしなかったり"),
        ("TKA-NA*/-t*/-t*/-STIU", "はなしたったり"),
        ("TKA-NA*/-ntk*/-n*/-t*/-STIU", "はなしてなかったり"),
        ("TKA-NA*/nt-t*/-n*/-t*/-STIU", "はなしたくなかったり"),
    ] {
        let mut keys = path.split('/').collect::<Vec<_>>();
        assert_eq!(type_sequence(&keys), prefix, "{path}");
        for (&first, &middle) in columns.iter().zip(&suru) {
            keys.push(first);
            assert_eq!(
                type_sequence(&keys),
                format!("{prefix}{middle}"),
                "{keys:?}"
            );
            let (fixed, _, endings) = expected_ending(middle, &paradigms);
            for (&second, &ending) in columns.iter().zip(endings) {
                keys.push(second);
                assert_eq!(
                    type_sequence(&keys),
                    format!("{prefix}{fixed}{ending}"),
                    "{keys:?}"
                );
                keys.pop();
            }
            keys.pop();
        }
    }
}

#[test]
fn overflow_does_not_emit_a_detached_verb_or_lose_the_previous_reading() {
    use mejiro_engine::{Error, RuleStore, State, postfix::advance, translate};
    let rules = RuleStore::default();
    let mut state = State::default();
    let mut pending = None;
    // 5 + 18 × 2 kana fit in 128 bytes. One more negative would need 129.
    let mut reading = String::from("はなさない");
    for n in 0..=18 {
        let stroke = if n == 0 { "TKA-NAn*" } else { "-n*" };
        let edit = advance(stroke, state, &rules, pending.as_ref()).unwrap();
        pending = edit.pending;
        state = translate(stroke, state, true).unwrap().next;
        if n != 0 {
            reading.insert_str("はなさ".len(), "なく");
        }
        assert_eq!(pending.as_ref().unwrap().text(), reading);
    }
    assert!(matches!(
        advance("-n*", state, &rules, pending.as_ref()),
        Err(Error::Capacity)
    ));
    let renyou = advance("ntk-*", state, &rules, pending.as_ref()).unwrap();
    assert_eq!(
        renyou.pending.unwrap().text(),
        format!("{}く", reading.strip_suffix('い').unwrap())
    );
}

#[test]
fn text_only_past_and_listing_endings() {
    use mejiro_engine::postfix::outer_suru;
    for (previous, listing, expected) in [
        ("した", false, "したった"),
        ("よんだ", false, "よんだった"),
        ("したり", true, "したりした"),
        ("したった", false, "したった"),
        ("しかった", false, "しかった"),
        ("でした", false, "でした"),
        ("しました", false, "しました"),
        ("しなかった", false, "しなかった"),
    ] {
        let text = outer_suru::<128>(previous, listing, 6, "た").unwrap();
        assert_eq!(text.as_str(), expected, "{previous}");
    }
}
