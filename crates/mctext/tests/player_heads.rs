use mctext::{
    MCText, NamedColor, OBJECT_PLACEHOLDER, PlayerHead, PlayerProfile, ProfileProperty, TextObject,
    Uuid, to_json, try_parse_json_component,
};

const NOTCH_ID: &str = "069a79f4-44e9-4726-a5be-fca90e38aaf5";

fn head(json: &str) -> PlayerHead {
    let text = try_parse_json_component(json).unwrap();
    match text.spans()[0].object.clone() {
        Some(TextObject::PlayerHead(head)) => head,
        other => panic!("expected a player head, got {other:?}"),
    }
}

#[test]
fn a_name_alone_is_a_profile() {
    let head = head(r#"{"player":"Notch"}"#);
    assert_eq!(head.profile.name.as_deref(), Some("Notch"));
    assert_eq!(head.profile.id, None);
    assert!(head.hat);
}

#[test]
fn full_profiles_keep_id_properties_texture_and_hat() {
    let json = r#"{"object":"player","hat":false,"player":{
        "name":"Notch",
        "id":[110787060,1156138790,-1514210135,238594805],
        "properties":[{"name":"textures","value":"abc","signature":"sig"}],
        "texture":"minecraft:entity/player/wide/steve"}}"#;
    let head = head(json);
    assert!(!head.hat);
    assert_eq!(head.profile.id, Some(Uuid::parse(NOTCH_ID).unwrap()));
    assert_eq!(
        head.profile.properties,
        [ProfileProperty {
            name: "textures".to_string(),
            value: "abc".to_string(),
            signature: Some("sig".to_string()),
        }]
    );
    assert_eq!(
        head.profile.texture.as_deref(),
        Some("minecraft:entity/player/wide/steve")
    );
}

