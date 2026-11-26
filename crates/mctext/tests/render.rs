#![cfg(all(feature = "modern", feature = "legacy"))]

use mctext::font::{
    Canvas, DEFAULT_FONT, LINE_HEIGHT, LayoutOptions, RenderOptions, Sampling, TextAlign,
    TextLayout,
};
use mctext::{Font, FontOptions, MCText, NamedColor};

const CANVAS_SIZE: u32 = 32;
const ORIGIN: f32 = 4.0;

fn modern() -> Font {
    Font::modern(DEFAULT_FONT, FontOptions::default()).unwrap()
}

fn legacy() -> Font {
    Font::legacy().unwrap()
}

fn layout(font: &Font, text: &str) -> TextLayout {
    font.layout(&MCText::parse(text), &LayoutOptions::default())
}

fn render(font: &Font, text: &str, (x, y, options): (f32, f32, RenderOptions)) -> Vec<u8> {
    let mut pixels = vec![0; (CANVAS_SIZE * CANVAS_SIZE * 4) as usize];
    let mut canvas = Canvas::new(&mut pixels, CANVAS_SIZE, CANVAS_SIZE);
    font.render(&layout(font, text), &mut canvas, x, y, &options);
    pixels
}

fn at(x: f32, y: f32, scale: f32, shadow: bool) -> (f32, f32, RenderOptions<'static>) {
    let options = RenderOptions {
        scale,
        shadow,
        sampling: Sampling::Nearest,
        ..RenderOptions::default()
    };
    (x, y, options)
}

fn pixel(pixels: &[u8], x: u32, y: u32) -> [u8; 4] {
    let index = ((y * CANVAS_SIZE + x) * 4) as usize;
    pixels[index..index + 4].try_into().unwrap()
}

fn glyph_alpha(font: &Font, character: char, x: u32, y: u32) -> u8 {
    font.glyph(character).image.unwrap().pixel(x, y)[3]
}

#[test]
fn layout_width_sums_advances_and_bold_adds_one_each() {
    let font = modern();
    assert_eq!(layout(&font, "Hi").width, 6.0 + 2.0);
    assert_eq!(layout(&font, "§lHi").width, 7.0 + 3.0);
}

#[test]
fn legacy_layout_measures_with_the_game_width_but_draws_with_the_fractional_one() {
    let font = legacy();
    let laid_out = layout(&font, "✫A");
    assert_eq!(laid_out.width, 9.0 + 6.0);
    assert_eq!(laid_out.glyphs[1].x, 8.5);
}

#[test]
fn newlines_and_wrapping_make_lines() {
    let font = modern();
    let options = LayoutOptions {
        max_width: Some(20.0),
        ..LayoutOptions::default()
    };
    let laid_out = font.layout(&MCText::parse("aaa bbb\nc"), &options);
    let lines: Vec<String> = [0.0, LINE_HEIGHT, 2.0 * LINE_HEIGHT]
        .iter()
        .map(|&y| {
            laid_out
                .glyphs
                .iter()
                .filter(|g| g.y == y)
                .map(|g| g.character)
                .collect()
        })
        .collect();
    assert_eq!(lines, ["aaa", "bbb", "c"]);
    assert_eq!(laid_out.height, 3.0 * LINE_HEIGHT);
}

#[test]
fn words_wider_than_the_line_break_mid_word() {
    let options = LayoutOptions {
        max_width: Some(12.0),
        ..LayoutOptions::default()
    };
    let laid_out = modern().layout(&MCText::parse("abcde"), &options);
    assert_eq!(laid_out.height, 3.0 * LINE_HEIGHT);
}

#[test]
fn centered_lines_are_offset_by_whole_units() {
    let options = LayoutOptions {
        align: TextAlign::Center,
        ..LayoutOptions::default()
    };
    let laid_out = modern().layout(&MCText::parse("AAA\ni"), &options);
    let i = laid_out.glyphs.iter().find(|g| g.character == 'i').unwrap();
    assert_eq!(i.x, 8.0);
}

#[test]
fn modern_effects_start_one_unit_early() {
    let laid_out = layout(&modern(), "§n§mA");
    let tops: Vec<(f32, f32, f32, f32)> = laid_out
        .effects
        .iter()
        .map(|e| (e.left, e.top, e.right, e.bottom))
        .collect();
    assert_eq!(tops, [(-1.0, 3.5, 6.0, 4.5), (-1.0, 8.0, 6.0, 9.0)]);
}

#[test]
fn legacy_strikethrough_starts_at_the_glyph_one_unit_higher() {
    let laid_out = layout(&legacy(), "§mA");
    let effect = &laid_out.effects[0];
    assert_eq!((effect.left, effect.top, effect.bottom), (0.0, 3.0, 4.0));
}

