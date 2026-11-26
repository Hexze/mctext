import mctext

text = mctext.parse_json('[{"text":""},{"text":"Hi","color":"gold","bold":true}]')
assert text.plain_text() == "Hi"
assert text.to_legacy() == "§6§lHi"
assert (mctext.parse("a") + mctext.parse("b")).plain_text() == "ab"
assert mctext.strip_codes("§aGreen") == "Green"
try:
    mctext.MCText().span("x").color("not-a-color")
    raise AssertionError("unknown colors must raise")
except ValueError:
    pass

font = mctext.Font.modern()
objects = mctext.parse_json('[{"sprite":"block/water_still","color":"blue"},{"player":"Notch"}]')
image = font.render(objects, scale=2, tick=3, skins=mctext.Skins())
assert len(image.data) == image.width * image.height * 4
assert font.measure(mctext.parse("Hi")) == (8.0, 9.0)
assert font.animation_period(objects) == 64
assert mctext.Font.legacy().measure(mctext.parse("✫")) == (9.0, 9.0)

print("python package smoke test passed")
