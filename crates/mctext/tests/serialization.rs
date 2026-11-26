use mctext::{
    LegacyError, MCText, NamedColor, Style, TextColor, to_json, try_parse_json_component,
};

type StyledChar = (char, Option<TextColor>, Style);

fn styled_chars(text: &MCText) -> Vec<StyledChar> {
    text.spans()
        .iter()
        .flat_map(|span| span.text.chars().map(|ch| (ch, span.color, span.style)))
        .collect()
}

fn assert_legacy_round_trip(text: &MCText) {
    let legacy = text.to_legacy().expect("text uses only named colors");
    let reparsed = MCText::parse(&legacy);
    assert_eq!(
        styled_chars(&reparsed),
        styled_chars(text),
        "legacy: {legacy:?}"
    );
}

fn assert_json_round_trip(text: &MCText) {
    let json = to_json(text);
    let reparsed = try_parse_json_component(&json).expect("to_json output parses");
    assert_eq!(styled_chars(&reparsed), styled_chars(text), "json: {json}");
}

fn mixed_text() -> MCText {
    MCText::new()
        .span("Bold red ")
        .color(NamedColor::Red)
        .bold()
        .then("plain ")
        .then("red again ")
        .color(NamedColor::Red)
        .then("italic red ")
        .color(NamedColor::Red)
        .italic()
        .then("all styles")
        .color(NamedColor::Aqua)
        .bold()
        .italic()
        .underlined()
        .strikethrough()
        .obfuscated()
        .then(" uncolored bold")
        .bold()
        .build()
}

#[test]
fn legacy_round_trips_style_changes() {
    assert_legacy_round_trip(&mixed_text());
}

#[test]
fn legacy_clears_style_when_dropping_to_plain() {
    let text = MCText::new().span("A").bold().then("B").build();
    assert_legacy_round_trip(&text);
}

#[test]
fn legacy_rejects_rgb_colors() {
    let color = TextColor::Rgb {
        r: 250,
        g: 80,
        b: 80,
    };
    let text = MCText::new().span("x").color(color).build();
    assert_eq!(text.to_legacy(), Err(LegacyError::RgbColor(color)));
}

#[test]
fn json_round_trips_mixed_text() {
    let mut text = mixed_text();
    text += MCText::new().span(" hex").color((18, 52, 86)).build();
    assert_json_round_trip(&text);
}

#[test]
fn json_escapes_control_characters() {
    let text = MCText::new()
        .span("tab\there, cr\r, bell\u{7}, quote\" and \\")
        .build();
    assert_json_round_trip(&text);
}

#[test]
fn json_parses_format_codes_inside_text() {
    let text = try_parse_json_component(r#"{"text":"§lHi"}"#).unwrap();
    assert_eq!(text.plain_text(), "Hi");
    assert!(text.spans()[0].style.bold);
}

#[test]
fn json_lone_format_code_produces_no_text() {
    let text = try_parse_json_component(r#"{"text":"§l"}"#).unwrap();
    assert_eq!(text.plain_text(), "");
}

#[test]
fn json_reset_code_returns_to_component_style() {
    let text = try_parse_json_component(r#"{"text":"a§lb§rc","color":"red"}"#).unwrap();
    let c = styled_chars(&text);
    let red = Some(TextColor::Named(NamedColor::Red));
    assert_eq!(c[2], ('c', red, Style::default()));
}

#[test]
fn json_color_code_clears_component_formatting() {
    let text = try_parse_json_component(r#"{"text":"a§cb","bold":true}"#).unwrap();
    let c = styled_chars(&text);
    assert_eq!(c[0], ('a', None, Style::default().bold()));
    assert_eq!(
        c[1],
        (
            'b',
            Some(TextColor::Named(NamedColor::Red)),
            Style::default()
        )
    );
}

#[test]
fn hex_color_with_multibyte_characters_is_rejected() {
    assert_eq!(TextColor::from_hex("#aéaaa"), None);
    assert!(try_parse_json_component(r##"{"text":"x","color":"#aéaaa"}"##).is_ok());
}

#[test]
fn json_array_elements_inherit_from_the_first() {
    let text = try_parse_json_component(
        r#"[{"text":"a","color":"red","bold":true},"b",{"text":"c","bold":false}]"#,
    )
    .unwrap();
    let c = styled_chars(&text);
    let red = Some(TextColor::Named(NamedColor::Red));
    assert_eq!(c[1], ('b', red, Style::default().bold()));
    assert_eq!(c[2], ('c', red, Style::default()));
}