#[test]
fn nearest_rendering_at_scale_one_copies_glyph_pixels() {
    let font = modern();
    let pixels = render(&font, "A", at(ORIGIN, ORIGIN, 1.0, false));
    for y in 0..8 {
        for x in 0..8 {
            let drawn = pixel(&pixels, x + ORIGIN as u32, y + ORIGIN as u32)[3];
            assert_eq!(drawn, glyph_alpha(&font, 'A', x, y), "({x}, {y})");
        }
    }
}

#[test]
fn whole_number_scales_draw_each_pixel_as_a_block() {
    let font = modern();
    let pixels = render(&font, "A", at(0.0, 0.0, 2.0, false));
    for y in 0..16 {
        for x in 0..16 {
            assert_eq!(
                pixel(&pixels, x, y)[3],
                glyph_alpha(&font, 'A', x / 2, y / 2)
            );
        }
    }
}

#[test]
fn shadows_are_a_quarter_brightness_one_unit_down_right() {
    let font = modern();
    let pixels = render(&font, "§f.", at(ORIGIN, ORIGIN, 1.0, true));
    let dot = (0..8)
        .find(|&y| glyph_alpha(&font, '.', 0, y) != 0)
        .unwrap();
    let (x, y) = (ORIGIN as u32, ORIGIN as u32 + dot);
    assert_eq!(pixel(&pixels, x, y), [255, 255, 255, 255]);
    assert_eq!(pixel(&pixels, x + 1, y + 1), [63, 63, 63, 255]);
}

#[test]
fn legacy_unicode_glyphs_hide_their_shadow_under_themselves() {
    let font = legacy();
    let with_shadow = render(&font, "✫", at(ORIGIN, ORIGIN, 1.0, true));
    let without_shadow = render(&font, "✫", at(ORIGIN, ORIGIN, 1.0, false));
    assert_eq!(with_shadow, without_shadow);
}

#[test]
fn italic_shifts_the_top_right_and_the_bottom_left() {
    let font = modern();
    let pixels = render(&font, "§o|", at(ORIGIN, ORIGIN, 1.0, false));
    let drawn_columns = |y: u32| -> Vec<i32> {
        (0..CANVAS_SIZE)
            .filter(|&x| pixel(&pixels, x, y + ORIGIN as u32)[3] != 0)
            .map(|x| x as i32 - ORIGIN as i32)
            .collect()
    };
    assert_eq!(drawn_columns(0), [1]);
    assert_eq!(drawn_columns(6), [-1]);
}

#[test]
fn area_sampling_softens_fractional_scales_and_nearest_does_not() {
    let font = modern();
    let alphas = |sampling| {
        let (x, y, options) = at(0.0, 0.0, 1.5, false);
        let options = RenderOptions {
            sampling,
            ..options
        };
        render(&font, "A", (x, y, options))
            .chunks(4)
            .map(|p| p[3])
            .collect::<Vec<_>>()
    };
    assert!(
        alphas(Sampling::Nearest)
            .iter()
            .all(|&a| a == 0 || a == 255)
    );
    assert!(alphas(Sampling::Area).iter().any(|&a| a != 0 && a != 255));
}

#[test]
fn text_color_tints_glyphs() {
    let pixels = render(&modern(), "§cA", at(ORIGIN, ORIGIN, 1.0, false));
    let (r, g, b) = NamedColor::Red.rgb();
    assert!(pixels.chunks(4).any(|p| p == [r, g, b, 255]));
}

#[test]
fn obfuscation_is_deterministic_and_keeps_widths() {
    let font = modern();
    let obfuscated = |seed| {
        let options = LayoutOptions {
            obfuscation_seed: seed,
            ..LayoutOptions::default()
        };
        font.layout(&MCText::parse("§kHello there"), &options)
    };
    let plain = layout(&font, "Hello there");
    let (first, again, other) = (obfuscated(1), obfuscated(1), obfuscated(2));
    let text = |l: &TextLayout| l.glyphs.iter().map(|g| g.character).collect::<String>();
    assert_eq!(text(&first), text(&again));
    assert_ne!(text(&first), text(&other));
    assert_ne!(text(&first), "Hello there");
    assert_eq!(first.width, plain.width);
}

#[test]
fn bounds_cover_tall_glyphs_and_shadows() {
    let font = modern();
    let laid_out = layout(&font, "É");
    let bounds = font.bounds(&laid_out, true).unwrap();
    assert_eq!((bounds.top, bounds.bottom), (-3.0, 10.0));
    assert!(font.bounds(&layout(&font, " "), true).is_none());
}

#[test]
fn rendered_images_fit_shadows_and_tall_glyphs() {
    let font = modern();
    let options = RenderOptions {
        scale: 2.0,
        ..RenderOptions::default()
    };
    let image = font.render_image(&layout(&font, "É "), &options);
    assert_eq!((image.width, image.height), (2 * (6 + 4), 2 * (3 + 9 + 1)));
    assert_eq!(
        image.pixels.len(),
        (image.width * image.height * 4) as usize
    );
}
