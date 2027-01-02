use mejiro_engine::{
    Context, Error, Key, Mode, Output, RuleKind, Session, State, TEXT_CAPACITY, render,
};

#[test]
fn literal_n_and_q_survive_dictionary_and_override_rendering() {
    let mut session = Session::<2>::new();
    session
        .set_rule(RuleKind::User, "KA-", "QMKとNISA", "", Context::Unknown)
        .unwrap();
    session.process("#-*").unwrap();
    let event = session.process("KA-").unwrap();
    assert_eq!(event.output.text.as_str(), "QMKtoNISA");
    for (input, expected) in [
        ("NASA Qkey Q&A", "NASA Qkey Q&A"),
        ("んQんNっQっN", "nnQnnNltsuQltsuN"),
        ("NきゃっかQしんじん", "NkyakkaQshinjinn"),
        ("っかんかんやっちゃ", "kkankannyaccha"),
    ] {
        let event = session.process_override(input).unwrap();
        assert_eq!(event.output.text.as_str(), expected, "{input}");
    }
}

#[test]
fn pending_small_tsu_and_keyboard_offsets_respect_literal_boundaries() {
    let mut state = State::default();
    state.mode = Mode::Romaji;
    let mut output = Output::new();
    output.push_text("Qっ").unwrap();
    render(&mut output, &mut state).unwrap();
    assert_eq!(output.text.as_str(), "Q");
    assert!(state.pending_sokuon());

    let mut output = Output::new();
    output.push_text("Nん").unwrap();
    output.push_key(Key::Return).unwrap();
    output.push_text("Qきゅう").unwrap();
    render(&mut output, &mut state).unwrap();
    assert_eq!(output.text.as_str(), "ltsuNnnQkyuu");
    assert_eq!(output.operations()[0].byte_offset, "ltsuNnn".len());
    assert!(!state.pending_sokuon());
}

#[test]
fn full_length_literal_does_not_expand_and_overflow_preserves_input() {
    let mut state = State::default();
    state.mode = Mode::Romaji;
    let literal = "NQ".repeat(TEXT_CAPACITY / 2);
    let mut output = Output::new();
    output.push_text(&literal).unwrap();
    render(&mut output, &mut state).unwrap();
    assert_eq!(output.text.as_str(), literal);

    let mut output = Output::new();
    output.push_text(&literal[3..]).unwrap();
    output.push_text("っ").unwrap();
    output.push_key(Key::Return).unwrap();
    let before = (output, state);
    assert_eq!(render(&mut output, &mut state), Err(Error::Capacity));
    assert_eq!((output, state), before);
}
