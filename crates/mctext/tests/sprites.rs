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

#[cfg(feature = "sprites")]
mod textures {
    use mctext::font::DEFAULT_FONT;
    use mctext::{
        Font, FontOptions, GlyphImage, LayoutOptions, MCText, NamedColor, RenderOptions, Sprite,
        TextImage,
    };

    fn font() -> Font {
        Font::modern(DEFAULT_FONT, FontOptions::default()).unwrap()
    }

    fn pixels(image: &GlyphImage) -> Vec<[u8; 4]> {
        (0..image.height)
            .flat_map(|y| (0..image.width).map(move |x| (x, y)))
            .map(|(x, y)| image.pixel(x, y))
            .collect()
    }

    #[test]
    fn water_changes_frame_every_two_ticks() {
        let font = font();
        let water = Sprite::block("block/water_still");
        assert_eq!(font.sprite_period(&water), 32 * 2);
        let at = |tick| pixels(&font.sprite_image(&water, tick));
        assert_eq!(font.sprite_image(&water, 0).width, 16);
        assert_eq!(at(0), at(1));
        assert_ne!(at(0), at(2));
        assert_eq!(at(0), at(64));
    }

    #[test]
    fn fire_plays_its_listed_frames_and_loops() {
        let font = font();
        let fire = Sprite::block("block/fire_0");
        assert_eq!(font.sprite_period(&fire), 32);
        let at = |tick| pixels(&font.sprite_image(&fire, tick));
        assert_ne!(at(0), at(16));
        assert_eq!(at(5), at(5 + 32));
    }

    #[test]
    fn interpolated_sprites_blend_between_frames() {
        let font = font();
        let prismarine = Sprite::block("block/prismarine");
        let (first, second) = (
            pixels(&font.sprite_image(&prismarine, 0)),
            pixels(&font.sprite_image(&prismarine, 300)),
        );
        let halfway = pixels(&font.sprite_image(&prismarine, 150));
        for ((a, b), mid) in first.iter().zip(&second).zip(&halfway) {
            for channel in 0..4 {
                let expected =
                    ((f32::from(a[channel]) + f32::from(b[channel])) / 2.0).round() as u8;
                assert_eq!(mid[channel], expected);
            }
        }
        assert_ne!(first, second);
    }

    #[test]
    fn still_sprites_never_change() {
        let font = font();
        let stone = Sprite::block("block/stone");
        assert_eq!(font.sprite_period(&stone), 1);
        assert_eq!(
            pixels(&font.sprite_image(&stone, 0)),
            pixels(&font.sprite_image(&stone, 999))
        );
    }

    #[test]
    fn item_sprites_come_from_the_items_atlas() {
        let font = font();
        let diamond = Sprite::new("items", "item/diamond");
        assert!(font.sprites().any(|sprite| *sprite == diamond));
        assert!(
            !font
                .sprites()
                .any(|sprite| *sprite == Sprite::block("item/diamond"))
        );
    }

    #[test]
    fn unknown_sprites_show_the_missing_texture() {
        let font = font();
        let image = font.sprite_image(&Sprite::block("block/not_a_block"), 0);
        assert_eq!((image.width, image.height), (16, 16));
        assert_eq!(image.pixel(0, 0), [0, 0, 0, 255]);
        assert_eq!(image.pixel(8, 0), [0xF8, 0, 0xF8, 255]);
        assert_eq!(image.pixel(0, 8), [0xF8, 0, 0xF8, 255]);
        assert_eq!(image.pixel(8, 8), [0, 0, 0, 255]);
    }

    #[test]
    fn every_bundled_sprite_decodes() {
        let font = font();
        let sprites: Vec<&Sprite> = font.sprites().collect();
        assert!(sprites.len() > 2000);
        for sprite in sprites {
            let image = font.sprite_image(sprite, 0);
            image.pixel(image.width - 1, image.height - 1);
        }
    }

    #[cfg(feature = "legacy")]
    #[test]
    fn the_legacy_font_has_no_sprites() {
        assert_eq!(Font::legacy().unwrap().sprites().count(), 0);
    }

    fn render(font: &Font, text: &MCText, tick: u32, shadow: bool) -> TextImage {
        let layout = font.layout(text, &LayoutOptions::default());
        let options = RenderOptions {
            shadow,
            tick,
            ..RenderOptions::default()
        };
        font.render_image(&layout, &options)
    }

    fn image_pixel(image: &TextImage, x: u32, y: u32) -> [u8; 4] {
        let index = ((y * image.width + x) * 4) as usize;
        image.pixels[index..index + 4].try_into().unwrap()
    }

    #[test]
    fn sprites_advance_eight_units() {
        let font = font();
        let text = MCText::new()
            .span("A")
            .then_sprite(Sprite::block("block/stone"))
            .then("B")
            .build();
        let layout = font.layout(&text, &LayoutOptions::default());
        let xs: Vec<f32> = layout.glyphs.iter().map(|g| g.x).collect();
        assert_eq!(xs, [0.0, 6.0, 14.0]);
        assert_eq!(layout.width, 20.0);
    }

    #[test]
    fn sprites_draw_as_eight_unit_squares_rising_one_unit() {
        let font = font();
        let stone = Sprite::block("block/stone");
        let image = render(
            &font,
            &MCText::new().sprite(stone.clone()).build(),
            0,
            false,
        );
        assert_eq!((image.width, image.height), (8, 10));
        let texture = font.sprite_image(&stone, 0);
        for y in 0..8 {
            for x in 0..8 {
                assert_eq!(
                    image_pixel(&image, x, y),
                    texture.pixel(2 * x + 1, 2 * y + 1)
                );
            }
        }
    }

    #[test]
    fn text_color_tints_sprites() {
        let font = font();
        let stone = Sprite::block("block/stone");
        let image = render(
            &font,
            &MCText::new()
                .sprite(stone.clone())
                .color(NamedColor::Red)
                .build(),
            0,
            false,
        );
        let texel = font.sprite_image(&stone, 0).pixel(1, 1);
        let (r, g, b) = NamedColor::Red.rgb();
        let tint = |channel: u8, color: u8| (u16::from(channel) * u16::from(color) / 255) as u8;
        assert_eq!(
            image_pixel(&image, 0, 0),
            [
                tint(texel[0], r),
                tint(texel[1], g),
                tint(texel[2], b),
                texel[3]
            ]
        );
    }

    #[test]
    fn the_tick_picks_the_animation_frame() {
        let font = font();
        let water = MCText::new()
            .sprite(Sprite::block("block/water_still"))
            .build();
        assert_ne!(
            render(&font, &water, 0, true).pixels,
            render(&font, &water, 2, true).pixels
        );
        assert_eq!(
            render(&font, &water, 0, true).pixels,
            render(&font, &water, 64, true).pixels
        );
    }

    #[test]
    fn animation_period_covers_every_sprite() {
        let font = font();
        let text = MCText::new()
            .sprite(Sprite::block("block/water_still"))
            .then_sprite(Sprite::block("block/fire_0"))
            .then_sprite(Sprite::block("block/stone"))
            .build();
        let layout = font.layout(&text, &LayoutOptions::default());
        assert_eq!(font.animation_period(&layout), 64);
        let plain = font.layout(&MCText::parse("still"), &LayoutOptions::default());
        assert_eq!(font.animation_period(&plain), 1);
    }
}
