use mctext::{Canvas, Font, LayoutOptions, MCText, NamedColor, RenderOptions};

const BACKGROUND: [u8; 4] = [24, 24, 24, 255];

fn main() {
    let font = Font::modern(mctext::font::DEFAULT_FONT, Default::default()).unwrap();

    let text = MCText::new()
        .span("hello ")
        .color(NamedColor::Red)
        .then("world!")
        .color(NamedColor::Gold)
        .build();

    let (width, height) = (200, 60);
    let mut pixels = BACKGROUND.repeat(width as usize * height as usize);
    let mut canvas = Canvas::new(&mut pixels, width, height);

    let layout = font.layout(&text, &LayoutOptions::default());
    let options = RenderOptions {
        scale: 3.0,
        ..RenderOptions::default()
    };
    font.render(&layout, &mut canvas, 10.0, 16.0, &options);

    image::save_buffer("rust_output.png", &pixels, width, height, image::ColorType::Rgba8).unwrap();
}
