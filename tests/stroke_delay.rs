use mejiro_engine::{
    EventKind, Key, MAX_STROKE_DELAY, Mode, Session, StrokeDelay, translate_with_rules,
};

#[test]
fn sends_only_oldest_then_flushes_all_without_return() {
    let mut delay = StrokeDelay::new();
    delay.set_depth(2).unwrap();
    let mut session = Session::<20>::new();
    let mut send = |raw: &str, delay: &mut StrokeDelay| {
        let ready = delay
            .accept(raw, session.state(), |raw, state| {
                translate_with_rules(raw, state, true, session.rules())
            })
            .unwrap();
        ready
            .iter()
            .map(|stroke| {
                let event = session.process(stroke).unwrap();
                if let Some(ticket) = event.ticket {
                    if !event.output.is_empty() {
                        session
                            .acknowledge(ticket, event.output.text.as_str().chars().count() as u32)
                            .unwrap();
                    }
                }
                (
                    event.kind,
                    event.output.text.as_str().to_owned(),
                    event
                        .output
                        .operations()
                        .iter()
                        .map(|o| o.key)
                        .collect::<Vec<_>>(),
                )
            })
            .collect::<Vec<_>>()
    };

    assert!(send("KA-", &mut delay).is_empty());
    assert!(send("SI-", &mut delay).is_empty());
    assert_eq!(send("TU-", &mut delay)[0].1, "か");
    assert_eq!(delay.pending().collect::<Vec<_>>(), ["SI-", "TU-"]);
    assert!(send("-U", &mut delay).is_empty());
    assert_eq!(delay.pending().collect::<Vec<_>>(), ["SI-"]);
    assert!(send("TA-", &mut delay).is_empty());
    let flushed = send("-n", &mut delay);
    assert_eq!(
        flushed.iter().map(|e| e.1.as_str()).collect::<Vec<_>>(),
        ["し", "た"]
    );
    assert!(flushed.iter().all(|e| e.2.is_empty()));
    assert_eq!(delay.pending().len(), 0);
    assert_eq!(send("-U", &mut delay)[0].0, EventKind::Undo);
    assert_eq!(send("-n", &mut delay)[0].2, [Key::Return]);
}

#[test]
fn controls_preserve_order_and_invalid_changes_are_atomic() {
    let session = Session::<20>::new();
    let mut delay = StrokeDelay::new();
    let translate = |raw: &str, state| translate_with_rules(raw, state, true, session.rules());
    assert_eq!(
        delay
            .accept("KA-", session.state(), translate)
            .unwrap()
            .iter()
            .collect::<Vec<_>>(),
        ["KA-"]
    );
    delay.set_depth(2).unwrap();
    delay.accept("KA-", session.state(), translate).unwrap();
    assert!(delay.set_depth(MAX_STROKE_DELAY + 1).is_err());
    assert!(delay.accept("bogus", session.state(), translate).is_err());
    assert_eq!(delay.pending().collect::<Vec<_>>(), ["KA-"]);
    assert_eq!(
        delay
            .accept("#-n", session.state(), translate)
            .unwrap()
            .iter()
            .collect::<Vec<_>>(),
        ["KA-", "#-n"]
    );
    delay.accept("SI-", session.state(), translate).unwrap();
    delay.set_depth(0).unwrap();
    assert_eq!(delay.pending().len(), 0);
}

#[test]
fn jis_wo_is_held_as_text() {
    let session = Session::<20>::new();
    let mut state = session.state();
    state.mode = Mode::Jis;
    let translate = |raw: &str, state| translate_with_rules(raw, state, true, session.rules());
    assert_eq!(
        translate("Nnk-", state).unwrap().output.operations()[0].key,
        Key::Shift0
    );

    let mut delay = StrokeDelay::new();
    delay.set_depth(2).unwrap();
    assert_eq!(
        delay.accept("Nnk-", state, translate).unwrap().iter().len(),
        0
    );
    assert_eq!(delay.pending().collect::<Vec<_>>(), ["Nnk-"]);
}
