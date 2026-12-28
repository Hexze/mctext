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

```bash
pip install mctext
```

## Quick Start

```python
import mctext

text = mctext.MCText().span("Red ").color("red").then("Bold").color("red").bold().build()

for span in text.spans():
    print(f"{span.text}: {span.color}")
```

## API Reference

### MCText

The main class for working with formatted Minecraft text.

| Method | Description |
|--------|-------------|
| `MCText()` | Create empty MCText |
| `MCText.parse(text)` | Parse legacy `§` formatted text |
| `MCText.parse_json(json)` | Parse JSON chat component |
| `span(text)` | Start building a span, returns SpanBuilder |
| `sprite(sprite)` | Start building with an inline sprite |
| `player_head(player)` | Start building with a player head |
| `spans()` | Get list of text spans |
| `plain_text()` | Get text without formatting |
| `to_legacy()` | Convert to legacy `§` format |
| `to_json()` | Convert to JSON chat component |
| `a + b` | Join two texts |

### SpanBuilder

Builder for constructing formatted text.

| Method | Description |
|--------|-------------|
| `color(color)` | Set span color (name like "red" or hex "#FF0000") |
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
| `text` | str | The text content |
| `color` | Color? | Color (named or RGB) |
| `shadow_color` | int? | Shadow color (ARGB) |
| `style` | Style | Formatting flags |
| `font` | str? | Font id |
| `click_event` | dict? | Click event |
| `hover_event` | dict? | Hover event |
| `insertion` | str? | Shift-click insertion text |
| `object` | object? | Inline sprite or player head |

### Color

Either a named Minecraft color or RGB values.

| Property | Type | Description |
|----------|------|-------------|
| `name` | str? | Color name (named colors only) |
| `code` | str? | Format code character (named colors only) |
| `r`, `g`, `b` | int | Individual components |
| `rgb` | tuple | All three components |
| `hex` | str | Hex code (e.g., "#FF5555") |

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
| `named_colors()` | Get all 16 named Minecraft colors |

See the [color and format codes](https://github.com/hexze/mctext#color-codes) for `§` text.

## Rendering

Render formatted Minecraft text to RGBA pixel data.

```python
import mctext

text = mctext.MCText().span("Hello ").color("red").then("World").color("red").bold().build()

font = mctext.Font.modern()
result = font.render(text, scale=2)
```

### Rendering API

| Class/Function | Description |
|----------------|-------------|
| `Font.modern()` | Load modern fonts |
| `Font.legacy()` | Load the 1.8.9 font |
| `Font.from_pack(pack)` | Load fonts from a resource pack |
| `font.measure(text)` | Measure text width and height |
| `font.render(text, ...)` | Render to an RGBA image |
| `font.animation_period(text)` | Get the length of a sprite animation in ticks |
| `Pack.from_zip(bytes)` | Read a resource pack |
| `pack.with_layer(top)` | Add another pack on top |
| `Skins()` | Create an empty set of player skins |
| `skins.add(player, png)` | Add a skin by name or UUID |

### Render Options

| Option | Description |
|--------|-------------|
| `scale` | Output pixels per font pixel (default 1) |
| `shadow` | Drop shadow (default on) |
| `max_width` | Enable text wrapping |
| `align` | `left`, `center` or `right` |
| `color` | Color of text without one (default white) |
| `sampling` | `nearest` or `area` |
| `seed` | Seed for obfuscated text |
| `tick` | Game tick for animated sprites |
| `skins` | Skins for player heads |

### Render Result

| Property | Type | Description |
|----------|------|-------------|
| `width`, `height` | int | Image size in pixels |
| `data` | bytes | RGBA pixel data |

### Sprites and Player Heads

Draw block textures, item textures and player heads inline with text.

```python
import mctext

text = mctext.MCText().sprite("block/fire_0").then(" Hot").color("gold").build()
result = mctext.Font.modern().render(text, scale=4)

skins = mctext.Skins()
skins.add("Notch", open("notch.png", "rb").read())

text = mctext.MCText().player_head("Notch").then(" Notch").build()
result = mctext.Font.modern().render(text, scale=4, skins=skins)
```

## License

MIT
