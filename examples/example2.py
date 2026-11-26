import mctext
from PIL import Image

font = mctext.Font.modern()

legacy = mctext.MCText.parse("§cr§6a§ei§an§bb§9o§dw §ftext")

bold = (
    mctext.MCText()
    .span("bold ")
    .color("red")
    .bold()
    .then("& ")
    .color("gray")
    .then("italic")
    .color("aqua")
    .italic()
    .build()
)

wrapped = (
    mctext.MCText().span("this text wraps across multiple lines").color("gold").build()
)

canvas = Image.new("RGBA", (300, 120), (24, 24, 24, 255))
for text, y in [(legacy, 8), (bold, 36), (wrapped, 64)]:
    result = font.render(text, scale=2, max_width=130)
    img = Image.frombytes("RGBA", (result.width, result.height), result.data())
    canvas.alpha_composite(img, (10, y))

canvas.save("python_output2.png")
