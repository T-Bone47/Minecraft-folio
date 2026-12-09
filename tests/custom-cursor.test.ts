import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { advanceEffectAge } from "@/lib/cursorTelemetry";

const publicDir = path.resolve(process.cwd(), "public");
const cursorDir = path.join(publicDir, "cursors");
const css = fs.readFileSync(path.resolve(process.cwd(), "app/globals.css"), "utf-8");
const layout = fs.readFileSync(path.resolve(process.cwd(), "app/layout.tsx"), "utf-8");
const fxSource = fs.readFileSync(
  path.resolve(process.cwd(), "components/ambient/CursorTelemetryFX.tsx"),
  "utf-8"
);

const CURSORS = [
  "minecraft-arrow",
  "minecraft-hand",
  "minecraft-text",
  "minecraft-grab",
  "minecraft-denied",
];

function readPngSize(filePath: string): { width: number; height: number } {
  const buffer = fs.readFileSync(filePath);
  assert.equal(buffer.subarray(0, 8).toString("hex"), "89504e470d0a1a0a", `${filePath} must be a PNG`);
  return { width: buffer.readUInt32BE(16), height: buffer.readUInt32BE(20) };
}

test("all five Chrome Era x Minecraft pixel cursors exist at the safe 32x32 size", () => {
  for (const name of CURSORS) {
    const filePath = path.join(cursorDir, `${name}.png`);
    assert.ok(fs.existsSync(filePath), `public/cursors/${name}.png must exist`);
    assert.deepEqual(readPngSize(filePath), { width: 32, height: 32 });
    assert.ok(fs.statSync(filePath).size < 4096, `${name}.png must stay small enough to decode on every move`);
  }
});

test("the stylesheet binds all five cursor states with exact hotspots and keyword fallbacks", () => {
  assert.ok(css.includes('url("/cursors/minecraft-arrow.png") 2 2, default'));
  assert.ok(css.includes('url("/cursors/minecraft-hand.png") 4 2, pointer'));
  assert.ok(css.includes('url("/cursors/minecraft-text.png") 15 16, text'));
  assert.ok(css.includes('url("/cursors/minecraft-grab.png") 16 16, grab'));
  assert.ok(css.includes('url("/cursors/minecraft-denied.png") 16 16, not-allowed'));
});

test("the custom cursor is limited to fine pointers and wires interactive, text, grab, and disabled states", () => {
  assert.match(css, /@media \(pointer: fine\)/, "touch screens must keep the system cursor");
  assert.match(css, /cursor:\s*var\(--cursor-text\)/, "text inputs use the cyan telemetry I-beam");
  assert.match(css, /cursor:\s*var\(--cursor-grab\)/, "sliders and draggable surfaces use the power gauntlet");
  assert.match(css, /cursor:\s*var\(--cursor-denied\)/, "disabled controls use the redstone barrier cross");
});

test("CursorTelemetryFX is mounted globally and stays non-blocking, motion-safe, and pointer-lock safe", () => {
  assert.ok(layout.includes("<CursorTelemetryFX />"), "RootLayout must mount CursorTelemetryFX");
  assert.ok(fxSource.includes("pointer-events-none"), "FX canvas must never intercept clicks");
  assert.ok(fxSource.includes("prefers-reduced-motion: reduce"), "FX must respect reduced motion");
  assert.ok(fxSource.includes("pointerLockElement"), "FX must suspend cleanly during /world pointer lock");
  assert.ok(fxSource.includes("pointer: fine"), "FX must run only on fine pointers");
});

test("advanceEffectAge paints the first frame even after a stall, then ages in real wall-clock time", () => {
  const burst = { age: 0, life: 230, painted: false };
  assert.equal(advanceEffectAge(burst, 500), true, "first frame survives a 500 ms stall so it paints once");
  assert.equal(burst.painted, true);
  assert.equal(burst.age, 32);
  assert.equal(advanceEffectAge(burst, 200), false, "subsequent slow frame expires in real wall-clock time");

  const zeroDeltaFirst = { age: 0, life: 180, painted: false };
  assert.equal(advanceEffectAge(zeroDeltaFirst, 0), true);
  assert.equal(zeroDeltaFirst.painted, true);
  assert.equal(advanceEffectAge(zeroDeltaFirst, 180), false);
});
