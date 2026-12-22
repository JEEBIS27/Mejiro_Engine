use mejiro_engine::*;
fn hid(kind: u8, usage: u16) -> HidEvent {
    HidEvent {
        usage,
        page: 7,
        mods: 1,
        kind,
        reserved: 0,
    }
}
#[test]
fn former_record_and_replay_chords_use_ordinary_translation() {
    for (thumb, ending, verb) in [
        ("n", "している", "うっている"),
        ("t", "させる", "うらせる"),
        ("k", "される", "うられる"),
        ("nt", "しやすい", "うりやすい"),
        ("nk", "してしまう", "うってしまう"),
        ("tk", "できる", "うれる"),
        ("ntk", "し", "うり"),
    ] {
        for (raw, expected) in [
            (format!("#{thumb}*"), ending),
            (format!("#{thumb}-*"), ending),
            (format!("#{thumb}-U*"), verb),
            (format!("#{thumb}U*"), verb),
        ] {
            for commands in [false, true] {
                let t = translate(&raw, State::default(), commands).unwrap();
                assert_eq!(t.request, Request::Output, "{raw}");
                assert_eq!(t.output.text.as_str(), expected, "{raw}");
            }
            let mut s = Session::<20>::new();
            let event = s.process(&raw).unwrap();
            assert_eq!(event.kind, EventKind::Emit, "{raw}");
            assert_eq!(event.output.text.as_str(), expected, "{raw}");
            assert_eq!(s.history_len(), 1);
        }
    }
    for raw in ["#-*", "#*"] {
        let t = translate(raw, State::default(), true).unwrap();
        assert_eq!(t.request, Request::ToggleTyping);
        assert!(t.output.is_empty());
    }
}

#[test]
fn former_recording_chord_allows_postfix_and_undo() {
    let mut session = Session::<20>::new();
    session.set_postfix(true);
    let first = session.process("I-K").unwrap();
    session.acknowledge(first.ticket.unwrap(), 2).unwrap();
    let edit = session.process("#n-*").unwrap();
    assert_eq!(edit.erase_units, 1);
    assert_eq!(edit.output.text.as_str(), "っている");
    session.acknowledge(edit.ticket.unwrap(), 4).unwrap();
    let undo = session.process("-U").unwrap();
    assert_eq!(undo.kind, EventKind::UndoRewrite);
    assert_eq!(undo.output.text.as_str(), "く");
    assert_eq!(undo.erase_units, 4);
}

#[test]
fn legacy_firmware_calls_cannot_capture_text_or_keys() {
    use mejiro_engine::ffi::*;
    let mut s = Session::<20>::new();
    for key in MACRO_KEYS {
        s.process(&format!("#{key}-*")).unwrap();
    }
    let events = [hid(1, 6), hid(2, 6)];
    s.process_override("x").unwrap();
    s.record_external(&events).unwrap();
    assert_eq!(s.record_external(&[hid(3, 6)]), Err(Error::InvalidState));
    let session = (&mut s as *mut Session<20>).cast::<u8>();
    let mut out = RecordedEvent {
        event: events[0],
        ..RecordedEvent::default()
    };
    unsafe {
        assert_eq!(
            mejiro_core_session_record_external(session, events.as_ptr(), events.len()),
            0
        );
        assert_eq!(
            mejiro_core_session_record_external(session, core::ptr::null(), 1),
            -1
        );
    }
    assert_eq!(
        mejiro_core_session_replayed_external(session, &mut out, 1),
        0
    );
    assert_eq!(out.event, events[0]);
    for i in 0..7 {
        assert_eq!(s.recording(i), Some(false));
        assert!(s.recorded(i).unwrap().is_empty());
        assert!(s.recorded_external(i).unwrap().is_empty());
    }
    assert_eq!(s.recording(7), None);
    assert!(s.replayed_external().is_empty());
    assert_eq!(mejiro_core_session_abort_recordings(session), 0);
    s.abort_recordings();
    assert_eq!(s.process("#-").unwrap().output.text.as_str(), "x");
}
