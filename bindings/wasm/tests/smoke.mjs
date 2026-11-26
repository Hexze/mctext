import assert from "node:assert/strict";
import { createRequire } from "node:module";

import { MCText, stripCodes } from "@hexze/mctext";
import { Font, MCText as RenderMCText, Skins } from "@hexze/mctext/render";

const require = createRequire(import.meta.url);

const text = MCText.parseJson('[{"text":""},{"text":"Hi","color":"gold","bold":true}]');
assert.equal(text.plainText(), "Hi");
assert.equal(text.toLegacy(), "§6§lHi");
assert.equal(stripCodes("§aGreen"), "Green");
assert.throws(() => new MCText().span("x").color("not-a-color"));

const required = require("@hexze/mctext");
assert.equal(required.MCText.parse("§cRed").plainText(), "Red");

const font = Font.modern();
const sprites = RenderMCText.parseJson('[{"sprite":"block/water_still","color":"blue"},{"player":"Notch"}]');
const image = font.render(sprites, { scale: 2, tick: 3 });
assert.equal(image.data.length, image.width * image.height * 4);
assert.deepEqual(font.measure(RenderMCText.parse("Hi")), { width: 8, height: 9 });
assert.equal(font.animationPeriod(sprites), 64);
assert.ok(font.renderWithSkins(sprites, new Skins(), {}).width > 0);
assert.ok(Font.legacy().measure(RenderMCText.parse("✫")).width === 9);

console.log("npm package smoke test passed");
