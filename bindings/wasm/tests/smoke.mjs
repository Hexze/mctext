import assert from "node:assert/strict";
import { createRequire } from "node:module";

import { MCText } from "@hexze/mctext";
import { Font, MCText as RenderMCText, Skins } from "@hexze/mctext/render";

// Text and everything on a span converts to JavaScript values and back.
const text = new MCText()
    .span("Vote")
    .color("#FFAA00")
    .clickEvent({ action: "run_command", command: "/vote" })
    .thenSprite("block/stone")
    .build();
const [vote, stone] = MCText.parseJson(text.toJson()).spans();
assert.equal(vote.text, "Vote");
assert.deepEqual(vote.color.rgb, [255, 170, 0]);
assert.deepEqual(vote.clickEvent, { action: "run_command", command: "/vote" });
assert.equal(stone.object.sprite, "minecraft:block/stone");

// Bad input throws, and leaves the builder usable.
const builder = new MCText().span("x").bold();
assert.throws(() => builder.color("not-a-color"));
assert.equal(builder.build().toLegacy(), "§lx");

// The bundled fonts and skins are in the package, and every option is accepted.
const image = Font.modern().render(
    new RenderMCText().playerHead("Notch").then(" Notch").build(),
    {
        scale: 2, shadow: false, maxWidth: 100, align: "center", color: "gold",
        sampling: "area", seed: 1, tick: 3, skins: new Skins(),
    },
);
assert.equal(image.data.length, image.width * image.height * 4);
assert.deepEqual(Font.legacy().measure(RenderMCText.parse("Hi")), { width: 8, height: 9 });

// Both entry points also load with require.
const require = createRequire(import.meta.url);
assert.equal(require("@hexze/mctext").MCText.parse("§cRed").plainText(), "Red");
assert.ok(require("@hexze/mctext/render").Font.modern());

console.log("npm package smoke test passed");
