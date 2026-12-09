import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";

const publicDir = path.resolve(process.cwd(), "public");
const cursorDir = path.join(publicDir, "cursors");
const css = fs.readFileSync(path.resolve(process.cwd(), "app/globals.css"), "utf-8");

const CURSORS = ["minecraft-arrow", "minecraft-hand"];

function readPngSize(filePath: string): { width: number; height: number } {
  const buffer = fs.readFileSync(filePath);
  assert.equal(buffer.subarray(0, 8).toString("hex"), "89504e470d0a1a0a", `${filePath} must be a PNG`);
  return { width: buffer.readUInt32BE(16), height: buffer.readUInt32BE(20) };
}

test("both pixel cursors exist at the safe 32x32 size", () => {
  for (const name of CURSORS) {
    const filePath = path.join(cursorDir, `${name}.png`);
    assert.ok(fs.existsSync(filePath), `public/cursors/${name}.png must exist`);
    assert.deepEqual(readPngSize(filePath), { width: 32, height: 32 });
    assert.ok(fs.statSync(filePath).size < 4096, `${name}.png must stay small enough to decode on every move`);
  }
});

test("the stylesheet points at the cursor files with a hotspot and a fallback", () => {
  assert.ok(css.includes('url("/cursors/minecraft-arrow.png") 2 2, default'));
  assert.ok(css.includes('url("/cursors/minecraft-hand.png") 8 2, pointer'));
});

test("the custom cursor is limited to fine pointers and keeps text and disabled states usable", () => {
  assert.match(css, /@media \(pointer: fine\)/, "touch screens must keep the system cursor");
  assert.match(css, /cursor: text;/, "inputs keep the text caret");
  assert.match(css, /cursor: not-allowed/, "disabled controls keep the blocked cursor");
});
