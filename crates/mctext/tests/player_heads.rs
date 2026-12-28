#![cfg(feature = "sprites")]

use mctext::{Font, MCText, PlayerHead, PlayerProfile, RenderOptions, Skins};

const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];

fn font() -> Font {
    Font::modern().unwrap()
}

fn face(font: &Font, head: PlayerHead, skins: Option<&Skins>) -> Vec<[u8; 4]> {
    let text = MCText::new().player_head(head).build();
    let options = RenderOptions::default().shadow(false).skins(skins);
    let image = font.render(&text, &options).unwrap();
    (0..8)
        .flat_map(|y| (0..8).map(move |x| (x, y)))
        .map(|(x, y)| {
            let index = ((y * image.width + x) * 4) as usize;
            image.pixels[index..index + 4].try_into().unwrap()
        })
        .collect()
}

fn textured(texture: &str) -> PlayerHead {
    PlayerHead::new(PlayerProfile::default().with_texture(texture))
}

fn skin(face: [u8; 4], hat: [u8; 4]) -> Vec<u8> {
    let mut pixels = vec![0u8; 64 * 64 * 4];
    let mut fill = |left: usize, color: [u8; 4]| {
        for y in 8..16 {
            for x in left..left + 8 {
                pixels[(y * 64 + x) * 4..][..4].copy_from_slice(&color);
            }
        }
    };
    fill(8, face);
    fill(40, hat);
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
fn the_hat_layer_draws_over_the_face_unless_turned_off() {
    let font = font();
    let mut skins = Skins::new();
    skins.add("Notch", &skin(RED, BLUE)).unwrap();
    assert!(
        face(&font, PlayerHead::named("Notch"), Some(&skins))
            .iter()
            .all(|p| *p == BLUE)
    );
    let bare = PlayerHead::named("Notch").with_hat(false);
    assert!(face(&font, bare, Some(&skins)).iter().all(|p| *p == RED));
}
