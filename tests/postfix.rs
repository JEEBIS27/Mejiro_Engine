use mejiro_engine::{Event, EventKind, Session};

fn input(session: &mut Session, stroke: &str) -> Event {
    let event = session.process(stroke).unwrap();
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
        (&["TKAk-NA*", "t-tk*"], "はなさせられました"),
        (&["SKA-KA", "-STn", "-n*"], "わからなくない"),
        (&["-SY", "-n*"], "しくない"),
        (&["-SKIU", "ntk-t*"], "ければ"),
        (&["-SYt", "-n*"], "しいはしない"),
        (&["-TNIA*", "-SKI"], "でている"),
        (&["-TNIA*", "K-*", "-n*"], "でてこない"),
        (&["TKA-NA*", "AU-*"], "はなしておもう"),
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
fn rewrite_undo_restores_previous_stroke_and_continuity_in_romaji() {
    let mut session = Session::new();
    session.set_postfix(true);
    input(&mut session, "#-n");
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
