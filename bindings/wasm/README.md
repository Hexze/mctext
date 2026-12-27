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

## Fonts Only

Looking for just the TTF files? Download them from the [releases page](https://github.com/hexze/mctext/releases):

- `minecraft-fonts-modern.zip` - Latest Minecraft fonts (updated, cleaner look)
- `minecraft-fonts-legacy.zip` - Classic fonts for those who prefer pre-1.13
- `minecraft-fonts-special.zip` - Enchanting and Illager fonts

## Usage

```bash
npm install @hexze/mctext
```

The package has two entry points:

| Import | Contents | Size |
|--------|----------|------|
| `@hexze/mctext` | Parsing, formatting, JSON and legacy conversion, with English translations | about 0.6 MB |
| `@hexze/mctext/render` | All of the above plus fonts, sprites, player heads and rendering | about 4.6 MB |

Both work in Node.js, through `import` or `require`, and in bundlers such as webpack or Vite
that load WebAssembly modules.

```javascript
import { MCText } from "@hexze/mctext";

const text = new MCText().span("Red ").color("red").then("Bold").color("red").bold().build();

for (const span of text.spans()) {
    console.log(`${span.text}: ${JSON.stringify(span.color)}`);
}
```

### Rendering

Import everything from `@hexze/mctext/render` when rendering; its `MCText` is the one its
`Font` accepts.

```javascript
import { Font, MCText } from "@hexze/mctext/render";

const font = Font.modern();
const text = MCText.parseJson('[{"sprite":"block/fire_0"},{"text":" Hot","color":"gold"}]');
const image = font.render(text, { scale: 4, tick: 0 });
// image.width, image.height, and image.data: RGBA pixels as a Uint8Array
```

Render options: `scale`, `shadow`, `maxWidth`, `align` (`"left"`, `"center"`, `"right"`),
`sampling` (`"nearest"` or `"area"`), `seed` for obfuscated text and `tick` for animated
sprites. For player heads, add skins to a `Skins` and call
`font.renderWithSkins(text, skins, options)`.

## License

MIT
