# mctext

Minecraft text formatting, parsing, and rendering library. Features all the exact glyphs used ingame, for the fonts of both pre and post-1.13.

## Language Support

| Language | Package | Registry |
|----------|---------|----------|
| Rust | `mctext` | [crates.io](https://crates.io/crates/mctext) |
| Python | `mctext` | [PyPI](https://pypi.org/project/mctext) |
| JavaScript | `@hexze/mctext` | [npm](https://npmjs.com/package/@hexze/mctext) |

## Features

- **Builder API** - Fluent interface for constructing formatted text
- **Color Support** - All 16 named Minecraft colors plus RGB hex colors
- **Style Handling** - Bold, italic, underlined, strikethrough, obfuscated
- **Font Rendering** - Measure and render text with authentic Minecraft fonts
- **Legacy Support** - Parse `§` formatting codes and JSON chat components

## Font Showcase

![Font Showcase](https://raw.githubusercontent.com/hexze/mctext/master/showcase.png)

## Installation

```toml
[dependencies]
mctext = "2.0"
```

## Quick Start

```rust
use mctext::{MCText, NamedColor};

let text = MCText::new()
    .span("Red ").color(NamedColor::Red)
    .then("Bold").color(NamedColor::Red).bold()
    .build();

for span in text.spans() {
    println!("{}: {:?}", span.text, span.color);
}
```

## API Reference

### MCText

The main class for working with formatted Minecraft text.

| Method | Description |
|--------|-------------|
| `MCText::new()` | Create empty MCText |
| `MCText::parse(text)` | Parse legacy `§` formatted text |
| `MCText::parse_json(json)` | Parse JSON chat component |
| `span(text)` | Start building a span, returns SpanBuilder |
| `sprite(sprite)` | Start building with an inline sprite |
| `player_head(player)` | Start building with a player head |
| `spans()` | Get slice of text spans |
| `plain_text()` | Get text without formatting |
| `to_legacy()` | Convert to legacy `§` format |
| `to_json()` | Convert to JSON chat component |
| `a + b` | Join two texts |

### SpanBuilder

Builder for constructing formatted text.

| Method | Description |
|--------|-------------|
| `color(color)` | Set span color (`NamedColor` or an RGB tuple) |
| `bold()` | Make span bold |
| `italic()` | Make span italic |
| `underlined()` | Make span underlined |
| `strikethrough()` | Make span strikethrough |
| `obfuscated()` | Make span obfuscated |
| `shadow_color(argb)` | Set shadow color |
| `font(id)` | Set font (e.g., "minecraft:alt") |
| `click_event(event)` | Set click event |
| `hover_event(event)` | Set hover event |
| `insertion(text)` | Set shift-click insertion text |
| `then(text)` | Add another span and continue building |
| `then_sprite(sprite)` | Add an inline sprite and continue building |
| `then_player_head(player)` | Add a player head and continue building |
| `build()` | Finish building and return MCText |

### Span

A segment of text with uniform formatting.

| Property | Type | Description |
|----------|------|-------------|
| `text` | `String` | The text content |
| `color` | `Option<TextColor>` | Color (named or RGB) |
| `shadow_color` | `Option<u32>` | Shadow color (ARGB) |
| `style` | `Style` | Formatting flags |
| `font` | `Option<String>` | Font id |
| `click_event` | `Option<ClickEvent>` | Click event |
| `hover_event` | `Option<Arc<HoverEvent>>` | Hover event |
| `insertion` | `Option<String>` | Shift-click insertion text |
| `object` | `Option<TextObject>` | Inline sprite or player head |

### TextColor

Either a named Minecraft color or RGB values.

| Method | Description |
|--------|-------------|
| `TextColor::parse(text)` | Parse a name like "red" or hex "#FF0000" |
| `rgb()` | Get RGB tuple |
| `to_hex()` | Convert to hex |

**Named colors** (`NamedColor`) also have:
- `name()` - Color name (e.g., "red", "gold")
- `code()` - Format code character (e.g., 'c', '6')

### Style

| Property | Type | Description |
|----------|------|-------------|
| `bold` | bool | **Bold** text |
| `italic` | bool | *Italic* text |
| `underlined` | bool | Underlined text |
| `strikethrough` | bool | ~~Strikethrough~~ text |
| `obfuscated` | bool | Randomized/scrambled text |

### Utility Functions

| Function | Description |
|----------|-------------|
| `strip_codes(text)` | Remove all `§` codes from text |
| `NamedColor::ALL` | All 16 named Minecraft colors |

See the [color and format codes](https://github.com/hexze/mctext#color-codes) for `§` text.

## Rendering

Render formatted Minecraft text to RGBA pixel data.

```rust
use mctext::{Font, MCText, NamedColor, RenderOptions};

let text = MCText::new()
    .span("Hello ").color(NamedColor::Red)
    .then("World").color(NamedColor::Red).bold()
    .build();

let font = Font::modern()?;
let image = font.render(&text, &RenderOptions::default().scale(2.0))?;
```

### Rendering API

| Class/Function | Description |
|----------------|-------------|
| `Font::modern()` | Load modern fonts |
| `Font::legacy()` | Load the 1.8.9 font (`legacy` feature) |
| `Font::from_pack(pack, options)` | Load fonts from a resource pack |
| `font.measure(text)` | Measure text width and height |
| `font.render(text, options)` | Render to an RGBA image |
| `font.animation_period(text)` | Get the length of a sprite animation in ticks |
| `Pack::from_zip(bytes)` | Read a resource pack |
| `pack.with_layer(top)` | Add another pack on top |
| `Skins::new()` | Create an empty set of player skins |
| `skins.add(player, png)` | Add a skin by name or UUID |

### Render Options

| Option | Description |
|--------|-------------|
| `scale` | Output pixels per font pixel (default 1) |
| `shadow` | Drop shadow (default on) |
| `max_width` | Enable text wrapping |
| `align` | `TextAlign::Left`, `Center` or `Right` |
| `color` | Color of text without one (default white) |
| `sampling` | `Sampling::Nearest` or `Area` |
| `seed` | Seed for obfuscated text |
| `tick` | Game tick for animated sprites |
| `skins` | Skins for player heads |

### Render Result

| Property | Type | Description |
|----------|------|-------------|
| `width`, `height` | `u32` | Image size in pixels |
| `pixels` | `Vec<u8>` | RGBA pixel data |

### Sprites and Player Heads

Draw block textures, item textures and player heads inline with text (`sprites` feature).

```rust
use mctext::{Font, MCText, NamedColor, PlayerHead, RenderOptions, Skins, Sprite};

let font = Font::modern()?;

let text = MCText::new()
    .sprite(Sprite::block("block/fire_0"))
    .then(" Hot").color(NamedColor::Gold)
    .build();
let image = font.render(&text, &RenderOptions::default().scale(4.0))?;

let mut skins = Skins::new();
skins.add("Notch", &std::fs::read("notch.png")?)?;

let text = MCText::new()
    .player_head(PlayerHead::named("Notch"))
    .then(" Notch")
    .build();
let image = font.render(&text, &RenderOptions::default().scale(4.0).skins(&skins))?;
```

## Cargo Features

| Feature | Description |
|---------|-------------|
| `modern` | Modern Minecraft fonts (default) |
| `legacy` | Minecraft 1.8.9 font |
| `sprites` | Inline sprites and default player skins |
| `lang` | English text for translated components (default) |
| `serde` | Serialization support |

## License

MIT
