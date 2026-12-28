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
npm install @hexze/mctext
```

## Quick Start

```javascript
const { MCText } = require('@hexze/mctext');

let text = new MCText().span("Red ").color("red").then("Bold").color("red").bold().build();

for (const span of text.spans()) {
    console.log(`${span.text}: ${span.color.name}`);
}
```

## API Reference

### MCText

The main class for working with formatted Minecraft text.

| Method | Description |
|--------|-------------|
| `new MCText()` | Create empty MCText |
| `MCText.parse(text)` | Parse legacy `§` formatted text |
| `MCText.parseJson(json)` | Parse JSON chat component |
| `span(text)` | Start building a span, returns SpanBuilder |
| `sprite(sprite)` | Start building with an inline sprite |
| `playerHead(player)` | Start building with a player head |
| `spans()` | Get array of text spans |
| `plainText()` | Get text without formatting |
| `toLegacy()` | Convert to legacy `§` format |
| `toJson()` | Convert to JSON chat component |
| `concat(other)` | Join two texts |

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
| `shadowColor(argb)` | Set shadow color |
| `font(id)` | Set font (e.g., "minecraft:alt") |
| `clickEvent(event)` | Set click event |
| `hoverEvent(event)` | Set hover event |
| `insertion(text)` | Set shift-click insertion text |
| `then(text)` | Add another span and continue building |
| `thenSprite(sprite)` | Add an inline sprite and continue building |
| `thenPlayerHead(player)` | Add a player head and continue building |
| `build()` | Finish building and return MCText |

### Span

A segment of text with uniform formatting.

| Property | Type | Description |
|----------|------|-------------|
| `text` | string | The text content |
| `color` | Color? | Color (named or RGB) |
| `shadowColor` | number? | Shadow color (ARGB) |
| `style` | Style | Formatting flags |
| `font` | string? | Font id |
| `clickEvent` | object? | Click event |
| `hoverEvent` | object? | Hover event |
| `insertion` | string? | Shift-click insertion text |
| `object` | object? | Inline sprite or player head |

### Color

Either a named Minecraft color or RGB values.

| Property | Type | Description |
|----------|------|-------------|
| `name` | string? | Color name (named colors only) |
| `code` | string? | Format code character (named colors only) |
| `r`, `g`, `b` | number | Individual components |
| `rgb` | array | All three components |
| `hex` | string | Hex code (e.g., "#FF5555") |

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

See the [color and format codes](https://github.com/hexze/mctext#color-codes) for `§` text.

## Rendering

Render formatted Minecraft text to RGBA pixel data.

```javascript
const { MCText, Font } = require('@hexze/mctext/render');

let text = new MCText().span("Hello ").color("red").then("World").color("red").bold().build();

let font = Font.modern();
let result = font.render(text, { scale: 2 });
```

### Rendering API

| Class/Function | Description |
|----------------|-------------|
| `Font.modern()` | Load modern fonts |
| `Font.legacy()` | Load the 1.8.9 font |
| `Font.fromPack(pack)` | Load fonts from a resource pack |
| `font.measure(text)` | Measure text width and height |
| `font.render(text, options)` | Render to an RGBA image |
| `font.animationPeriod(text)` | Get the length of a sprite animation in ticks |
| `Pack.fromZip(bytes)` | Read a resource pack |
| `pack.withLayer(top)` | Add another pack on top |
| `new Skins()` | Create an empty set of player skins |
| `skins.add(player, png)` | Add a skin by name or UUID |

### Render Options

| Option | Description |
|--------|-------------|
| `scale` | Output pixels per font pixel (default 1) |
| `shadow` | Drop shadow (default on) |
| `maxWidth` | Enable text wrapping |
| `align` | `left`, `center` or `right` |
| `color` | Color of text without one (default white) |
| `sampling` | `nearest` or `area` |
| `seed` | Seed for obfuscated text |
| `tick` | Game tick for animated sprites |
| `skins` | Skins for player heads |

### Render Result

| Property | Type | Description |
|----------|------|-------------|
| `width`, `height` | number | Image size in pixels |
| `data` | Uint8Array | RGBA pixel data |

### Sprites and Player Heads

Draw block textures, item textures and player heads inline with text.

```javascript
const { readFileSync } = require('fs');
const { MCText, Font, Skins } = require('@hexze/mctext/render');

let font = Font.modern();

let text = new MCText().sprite("block/fire_0").then(" Hot").color("gold").build();
let result = font.render(text, { scale: 4 });

let skins = new Skins();
skins.add("Notch", readFileSync("notch.png"));

text = new MCText().playerHead("Notch").then(" Notch").build();
result = font.render(text, { scale: 4, skins });
```

## License

MIT
