const { writeFileSync } = require("fs");
const { createCanvas } = require("canvas");
const { MCText, Font } = require("@hexze/mctext");

const font = Font.modern();

const text = new MCText()
  .span("hello ")
  .color("red")
  .then("world!")
  .color("gold")
  .build();

const result = font.render(text, { scale: 3 });

const canvas = createCanvas(200, 60);
const ctx = canvas.getContext("2d");
ctx.fillStyle = "rgb(24, 24, 24)";
ctx.fillRect(0, 0, canvas.width, canvas.height);

const tmp = createCanvas(result.width(), result.height());
const tmpCtx = tmp.getContext("2d");
const imageData = tmpCtx.createImageData(result.width(), result.height());
imageData.data.set(result.data());
tmpCtx.putImageData(imageData, 0, 0);
ctx.drawImage(tmp, 10, 16);

writeFileSync("javascript_output.png", canvas.toBuffer("image/png"));
