#![cfg(all(feature = "modern", feature = "legacy"))]

use mctext::{Font, LINE_HEIGHT, LayoutOptions, MCText, TextLayout};

fn modern() -> Font {
    Font::modern().unwrap()
}

fn legacy() -> Font {
    Font::legacy().unwrap()
}

fn layout(font: &Font, text: &str) -> TextLayout {
    font.layout(&MCText::parse(text), &LayoutOptions::default())
}

fn wrapped_lines(font: &Font, text: &str, max_width: f32) -> Vec<String> {
    let options = LayoutOptions::default().max_width(max_width);
    let laid_out = font.layout(&MCText::parse(text), &options);
    let line_count = (laid_out.height / LINE_HEIGHT) as usize;
    (0..line_count)
        .map(|line| {
            let y = line as f32 * LINE_HEIGHT;
            laid_out
                .glyphs
                .iter()
                .filter(|glyph| glyph.y == y)
                .map(|glyph| glyph.character)
                .collect()
        })
        .collect()
}

#[test]
fn width_sums_advances_and_bold_adds_one_each() {
    let font = modern();
    assert_eq!(layout(&font, "Hi").width, 6.0 + 2.0);
    assert_eq!(layout(&font, "§lHi").width, 7.0 + 3.0);
}

#[test]
fn wrapping_breaks_at_the_last_space_and_drops_it() {
    for font in [modern(), legacy()] {
        assert_eq!(wrapped_lines(&font, "aaa bbb", 20.0), ["aaa", "bbb"]);
    }
}

#[test]
fn words_wider_than_the_line_break_before_the_overflowing_character() {
    assert_eq!(wrapped_lines(&modern(), "abcde", 12.0), ["ab", "cd", "e"]);
}
