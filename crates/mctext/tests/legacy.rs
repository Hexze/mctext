use mctext::{LegacyError, MCText, NamedColor, Sprite, Style, TextColor, TextObject};

type StyledChar = (char, Option<TextColor>, Style);

const RED: Option<TextColor> = Some(TextColor::Named(NamedColor::Red));
const GOLD: Option<TextColor> = Some(TextColor::Named(NamedColor::Gold));

fn styled_chars(text: &MCText) -> Vec<StyledChar> {
    text.spans()
        .iter()
        .flat_map(|span| span.text.chars().map(|ch| (ch, span.color, span.style)))
        .collect()
}

#[test]
fn decorations_stack_until_a_color_code_clears_them() {
    let text = MCText::parse("§6§lA§oB§cC");
    let bold = Style::default().bold();
    assert_eq!(
        styled_chars(&text),
        [
            ('A', GOLD, bold),
            ('B', GOLD, bold.italic()),
            ('C', RED, Style::default()),
        ]
    );
}

#[test]
fn writing_uses_the_fewest_codes_that_parse_back_the_same() {
    let text = MCText::new()
        .span("Bold red ")
        .color(NamedColor::Red)
        .bold()
        .then("still red bold ")
        .color(NamedColor::Red)
        .bold()
        .then("italic too ")
        .color(NamedColor::Red)
        .bold()
        .italic()
        .then("plain")
        .build();
    let legacy = text.to_legacy().unwrap();
    assert_eq!(legacy, "§c§lBold red still red bold §oitalic too §rplain");
    assert_eq!(styled_chars(&MCText::parse(&legacy)), styled_chars(&text));
}

#[test]
fn rgb_colors_and_inline_objects_cannot_be_written() {
    let color = TextColor::Rgb {
        r: 250,
        g: 80,
        b: 80,
    };
    let rgb = MCText::new().span("x").color(color).build();
    assert_eq!(rgb.to_legacy(), Err(LegacyError::RgbColor(color)));

    let sprite = Sprite::block("block/fire_0");
    let object = MCText::new().sprite(sprite.clone()).build();
    assert_eq!(
        object.to_legacy(),
        Err(LegacyError::Object(Box::new(TextObject::Sprite(sprite))))
    );
}
