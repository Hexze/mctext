#![cfg(all(feature = "modern", feature = "legacy"))]

use mctext::Font;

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
    Font::modern().expect("bundled modern font loads")
}

fn legacy() -> Font {
    Font::legacy().expect("bundled legacy font loads")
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
fn modern_unifont_glyphs_are_half_scale_with_size_overrides() {
    let font = modern();
    let glyph = font.glyph('中');
    assert_eq!(glyph.advance, 9.0);
    let image = glyph.image.expect("unifont glyph is drawn");
    assert_eq!((image.width, image.height, image.scale), (16, 16, 0.5));
}

#[test]
fn legacy_unicode_glyphs_draw_with_fractional_advances() {
    let font = legacy();
    for (character, advance) in [('✫', 8.5), ('✓', 7.5), ('✥', 9.0)] {
        assert_eq!(font.glyph(character).advance, advance, "{character:?}");
    }
}
