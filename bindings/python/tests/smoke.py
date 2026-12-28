import mctext


def raises_value_error(action):
    try:
        action()
    except ValueError:
        return True
    return False


# Text and everything on a span converts to Python values and back.
text = (
    mctext.MCText()
    .span("Vote")
    .color("#FFAA00")
    .click_event({"action": "run_command", "command": "/vote"})
    .then_sprite("block/stone")
    .build()
)
vote, stone = mctext.MCText.parse_json(text.to_json()).spans()
assert (vote.text, vote.color.rgb) == ("Vote", (255, 170, 0))
assert vote.click_event == {"action": "run_command", "command": "/vote"}
assert stone.object.sprite == "minecraft:block/stone"

# Bad input raises, and leaves the builder usable.
builder = mctext.MCText().span("x").bold()
assert raises_value_error(lambda: builder.color("not-a-color"))
assert builder.build().to_legacy() == "§lx"

# The bundled fonts and skins are in the package, and every option is accepted.
image = mctext.Font.modern().render(
    mctext.MCText().player_head("Notch").then(" Notch").build(),
    scale=2, shadow=False, max_width=100, align="center", color="gold",
    sampling="area", seed=1, tick=3, skins=mctext.Skins(),
)
assert len(image.data) == image.width * image.height * 4
assert mctext.Font.legacy().measure(mctext.MCText.parse("Hi")) == (8.0, 9.0)

print("python package smoke test passed")
