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
- **Font Rendering** - Pixel-exact text rendering with Minecraft's own glyphs
- **Chat Components** - Read and write JSON components, with click and hover events, translations and keybinds
- **Legacy Support** - Parse and write `§` formatting codes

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

| Method | Description |
|--------|-------------|
| `MCText()` | Create empty MCText |
| `MCText.parse(text)` | Parse legacy `§` formatted text |
| `MCText.parse_json(json)` | Parse JSON chat component |
| `span(text)` | Start building a span, returns SpanBuilder |
| `sprite(sprite, atlas="minecraft:blocks")` | Start building with an inline sprite |
| `player_head(player, hat=True)` | Start building with a player's head, by name or UUID |
| `spans()` | Get list of text spans |
| `plain_text()` | Get text without formatting |
| `to_legacy()` | Convert to legacy `§` format (raises `ValueError` for hex colors and inline objects) |
| `to_json()` | Convert to JSON chat component |
| `a + b` | Join two texts |

### SpanBuilder

| Method | Description |
|--------|-------------|
| `color(color)` | Set span color (name like "red" or hex "#FF0000"); raises `ValueError` for unknown colors |
| `bold()` | Make span bold |
| `italic()` | Make span italic |
| `underlined()` | Make span underlined |
| `strikethrough()` | Make span strikethrough |
| `obfuscated()` | Make span obfuscated |
| `shadow_color(argb)` | Draw the span's shadow in this ARGB color |
| `font(id)` | Draw the span with another font, like `minecraft:alt` |
| `click_event(event)` | Attach a click event dict, written as in the game's JSON |
| `hover_event(event)` | Attach a hover event dict, written as in the game's JSON |
| `insertion(text)` | Text inserted into chat when the span is shift-clicked |
| `then(text)` | Add another span and continue building |
| `then_sprite(sprite, atlas="minecraft:blocks")` | Add an inline sprite and continue building |
| `then_player_head(player, hat=True)` | Add a player's head and continue building |
| `build()` | Finish building and return MCText |

### Span

| Property | Type | Description |
|----------|------|-------------|
| `text` | str | The text content |
| `color` | Color | Color (named or RGB) |
| `shadow_color` | int | Shadow color as ARGB |
| `style` | Style | Formatting flags |
| `font` | str | Font id, when not the default font |
| `click_event` | dict | Click event, as in the game's JSON |
| `hover_event` | dict | Hover event, as in the game's JSON |
| `insertion` | str | Shift-click insertion text |
| `sprite` | tuple | `(atlas, sprite)` of an inline sprite |
| `player` | str | Name or UUID of an inline player head |

### Color

| Property | Type | Description |
|----------|------|-------------|
| `name` | str | Color name (named colors only) |
| `code` | str | Format code character (named colors only) |
| `rgb` | tuple | RGB tuple (r, g, b) |
| `r`, `g`, `b` | int | Individual components |

### Style

| Property | Type | Description |
|----------|------|-------------|
| `bold` | bool | Bold text |
| `italic` | bool | Italic text |
| `underlined` | bool | Underlined text |
| `strikethrough` | bool | Strikethrough text |
| `obfuscated` | bool | Randomized text |

### Utility Functions

| Function | Description |
|----------|-------------|
| `parse(text)` | Shorthand for `MCText.parse(text)` |
| `parse_json(json)` | Shorthand for `MCText.parse_json(json)` |
| `strip_codes(text)` | Remove all `§` codes from text |
| `named_colors()` | Get all 16 named Minecraft colors |

## Rendering

Text is drawn from Minecraft's own bitmap glyphs, following the game's rules for bold,
italic, shadows, underline, strikethrough and obfuscation.

```python
import mctext
from PIL import Image

text = mctext.MCText().span("Hello ").color("red").then("World").color("red").bold().build()

font = mctext.Font.modern()
result = font.render(text, scale=2)
Image.frombytes("RGBA", (result.width, result.height), result.data).save("hello.png")
```

The image is sized to fit the text, its shadow, and any glyphs that rise above the line.

### Rendering API

| Method | Description |
|--------|-------------|
| `Font.modern(uniform=False, japanese_variants=False)` | Latest release's fonts; spans pick `minecraft:alt` (enchanting) or `minecraft:illageralt` with `font` |
| `Font.legacy()` | Minecraft 1.8.9's font |
| `font.measure(text)` | `(width, height)` in text units, as the game measures them |
| `font.render(text, ...)` | Render to an RGBA image |
| `font.animation_period(text)` | Game ticks before the text's animated sprites all repeat |

`render` keyword arguments:

| Argument | Default | Description |
|----------|---------|-------------|
| `scale` | `1.0` | Output pixels per text unit (the game's GUI scale) |
| `shadow` | `True` | Draw the drop shadow |
| `max_width` | `None` | Wrap lines wider than this, in text units |
| `align` | `"left"` | `"left"`, `"center"` or `"right"` |
| `sampling` | `"nearest"` | `"nearest"` matches the game; `"area"` gives even edges at fractional scales |
| `seed` | `0` | Picks the characters obfuscated (`§k`) text turns into; change it per frame to animate |
| `tick` | `0` | Game tick (20 per second) that animated sprites show |
| `skins` | `None` | A `Skins` holding player skins for heads |

### Sprites

JSON text can draw block and item textures inline, as Minecraft 1.21.9 and later do. Text
color tints them, and animated ones play by `tick`:

```python
font = mctext.Font.modern()
text = mctext.parse_json('[{"sprite":"block/fire_0"},{"text":" Hot","color":"gold"}]')
frames = []
for tick in range(min(font.animation_period(text), 100)):
    result = font.render(text, scale=4, tick=tick, seed=tick)
    frames.append(Image.frombytes("RGBA", (result.width, result.height), result.data))
frames[0].save("hot.gif", save_all=True, append_images=frames[1:], duration=50, loop=0)
```

### Player heads

`{"player": "Notch"}` draws a player's face. mctext never goes online: add the skins you
have to a `Skins`, keyed by name or UUID, and reuse it across renders. Heads without a skin
show the default skin the game would pick for that player.

```python
skins = mctext.Skins()
skins.add("Notch", open("notch.png", "rb").read())
result = font.render(mctext.parse_json('{"player":"Notch"}'), scale=4, skins=skins)
```

## License

MIT
