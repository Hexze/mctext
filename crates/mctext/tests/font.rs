#![cfg(all(feature = "modern", feature = "legacy"))]

use mctext::font::{ALT_FONT, DEFAULT_FONT, ILLAGER_ALT_FONT, UNIFORM_FONT};
use mctext::{Font, FontOptions, GlyphImage};

const SHARED_ADVANCES: &[(char, f32)] = &[
    (' ', 4.0),
    ('!', 2.0),
    (',', 2.0),
    ('.', 2.0),
    (':', 2.0),
    (';', 2.0),
    ('|', 2.0),
    ('i', 2.0),
    ('`', 3.0),
    ('l', 3.0),
    ('[', 4.0),
    (']', 4.0),
    ('I', 4.0),
    ('t', 4.0),
    ('<', 5.0),
    ('>', 5.0),
    ('f', 5.0),
    ('k', 5.0),
    ('@', 7.0),
    ('A', 6.0),
    ('m', 6.0),
    ('0', 6.0),
];

const LEGACY_ONLY_ADVANCES: &[(char, f32)] = &[
    ('\'', 3.0),
    ('"', 5.0),
    ('*', 5.0),
    ('(', 5.0),
    (')', 5.0),
    ('{', 5.0),
    ('}', 5.0),
];

const MODERN_ONLY_ADVANCES: &[(char, f32)] = &[
    ('\'', 2.0),
    ('"', 4.0),
    ('*', 4.0),
    ('(', 4.0),
    (')', 4.0),
    ('{', 4.0),
    ('}', 4.0),
];

fn modern() -> Font {
    Font::modern(DEFAULT_FONT, FontOptions::default()).expect("bundled modern font loads")
}

fn legacy() -> Font {
    Font::legacy().expect("bundled legacy font loads")
}

fn drawn_pixels(image: &GlyphImage) -> usize {
    (0..image.height)
        .flat_map(|y| (0..image.width).map(move |x| (x, y)))
        .filter(|&(x, y)| image.pixel(x, y)[3] != 0)
        .count()
}

#[test]
fn modern_ascii_matches_vanilla_advances() {
    let font = modern();
    for &(character, advance) in SHARED_ADVANCES.iter().chain(MODERN_ONLY_ADVANCES) {
        assert_eq!(font.glyph(character).advance, advance, "{character:?}");
    }
}

#[test]
fn legacy_ascii_matches_vanilla_advances() {
    let font = legacy();
    for &(character, advance) in SHARED_ADVANCES.iter().chain(LEGACY_ONLY_ADVANCES) {
        assert_eq!(font.glyph(character).advance, advance, "{character:?}");
    }
}

#[test]
fn space_has_no_image() {
    assert!(modern().glyph(' ').image.is_none());
    assert!(legacy().glyph(' ').image.is_none());
}

#[test]
fn ascii_glyphs_have_pixels() {
    for font in [modern(), legacy()] {
        let image = font.glyph('A').image.expect("A is drawn");
        assert_eq!((image.top, image.scale), (0.0, 1.0));
        assert!(drawn_pixels(&image) > 0);
    }
}

#[test]
fn modern_unifont_applies_size_overrides() {
    let font = modern();
    let glyph = font.glyph('中');
    assert_eq!(glyph.advance, 9.0);
    let image = glyph.image.expect("unifont glyph is drawn");
    assert_eq!((image.width, image.height, image.scale), (16, 16, 0.5));
}

#[test]
fn modern_tall_accented_glyphs_rise_above_the_line() {
    let font = modern();
    let image = font.glyph('É').image.expect("É is drawn");
    assert_eq!(image.top, -3.0);
    assert_eq!(image.height as f32 * image.scale, 12.0);
}

#[test]
fn modern_missing_glyph_is_an_outlined_box() {
    let font = modern();
    let glyph = font.glyph('\u{10FFFD}');
    assert_eq!(glyph.advance, 6.0);
    let image = glyph.image.expect("missing glyph is drawn");
    assert_eq!((image.width, image.height), (5, 8));
    assert_eq!(drawn_pixels(&image), 2 * 5 + 2 * 6);
}

#[test]
fn modern_uniform_option_draws_everything_with_unifont() {
    let options = FontOptions {
        uniform: true,
        ..FontOptions::default()
    };
    let font = Font::modern(DEFAULT_FONT, options).unwrap();
    assert_eq!(font.glyph('A').image.unwrap().scale, 0.5);
}

#[test]
fn modern_special_fonts_load() {
    for id in [UNIFORM_FONT, ALT_FONT, ILLAGER_ALT_FONT] {
        let font = Font::modern(id, FontOptions::default()).unwrap();
        assert!(font.glyph('a').image.is_some(), "{id}");
    }
}

#[test]
fn modern_japanese_variants_load() {
    let options = FontOptions {
        japanese_variants: true,
        ..FontOptions::default()
    };
    let font = Font::modern(DEFAULT_FONT, options).unwrap();
    assert_eq!(font.glyph('中').advance, 9.0);
}

#[test]
fn legacy_unicode_glyphs_draw_with_fractional_advances() {
    let font = legacy();
    for (character, advance) in [
        ('✫', 8.5),
        ('✪', 8.5),
        ('⚝', 8.5),
        ('✭', 8.5),
        ('✓', 7.5),
        ('✥', 9.0),
    ] {
        let glyph = font.glyph(character);
        assert_eq!(glyph.advance, advance, "{character:?}");
        assert!(drawn_pixels(&glyph.image.unwrap()) > 0);
    }
}

#[test]
fn legacy_measures_wide_unicode_glyphs_as_full_cells() {
    let font = legacy();
    assert_eq!(font.glyph('✫').measured_advance, 9.0);
    assert_eq!(font.glyph('✓').measured_advance, 9.0);
    assert_eq!(font.glyph('A').measured_advance, 6.0);
}

#[test]
fn legacy_characters_without_glyphs_take_no_space() {
    let font = legacy();
    let glyph = font.glyph('\u{1F600}');
    assert_eq!(glyph.advance, 0.0);
    assert!(glyph.image.is_none());
}
