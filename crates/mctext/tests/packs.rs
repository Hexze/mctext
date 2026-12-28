#![cfg(feature = "font")]

use std::io::{Cursor, Write};

#[cfg(feature = "sprites")]
use mctext::Sprite;
use mctext::{AssetError, Font, FontOptions, Pack};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

const DEFAULT_FONT_PATH: &str = "assets/minecraft/font/default.json";
const NO_PROVIDERS: &[u8] = br#"{"providers":[]}"#;
const BLOCKS_ATLAS_PATH: &str = "assets/minecraft/atlases/blocks.json";
const ONE_SPRITE: &[u8] = br#"{"sources":[{"type":"single","resource":"block/a"}]}"#;
const SPRITE_PATH: &str = "assets/minecraft/textures/block/a.png";

fn zip(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    for (path, contents) in files {
        writer
            .start_file(*path, SimpleFileOptions::default())
            .unwrap();
        writer.write_all(contents).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

fn load(files: &[(&str, &[u8])]) -> Result<Font, AssetError> {
    Font::from_pack(&Pack::from_zip(&zip(files))?, FontOptions::default())
}

fn png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(&vec![255; (width * height * 4) as usize])
        .unwrap();
    bytes
}

#[cfg(feature = "sprites")]
#[test]
fn a_pack_that_overrides_some_files_keeps_the_built_in_rest() {
    let built_in = Font::modern().unwrap();
    let font = load(&[
        ("assets/minecraft/textures/font/ascii.png", &png(128, 128)),
        ("assets/minecraft/textures/block/fire_0.png", &png(16, 16)),
    ])
    .unwrap();
    let fire = Sprite::block("block/fire_0");
    let water = Sprite::block("block/water_still");
    assert_eq!(font.glyph('i').advance, 9.0);
    assert_eq!(font.glyph('É').advance, built_in.glyph('É').advance);
    assert_eq!(font.glyph('中').advance, built_in.glyph('中').advance);
    assert_eq!(font.sprite_period(&fire), 1);
    assert_eq!(font.sprite_period(&water), built_in.sprite_period(&water));
}

#[test]
fn truncated_sprites_are_errors_when_loaded() {
    let sprite = png(16, 16);
    let result = load(&[
        (DEFAULT_FONT_PATH, NO_PROVIDERS),
        (BLOCKS_ATLAS_PATH, ONE_SPRITE),
        (SPRITE_PATH, &sprite[..sprite.len() / 2]),
    ]);
    assert!(matches!(result, Err(AssetError::InvalidImage { .. })));
}
