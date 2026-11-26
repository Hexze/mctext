import mctext
from PIL import Image

font = mctext.Font.modern()

text = mctext.MCText().span("hello ").color("red").then("world!").color("gold").build()

result = font.render(text, scale=3)
img = Image.frombytes("RGBA", (result.width, result.height), result.data())

canvas = Image.new("RGBA", (200, 60), (24, 24, 24, 255))
canvas.alpha_composite(img, (10, 16))
canvas.save("python_output.png")
