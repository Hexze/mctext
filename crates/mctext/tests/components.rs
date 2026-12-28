use mctext::{
    ClickEvent, HoverEvent, ItemStack, JsonData, MCText, NamedColor, ParseError, PlayerHead,
    Sprite, Style, TextColor,
};
use serde_json::{Value, json};

const RED: Option<TextColor> = Some(TextColor::Named(NamedColor::Red));

fn parse(json: &str) -> MCText {
    MCText::parse_json(json).expect("valid component")
}

fn data(value: Value) -> JsonData {
    JsonData::parse(&value.to_string()).unwrap()
}

#[test]
fn children_inherit_every_style_field_unless_they_override_it() {
    let text = parse(
        r##"{"text":"a","color":"red","bold":true,"font":"minecraft:alt","insertion":"hi",
            "extra":[{"text":"b"},{"text":"c","bold":false,"color":"#123456"}]}"##,
    );
    let [a, b, c] = text.spans() else {
        panic!("three spans");
    };
    assert_eq!((a.color, a.style), (RED, Style::default().bold()));
    assert_eq!((b.color, b.style), (a.color, a.style));
    assert_eq!((&b.font, &b.insertion), (&a.font, &a.insertion));
    assert_eq!(c.color, TextColor::from_hex("#123456"));
    assert_eq!(
        (c.style, c.font.as_deref()),
        (Style::default(), Some("minecraft:alt"))
    );
}

#[cfg(feature = "lang")]
#[test]
fn arguments_keep_their_style_over_the_translation() {
    let text = parse(
        r#"{"translate":"multiplayer.player.joined","color":"yellow",
            "with":[{"text":"Alex","color":"red"}]}"#,
    );
    let colors: Vec<_> = text
        .spans()
        .iter()
        .map(|s| (s.text.as_str(), s.color.unwrap()))
        .collect();
    assert_eq!(
        colors,
        [
            ("Alex", NamedColor::Red.into()),
            (" joined the game", NamedColor::Yellow.into()),
        ]
    );
}

#[test]
fn events_from_before_1_21_5_read_the_same_as_current_ones() {
    let current = parse(
        r#"{"text":"x","click_event":{"action":"run_command","command":"/hub"},
            "hover_event":{"action":"show_text","value":"Go to the hub"}}"#,
    );
    let old = parse(
        r#"{"text":"x","clickEvent":{"action":"run_command","value":"/hub"},
            "hoverEvent":{"action":"show_text","value":"Go to the hub"}}"#,
    );
    assert_eq!(old, current);
    assert_eq!(
        current.spans()[0].click_event,
        Some(ClickEvent::RunCommand("/hub".into()))
    );
}

#[test]
fn nested_translation_arguments_cannot_grow_without_limit() {
    let mut component = json!("hi");
    for _ in 0..60 {
        component = json!({"translate":"x","fallback":"%1$s%1$s","with":[component]});
    }
    assert_eq!(
        MCText::parse_json(&component.to_string()),
        Err(ParseError::TooLarge)
    );
}

#[test]
fn everything_a_span_holds_round_trips() {
    let text = MCText::new()
        .span("tab\t, quote\" and \\")
        .color(NamedColor::Red)
        .italic()
        .underlined()
        .strikethrough()
        .obfuscated()
        .then("rest")
        .color((1, 2, 3))
        .shadow_color(0x4000_00FF)
        .font("minecraft:uniform")
        .insertion("/party accept")
        .click_event(ClickEvent::Custom {
            id: "mod:x".into(),
            payload: None,
        })
        .hover_event(HoverEvent::ShowItem(
            ItemStack::new("minecraft:stick")
                .with_count(2)
                .with_components(data(json!({"minecraft:rarity":"epic"}))),
        ))
        .then_sprite(Sprite::new("items", "item/diamond"))
        .then_player_head(PlayerHead::named("Notch").with_hat(false))
        .build();
    assert_eq!(parse(&text.to_json()), text);
}