#[test]
fn ids_may_be_written_as_strings() {
    let json = format!(r#"{{"player":{{"id":"{NOTCH_ID}"}}}}"#);
    assert_eq!(head(&json).profile.id, Some(Uuid::parse(NOTCH_ID).unwrap()));
}

#[test]
fn uuids_parse_with_or_without_hyphens() {
    let plain = NOTCH_ID.replace('-', "");
    assert_eq!(Uuid::parse(&plain), Uuid::parse(NOTCH_ID));
    assert_eq!(Uuid::parse(NOTCH_ID).unwrap().to_string(), NOTCH_ID);
    assert_eq!(Uuid::parse("not-a-uuid"), None);
}

#[test]
fn heads_are_one_placeholder_character() {
    let text = try_parse_json_component(r#"{"player":"Notch","color":"red"}"#).unwrap();
    assert_eq!(text.plain_text(), OBJECT_PLACEHOLDER.to_string());
    assert_eq!(text.spans()[0].color, Some(NamedColor::Red.into()));
}

#[test]
fn heads_round_trip_through_json() {
    let profile = PlayerProfile {
        id: Uuid::parse(NOTCH_ID),
        properties: vec![ProfileProperty {
            name: "textures".to_string(),
            value: "abc".to_string(),
            signature: None,
        }],
        ..PlayerProfile::named("Notch")
    };
    let text = MCText::new()
        .player_head(PlayerHead::named("jeb_"))
        .then(" and ")
        .then_player_head(PlayerHead {
            profile,
            hat: false,
        })
        .build();
    assert_eq!(try_parse_json_component(&to_json(&text)).unwrap(), text);
}

#[test]
fn unknown_object_types_show_their_fallback() {
    let json = r#"{"object":"hologram","fallback":{"text":"[?]"}}"#;
    assert_eq!(try_parse_json_component(json).unwrap().plain_text(), "[?]");
}

#[cfg(feature = "sprites")]
mod rendering {
    use super::NOTCH_ID;
    use mctext::font::DEFAULT_FONT;
    use mctext::{
        Font, FontOptions, LayoutOptions, MCText, PlayerHead, PlayerProfile, RenderOptions, Skins,
        Uuid,
    };

    const RED: [u8; 4] = [255, 0, 0, 255];
    const BLUE: [u8; 4] = [0, 0, 255, 255];

    fn font() -> Font {
        Font::modern(DEFAULT_FONT, FontOptions::default()).unwrap()
    }

    /// The 8×8 face a head draws, at scale 1 without a shadow.
    fn face(font: &Font, head: PlayerHead, skins: Option<&Skins>) -> Vec<[u8; 4]> {
        let layout = font.layout(
            &MCText::new().player_head(head).build(),
            &LayoutOptions::default(),
        );
        let options = RenderOptions {
            shadow: false,
            skins,
            ..RenderOptions::default()
        };
        let image = font.render_image(&layout, &options);
        (0..8)
            .flat_map(|y| (0..8).map(move |x| (x, y)))
            .map(|(x, y)| {
                let index = ((y * image.width + x) * 4) as usize;
                image.pixels[index..index + 4].try_into().unwrap()
            })
            .collect()
    }

    fn textured(texture: &str) -> PlayerHead {
        PlayerHead {
            profile: PlayerProfile {
                texture: Some(texture.to_string()),
                ..PlayerProfile::default()
            },
            hat: true,
        }
    }

    fn with_id(id: &str) -> PlayerHead {
        PlayerHead {
            profile: PlayerProfile {
                id: Uuid::parse(id),
                ..PlayerProfile::default()
            },
            hat: true,
        }
    }

    /// A pre-1.8 64×32 skin whose whole hat area is opaque black, like Notch's.
    fn old_skin_with_solid_hat_area(face: [u8; 4]) -> Vec<u8> {
        let mut pixels = vec![0u8; 64 * 32 * 4];
        for y in 0..32 {
            for x in 0..64 {
                let color = match (x, y) {
                    (32.., _) => [0, 0, 0, 255],
                    (8..16, 8..16) => face,
                    _ => [0, 0, 0, 0],
                };
                pixels[(y * 64 + x) * 4..][..4].copy_from_slice(&color);
            }
        }
        encode_png(64, 32, &pixels)
    }

    /// A 64×64 skin with a solid face, and a hat layer when given.
    fn skin(face: [u8; 4], hat: Option<[u8; 4]>) -> Vec<u8> {
        let mut pixels = vec![0u8; 64 * 64 * 4];
        let mut fill = |left: usize, color: [u8; 4]| {
            for y in 8..16 {
                for x in left..left + 8 {
                    pixels[(y * 64 + x) * 4..][..4].copy_from_slice(&color);
                }
            }
        };
        fill(8, face);
        if let Some(hat) = hat {
            fill(40, hat);
        }
        encode_png(64, 64, &pixels)
    }

    fn encode_png(width: u32, height: u32, pixels: &[u8]) -> Vec<u8> {
        let mut png_bytes = Vec::new();
        let mut encoder = png::Encoder::new(&mut png_bytes, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder
            .write_header()
            .unwrap()
            .write_image_data(pixels)
            .unwrap();
        png_bytes
    }

    #[test]
    fn offline_uuids_match_the_game() {
        let expected = Uuid::parse("b50ad385-829d-3141-a216-7e7d7539ba7f");
        assert_eq!(Some(Uuid::offline_player("Notch")), expected);
    }

    #[test]
    fn named_players_get_the_default_skin_for_their_offline_uuid() {
        let font = font();
        for (name, skin) in [
            ("Notch", "slim/makena"),
            ("jeb_", "slim/ari"),
            ("Steve", "wide/efe"),
        ] {
            let texture = format!("minecraft:entity/player/{skin}");
            assert_eq!(
                face(&font, PlayerHead::named(name), None),
                face(&font, textured(&texture), None),
                "{name}"
            );
        }
    }

    #[test]
    fn players_with_ids_get_the_default_skin_for_that_id() {
        let font = font();
        let alex = face(&font, textured("entity/player/slim/alex"), None);
        assert_eq!(face(&font, with_id(NOTCH_ID), None), alex);
        assert_eq!(
            face(&font, with_id("853c80ef-3c37-49fd-aa49-938b674adae6"), None),
            face(&font, textured("entity/player/slim/ari"), None)
        );
        assert_ne!(alex, face(&font, textured("entity/player/slim/ari"), None));
    }

    #[test]
    fn supplied_skins_match_names_regardless_of_case() {
        let font = font();
        let mut skins = Skins::new();
        skins.insert_name("notch", &skin(RED, None)).unwrap();
        assert!(
            face(&font, PlayerHead::named("Notch"), Some(&skins))
                .iter()
                .all(|p| *p == RED)
        );
    }

    #[test]
    fn supplied_skins_by_id_win_over_names() {
        let font = font();
        let mut skins = Skins::new();
        skins.insert_name("Notch", &skin(RED, None)).unwrap();
        skins
            .insert_id(Uuid::parse(NOTCH_ID).unwrap(), &skin(BLUE, None))
            .unwrap();
        let head = PlayerHead {
            profile: PlayerProfile {
                id: Uuid::parse(NOTCH_ID),
                ..PlayerProfile::named("Notch")
            },
            hat: true,
        };
        assert!(face(&font, head, Some(&skins)).iter().all(|p| *p == BLUE));
    }

    #[test]
    fn the_hat_layer_draws_over_the_face_unless_turned_off() {
        let font = font();
        let mut skins = Skins::new();
        skins.insert_name("Notch", &skin(RED, Some(BLUE))).unwrap();
        assert!(
            face(&font, PlayerHead::named("Notch"), Some(&skins))
                .iter()
                .all(|p| *p == BLUE)
        );
        let bare = PlayerHead {
            hat: false,
            ..PlayerHead::named("Notch")
        };
        assert!(face(&font, bare, Some(&skins)).iter().all(|p| *p == RED));
    }

    #[test]
    fn a_component_texture_wins_over_supplied_skins() {
        let font = font();
        let mut skins = Skins::new();
        skins.insert_name("Notch", &skin(RED, None)).unwrap();
        let head = PlayerHead {
            profile: PlayerProfile {
                texture: Some("entity/player/wide/steve".to_string()),
                ..PlayerProfile::named("Notch")
            },
            hat: true,
        };
        assert_eq!(
            face(&font, head, Some(&skins)),
            face(&font, textured("entity/player/wide/steve"), None)
        );
    }

    #[test]
    fn images_that_are_not_skins_are_rejected() {
        let png_bytes = encode_png(16, 16, &[0; 16 * 16 * 4]);
        assert!(Skins::new().insert_name("Notch", &png_bytes).is_err());
    }

    #[test]
    fn old_skins_with_a_solid_hat_area_draw_no_hat() {
        let font = font();
        let mut skins = Skins::new();
        skins
            .insert_name("Notch", &old_skin_with_solid_hat_area(RED))
            .unwrap();
        assert!(
            face(&font, PlayerHead::named("Notch"), Some(&skins))
                .iter()
                .all(|p| *p == RED)
        );
    }

    #[test]
    fn supplied_faces_are_drawn_opaque() {
        let font = font();
        let mut skins = Skins::new();
        skins
            .insert_name("Notch", &skin([255, 0, 0, 40], None))
            .unwrap();
        assert!(
            face(&font, PlayerHead::named("Notch"), Some(&skins))
                .iter()
                .all(|p| *p == RED)
        );
    }

    #[test]
    fn only_standard_skin_sizes_are_accepted() {
        let png_bytes = encode_png(128, 128, &[0; 128 * 128 * 4]);
        assert!(Skins::new().insert_name("Notch", &png_bytes).is_err());
    }
}
