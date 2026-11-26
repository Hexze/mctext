use mctext::{Canvas, Font, LayoutOptions, MCText, NamedColor, RenderOptions};

const BACKGROUND: [u8; 4] = [24, 24, 24, 255];
const SCALE: f32 = 2.0;

fn main() {
    let font = Font::modern(mctext::font::DEFAULT_FONT, Default::default()).unwrap();

    let legacy = MCText::parse("§cr§6a§ei§an§bb§9o§dw §ftext");

    let bold = MCText::new()
        .span("bold ")
        .color(NamedColor::Red)
        .bold()
        .then("& ")
        .color(NamedColor::Gray)
        .then("italic")
        .color(NamedColor::Aqua)
        .italic()
        .build();

    let wrapped = MCText::new()
        .span("this text wraps across multiple lines")
        .color(NamedColor::Gold)
        .build();

    let (width, height) = (300, 120);
    let mut pixels = BACKGROUND.repeat(width as usize * height as usize);
    let mut canvas = Canvas::new(&mut pixels, width, height);

    let layout_options = LayoutOptions {
        max_width: Some(130.0),
        ..LayoutOptions::default()
    };
    let render_options = RenderOptions {
        scale: SCALE,
        ..RenderOptions::default()
    };
    for (text, y) in [(&legacy, 8.0), (&bold, 36.0), (&wrapped, 64.0)] {
        let layout = font.layout(text, &layout_options);
        font.render(&layout, &mut canvas, 10.0, y, &render_options);
    }

    image::save_buffer("rust_output2.png", &pixels, width, height, image::ColorType::Rgba8).unwrap();
}
