#![cfg(feature = "modern")]

use mctext::{Canvas, DrawOptions, Font, LayoutOptions, MCText, RenderOptions, TextImage};

fn render(text: &str, options: RenderOptions) -> TextImage {
    let font = Font::modern().unwrap();
    font.render(&MCText::parse(text), &options).unwrap()
}

fn pixel(image: &TextImage, x: u32, y: u32) -> [u8; 4] {
    let index = ((y * image.width + x) * 4) as usize;
    image.pixels[index..index + 4].try_into().unwrap()
}

#[test]
fn whole_number_scales_draw_each_pixel_as_a_block() {
    let options = RenderOptions::default().shadow(false);
    let small = render("A", options.clone());
    let large = render("A", options.scale(2.0));
    assert_eq!(
        (large.width, large.height),
        (2 * small.width, 2 * small.height)
    );
    for y in 0..large.height {
        for x in 0..large.width {
            assert_eq!(pixel(&large, x, y), pixel(&small, x / 2, y / 2));
        }
    }
}

#[test]
fn shadows_are_a_quarter_brightness_one_unit_down_right() {
    let image = render("§f.", RenderOptions::default());
    let y = (0..image.height)
        .find(|&y| pixel(&image, 0, y)[3] != 0)
        .unwrap();
    assert_eq!(pixel(&image, 0, y), [255, 255, 255, 255]);
    assert_eq!(pixel(&image, 1, y + 1), [63, 63, 63, 255]);
}

#[test]
fn rendered_images_fit_shadows_and_tall_glyphs() {
    let image = render("É ", RenderOptions::default().scale(2.0));
    assert_eq!((image.width, image.height), (2 * (6 + 4), 2 * (3 + 9 + 1)));
}

#[test]
fn drawing_onto_an_image_cuts_off_what_does_not_fit() {
    let font = Font::modern().unwrap();
    let layout = font.layout(&MCText::parse("AA"), &LayoutOptions::default());
    let draw = |width: u32| {
        let mut pixels = vec![0; (width * 8 * 4) as usize];
        let mut canvas = Canvas::new(&mut pixels, width, 8);
        font.draw(&layout, &mut canvas, 0.0, 0.0, &DrawOptions::default());
        pixels
    };
    let (whole, cropped) = (draw(16), draw(8));
    for (whole_row, cropped_row) in whole.chunks(16 * 4).zip(cropped.chunks(8 * 4)) {
        assert_eq!(cropped_row, &whole_row[..8 * 4]);
    }
}
