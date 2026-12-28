#![cfg(feature = "sprites")]

use mctext::{Font, MCText, RenderOptions, Sprite, TextImage};

fn render(font: &Font, sprite: &str, tick: u32) -> TextImage {
    let text = MCText::new().sprite(Sprite::block(sprite)).build();
    let options = RenderOptions::default().shadow(false).tick(tick);
    font.render(&text, &options).unwrap()
}

#[test]
fn water_changes_frame_every_two_ticks() {
    let font = Font::modern().unwrap();
    let at = |tick| render(&font, "block/water_still", tick).pixels;
    assert_eq!(at(0), at(1));
    assert_ne!(at(0), at(2));
    assert_eq!(at(0), at(32 * 2));
}

#[test]
fn sprites_draw_as_eight_unit_squares_rising_one_unit() {
    let font = Font::modern().unwrap();
    let image = render(&font, "block/stone", 0);
    assert_eq!((image.width, image.height), (8, 1 + 9));
    let texture = font.sprite_image(&Sprite::block("block/stone"), 0);
    for y in 0..8 {
        for x in 0..8 {
            let index = ((y * image.width + x) * 4) as usize;
            assert_eq!(
                image.pixels[index..index + 4],
                texture.pixel(2 * x + 1, 2 * y + 1)
            );
        }
    }
}
