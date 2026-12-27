# mctext

Minecraft text formatting, parsing, and rendering library. Features all the exact glyphs used ingame, for the fonts of both pre and post-1.13.

## Language Support

| Language | Package | Registry |
|----------|---------|----------|
| Rust | `mctext` | [crates.io](https://crates.io/crates/mctext) |
| Python | `mctext` | [PyPI](https://pypi.org/project/mctext) |
| JavaScript | `@hexze/mctext` | [npm](https://npmjs.com/package/@hexze/mctext) |

Upgrading from 1.3? See the [changelog](CHANGELOG.md) for what changed.

## Features

- **Builder API** - Fluent interface for constructing formatted text
- **Color Support** - All 16 named Minecraft colors plus RGB hex colors
- **Style Handling** - Bold, italic, underlined, strikethrough, obfuscated
- **Font Rendering** - Pixel-exact text rendering with Minecraft's own glyphs
- **Chat Components** - Read and write JSON components, with click and hover events, translations and keybinds
- **Legacy Support** - Parse and write `§` formatting codes

## Font Showcase

![Font Showcase](showcase.png)

## Fonts Only

Looking for just the TTF files? Download them from the [releases page](https://github.com/hexze/mctext/releases):

- `minecraft-fonts-modern.zip` - Latest Minecraft fonts (updated, cleaner look)
- `minecraft-fonts-legacy.zip` - Classic fonts for those who prefer pre-1.13
- `minecraft-fonts-special.zip` - Enchanting and Illager fonts

## Installation

### Rust

```toml
[dependencies]
mctext = "2.0"
```

### Python

```bash
pip install mctext
```

### JavaScript

```bash
npm install @hexze/mctext
```

## Quick Start

### Rust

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

### Python

```python
import mctext

text = mctext.MCText().span("Red ").color("red").then("Bold").color("red").bold().build()

for span in text.spans():
    print(f"{span.text}: {span.color}")
```

### JavaScript

```javascript
const { MCText } = require('@hexze/mctext');

let text = new MCText().span("Red ").color("red").then("Bold").color("red").bold().build();

for (const span of text.spans()) {
    console.log(`${span.text}: ${span.color}`);
}
```

## API Reference

### MCText

The main class for working with formatted Minecraft text.

| Method | Description |
|--------|-------------|
| `new()` | Create empty MCText |
| `parse(text)` | Parse legacy `§` formatted text |
| `parseJson(json)` | Parse JSON chat component |
| `span(text)` | Start building a span, returns SpanBuilder |
| `sprite(sprite, atlas?)` | Start building with an inline sprite (`playerHead(player, hat?)` for a head) |
| `spans()` | Get array of text spans |
| `plainText()` | Get text without formatting |
| `toLegacy()` | Convert to legacy `§` format (throws for hex colors and inline objects) |
| `toJson()` | Convert to JSON chat component |
| `concat(other)` | Join two texts (`+` in Rust and Python) |

### SpanBuilder

Builder for constructing formatted text.

| Method | Description |
|--------|-------------|
| `color(color)` | Set span color (name like "red" or hex "#FF0000"); throws for unknown colors |
| `bold()` | Make span bold |
| `italic()` | Make span italic |
| `underlined()` | Make span underlined |
| `strikethrough()` | Make span strikethrough |
| `obfuscated()` | Make span obfuscated |
| `shadowColor(argb)` | Draw the span's shadow in this ARGB color |
| `font(id)` | Draw the span with another font, like `minecraft:alt` |
| `clickEvent(event)` | Attach a click event, written as in the game's JSON |
| `hoverEvent(event)` | Attach a hover event, written as in the game's JSON |
| `insertion(text)` | Text inserted into chat when the span is shift-clicked |
| `then(text)` | Add another span and continue building |
| `thenSprite(sprite, atlas?)` | Add an inline sprite and continue building |
| `thenPlayerHead(player, hat?)` | Add a player's head, by name or UUID, and continue building |
| `build()` | Finish building and return MCText |

### Span

A segment of text with uniform formatting.

| Property | Type | Description |
|----------|------|-------------|
| `text` | string | The text content |
| `color` | Color? | Color (named or RGB) |
| `shadowColor` | number? | Shadow color as ARGB |
| `style` | Style | Formatting flags |
| `font` | string? | Font id, when not the default font |
| `clickEvent` | object? | Click event, as in the game's JSON |
| `hoverEvent` | object? | Hover event, as in the game's JSON |
| `insertion` | string? | Shift-click insertion text |
| `object` | object? | Inline sprite or player head |

### Color

Either a named Minecraft color or RGB values.

**Named colors** have these properties:
- `name` - Color name (e.g., "red", "gold")
- `code` - Format code character (e.g., 'c', '6')
- `rgb` - RGB tuple/array

**RGB colors** have:
- `r`, `g`, `b` - Individual components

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
| `stripCodes(text)` | Remove all `§` codes from text |
| `namedColors()` | Get all 16 named Minecraft colors |

## Color Codes

| Code | Color | Code | Color |
|------|-------|------|-------|
| §0 | Black | §8 | Dark Gray |
| §1 | Dark Blue | §9 | Blue |
| §2 | Dark Green | §a | Green |
| §3 | Dark Aqua | §b | Aqua |
| §4 | Dark Red | §c | Red |
| §5 | Dark Purple | §d | Light Purple |
| §6 | Gold | §e | Yellow |
| §7 | Gray | §f | White |

## Format Codes

| Code | Effect |
|------|--------|
| §k | Obfuscated |
| §l | Bold |
| §m | Strikethrough |
| §n | Underline |
| §o | Italic |
| §r | Reset |

## Rendering

Text is drawn from Minecraft's own bitmap glyphs, bundled with the library, following the
game's rules for bold, italic, shadows, underline, strikethrough and obfuscation. Two font
versions are available: modern (the latest release) and legacy (1.8.9).

Sizes are in text units, where one unit is one pixel of the game's font at GUI scale 1. A
render `scale` sets how many output pixels each unit covers.

### Rust

```rust
use mctext::{Font, LayoutOptions, MCText, NamedColor, RenderOptions};

let text = MCText::new()
    .span("Hello ").color(NamedColor::Red)
    .then("World").color(NamedColor::Red).bold()
    .build();

let font = Font::modern()?;
let layout = font.layout(&text, &LayoutOptions::default());
let image = font.render_image(&layout, &RenderOptions::default().scale(2.0))?;
// image.pixels holds RGBA data, image.width × image.height
```

To draw into an existing image, wrap its RGBA buffer in a `Canvas` and call
`font.render(&layout, &mut canvas, x, y, &options)`.

### Python

```python
import mctext

text = mctext.MCText().span("Hello ").color("red").then("World").color("red").bold().build()

font = mctext.Font.modern()
result = font.render(text, scale=2)
# result.data returns RGBA bytes, result.width/height for dimensions
```

### JavaScript

```javascript
const { MCText, Font } = require('@hexze/mctext/render');

let text = new MCText().span("Hello ").color("red").then("World").color("red").bold().build();

let font = Font.modern();
let result = font.render(text, { scale: 2 });
// result.data returns a Uint8Array of RGBA pixels
```

### Rendering API

| Method | Description |
|--------|-------------|
| `Font.modern(options?)` | Latest release's fonts; spans pick `minecraft:alt` (enchanting) or `minecraft:illageralt` with `font` |
| `Font.legacy()` | Minecraft 1.8.9's font |
| `font.measure(text)` | Width and height in text units, as the game measures them |
| `font.render(text, options)` | Render to an RGBA image sized to fit, shadows included |
| `font.animationPeriod(text)` | Ticks before the text's animated sprites all repeat |

Render options: `scale` (default 1), `shadow` (default on), `maxWidth` to wrap lines,
`align` (`left`, `center`, `right`), `sampling` (`nearest` matches the game; `area` gives
even edges at fractional scales), `seed`, which picks the characters obfuscated text turns
into, and `tick`, the game tick animated sprites show.

## Sprites

Text components can draw a block or item texture inline, as Minecraft 1.21.9 and later do:

```json
[{"sprite": "minecraft:block/fire_0"}, {"text": " Hot", "color": "gold"}]
```

`atlas` defaults to `minecraft:blocks`; `minecraft:items` holds item textures. Sprites take
the text color as a tint, so the greyscale `block/water_still` needs `"color": "blue"` to look
like water, as in game. Animated textures play by game tick (20 per second): pass `tick` when
rendering, and `animationPeriod` gives the ticks before a text's sprites all repeat. Periods
can be long when several animations mix, so cap the frame count when exporting.

```python
import mctext
from PIL import Image

font = mctext.Font.modern()
text = mctext.parse_json('[{"sprite":"block/fire_0"},{"text":" Hot","color":"gold"}]')
frames = []
for tick in range(min(font.animation_period(text), 100)):
    result = font.render(text, scale=4, tick=tick, seed=tick)
    frames.append(Image.frombytes("RGBA", (result.width, result.height), result.data))
frames[0].save("hot.gif", save_all=True, append_images=frames[1:], duration=50, loop=0)
```

### Player heads

`{"player": "Notch"}`, or a full profile such as
`{"player": {"name": "Notch", "id": "069a79f4-44e9-4726-a5be-fca90e38aaf5"}, "hat": false}`,
draws the player's face. mctext never goes online: pass the skins you have, and heads without
one show the default skin the game would (Steve, Alex and the rest, picked from the player's
UUID). Supplied skins are prepared the way the game prepares downloaded ones, so old 64×32
skins such as Notch's draw correctly.

```python
skins = mctext.Skins()
skins.add("Notch", open("notch.png", "rb").read())  # or a UUID string as the key
result = font.render(mctext.parse_json('{"player":"Notch"}'), scale=4, skins=skins)
```

In JavaScript, build a `Skins`, `add` each skin, and call `font.renderWithSkins(text, skins,
options)`.

## Cargo Features

| Feature | Description |
|---------|-------------|
| `modern` | Latest release's fonts, about 1.8 MB (default) |
| `legacy` | Minecraft 1.8.9's font, about 0.9 MB, with unifont for characters 1.8.9 can't draw (the 1.6 MB unifont is shared with `modern`) |
| `sprites` | Block and item textures for inline sprites, and the default player skins, about 0.9 MB |
| `lang` | The game's English translations, so `translate` and `keybind` components show their text, about 0.1 MB (default) |
| `serde` | Serialization support |

Without `modern` or `legacy`, the crate parses and formats text only.

## Game Assets

The bundled fonts are Minecraft's own glyph textures, extracted by
`tools/extract_assets.py`, and GNU Unifont, licensed under the SIL Open Font License 1.1
and the GPL with the font embedding exception. Minecraft's assets belong to Mojang; they are
not covered by this project's license.

## License

MIT
