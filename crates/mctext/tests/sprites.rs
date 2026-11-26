use mctext::{
    LegacyError, MCText, NamedColor, OBJECT_PLACEHOLDER, Sprite, TextColor, to_json,
    try_parse_json_component,
};

fn sprites(text: &MCText) -> Vec<Option<Sprite>> {
    text.spans()
        .iter()
        .map(|span| span.sprite.clone())
        .collect()
}

#[test]
fn shorthand_sprite_defaults_to_the_blocks_atlas() {
    let text = try_parse_json_component(r#"{"sprite":"minecraft:block/water_still"}"#).unwrap();
    assert_eq!(
        sprites(&text),
        [Some(Sprite::new(
            "minecraft:blocks",
            "minecraft:block/water_still"
        ))]
    );
    assert_eq!(text.plain_text(), OBJECT_PLACEHOLDER.to_string());
}

#[test]
fn explicit_atlas_sprites_keep_their_atlas_and_style() {
    let json =
        r#"{"object":"atlas","atlas":"items","sprite":"item/diamond","color":"aqua","bold":true}"#;
    let text = try_parse_json_component(json).unwrap();
    let span = &text.spans()[0];
    assert_eq!(
        span.sprite,
        Some(Sprite::new("minecraft:items", "minecraft:item/diamond"))
    );
    assert_eq!(span.color, Some(TextColor::Named(NamedColor::Aqua)));
    assert!(span.style.bold);
}

#[test]
fn sprite_children_follow_the_sprite() {
    let json = r#"{"sprite":"block/fire_0","color":"gold","extra":[" hot"]}"#;
    let text = try_parse_json_component(json).unwrap();
    assert_eq!(text.spans().len(), 2);
    assert_eq!(text.spans()[1].text, " hot");
    assert_eq!(
        text.spans()[1].color,
        Some(TextColor::Named(NamedColor::Gold))
    );
}

#[test]
fn player_objects_show_their_fallback() {
    let json = r#"{"object":"player","player":{"name":"Notch"},"fallback":{"text":"[Notch]"}}"#;
    let text = try_parse_json_component(json).unwrap();
    assert_eq!(text.plain_text(), "[Notch]");
    assert!(text.spans().iter().all(|span| span.sprite.is_none()));
}

#[test]
fn player_objects_without_fallback_show_nothing() {
    let text = try_parse_json_component(r#"{"player":{"name":"Notch"}}"#).unwrap();
    assert_eq!(text.plain_text(), "");
}

#[test]
fn sprites_round_trip_through_json() {
    let text = MCText::new()
        .sprite(Sprite::block("block/water_still"))
        .color(NamedColor::Blue)
        .then(" water ")
        .then_sprite(Sprite::new("items", "item/diamond"))
        .build();
    let reparsed = try_parse_json_component(&to_json(&text)).unwrap();
    assert_eq!(reparsed, text);
}

#[test]
fn legacy_codes_cannot_hold_sprites() {
    let sprite = Sprite::block("block/fire_0");
    let text = MCText::new().sprite(sprite.clone()).build();
    assert_eq!(text.to_legacy(), Err(LegacyError::Sprite(sprite)));
}
