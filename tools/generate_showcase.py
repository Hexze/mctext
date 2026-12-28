from pathlib import Path

import mctext
from PIL import Image, ImageDraw

SCRIPT_DIR = Path(__file__).parent
PROJECT_DIR = SCRIPT_DIR.parent
VERSIONS_FILE = PROJECT_DIR / "crates" / "mctext" / "assets" / "VERSIONS"

PADDING = 25
COLUMN_WIDTH = 280
LINE_HEIGHT = 28
TEXT_SCALE = 2
METRICS_SCALE = 8
LABEL_SCALE = 1
BACKGROUND = (24, 24, 24, 255)

CAP_ROW = 0
X_HEIGHT_ROW = 2
BASELINE_ROW = 7
DESCENT_ROW = 8

SAMPLE_LINES = [
    "§aThe quick brown fox",
    "§c你好世界  §6こんにちは",
    "§9Привет мир  §dΓειά σου",
    "§e?  !  |  ()  {}  :",
]


def modern_version() -> str:
    for line in VERSIONS_FILE.read_text().splitlines():
        kind, version = line.split()
        if kind == "modern":
            return version
    raise ValueError(f"no modern version in {VERSIONS_FILE}")


def render(font: mctext.Font, text: mctext.MCText, scale: int) -> Image.Image:
    result = font.render(text, scale=scale)
    return Image.frombytes("RGBA", (result.width, result.height), result.data)


def paste(canvas: Image.Image, font: mctext.Font, text: str, x: int, y: int, scale: int = TEXT_SCALE):
    rendered = render(font, mctext.MCText.parse(text), scale)
    canvas.alpha_composite(rendered, (x, y))
    return rendered.width


def draw_column(canvas: Image.Image, font: mctext.Font, title: str, x: int):
    y = PADDING
    paste(canvas, font, f"§7{title}", x, y)
    for line in SAMPLE_LINES:
        y += LINE_HEIGHT
        paste(canvas, font, line, x, y)


def draw_special_font(canvas: Image.Image, font: mctext.Font, font_id: str, title: str, color: str, x: int, y: int):
    paste(canvas, font, f"§7{title}", x, y)
    special = mctext.MCText().span("abcdefghij").color(color).font(font_id).build()
    sample = render(font, special, TEXT_SCALE)
    canvas.alpha_composite(sample, (x + COLUMN_WIDTH - sample.width - 5, y))


def draw_metrics(canvas: Image.Image, font: mctext.Font, x: int, top: int):
    draw = ImageDraw.Draw(canvas)
    line_end = x + COLUMN_WIDTH - 60
    metrics = [
        (CAP_ROW, (255, 85, 85), "§ccap"),
        (X_HEIGHT_ROW, (255, 170, 0), "§6x-height"),
        (BASELINE_ROW, (85, 255, 85), "§abaseline"),
        (DESCENT_ROW, (85, 85, 255), "§9descent"),
    ]
    for row, color, label in metrics:
        y = top + row * METRICS_SCALE
        draw.line([(x, y), (line_end, y)], fill=color, width=1)
        paste(canvas, font, label, line_end + 4, y - 4, LABEL_SCALE)
    sample = mctext.Font.modern().render(mctext.MCText.parse("Quick"), scale=METRICS_SCALE, shadow=False)
    canvas.alpha_composite(
        Image.frombytes("RGBA", (sample.width, sample.height), sample.data), (x, top)
    )


def create_showcase():
    width = PADDING * 4 + COLUMN_WIDTH * 3
    height = PADDING * 2 + LINE_HEIGHT * (len(SAMPLE_LINES) + 1)
    canvas = Image.new("RGBA", (width, height), BACKGROUND)

    modern = mctext.Font.modern()
    legacy = mctext.Font.legacy()
    draw_column(canvas, modern, f"Modern ({modern_version()})", PADDING)
    draw_column(canvas, legacy, "Legacy (1.8.9)", PADDING * 2 + COLUMN_WIDTH)

    right = PADDING * 3 + COLUMN_WIDTH * 2
    draw_special_font(canvas, modern, "minecraft:illageralt", "Illager", "red", right, PADDING)
    draw_special_font(canvas, modern, "minecraft:alt", "Enchanting", "green", right, PADDING + LINE_HEIGHT)
    draw_metrics(canvas, modern, right, PADDING + LINE_HEIGHT * 3 + 6)

    output = PROJECT_DIR / "showcase.png"
    canvas.save(output)
    print(f"Generated {output}")


if __name__ == "__main__":
    create_showcase()
