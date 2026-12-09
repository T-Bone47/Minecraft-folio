/**
 * Draws the Minecraft x Chrome Era pixel-art cursor suite.
 *
 *   node scripts/generate-cursors.mjs
 *
 * Each cursor is 16x16 multi-tone pixel art scaled by 2 to a 32x32 PNG.
 * 32x32 stays far below browser icon caps (128px in Chromium/Firefox) and
 * decodes instantaneously with crisp pixel-art edges.
 *
 * Set PREVIEW=1 to write 8x enlargements (on dark carbon #171a20) into the OS
 * temp folder for visual inspection.
 *
 * Zero external dependencies: small RGBA PNG encoder matching scripts/generate-og.mjs.
 */

import { deflateSync } from "node:zlib";
import { writeFileSync, mkdirSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { tmpdir } from "node:os";
import { fileURLToPath } from "node:url";

export const GRID = 16;
export const SCALE = 2;
export const SIZE = GRID * SCALE;

/** Chrome Era + Minecraft voxel palette. */
const PALETTE = {
  K: [0x0b, 0x0c, 0x10, 245], // Obsidian outline
  W: [0xf1, 0xf5, 0xf9, 255], // Bright chrome specular bevel
  S: [0xc8, 0xcd, 0xd2, 255], // Brushed chrome silver
  G: [0x4b, 0x52, 0x5d, 255], // Machine graphite shadow
  C: [0x22, 0x26, 0x2e, 255], // Carbon grip
  R: [0xd7, 0x1d, 0x35, 255], // Chrome Era racing red / redstone
  P: [0xff, 0x4b, 0x62, 255], // Hot redstone glow
  D: [0x22, 0xd3, 0xee, 255], // Diamond / DRS telemetry cyan
  L: [0xa5, 0xf3, 0xfc, 255], // Ice diamond glint
  Y: [0xea, 0xbf, 0x52, 255], // Golden circuit accent
};

/**
 * Default cursor: Chrome Era Diamond-Tipped Aero Dart.
 * Faceted chrome bevels, carbon tail fin, glowing redstone core, ice-diamond tip.
 * Hotspot [2, 2] lands squarely on the sharp top-left diamond tip.
 */
const ARROW = [
  "KK..............",
  "KLK.............",
  "KLDK............",
  "KWLWK...........",
  "KWWDWK..........",
  "KWSWDWK.........",
  "KWSPRSWK........",
  "KWWRPRWSK.......",
  "KWSPRRGGGK......",
  "KWSSGGGGGGK.....",
  "KWGKKKKKKKK.....",
  "KWK.KCSGK.......",
  "KK...KCRGK......",
  "......KCRGK.....",
  ".......KCGK.....",
  "........KK......",
];

/**
 * Interactive pointer cursor: Chrome-Forged Diamond & Redstone Pickaxe.
 * Curved voxel pickaxe head tipped in diamond cyan with a glowing redstone
 * collar and carbon-wrapped racing handle. Hotspot [4, 4] sits on the front tip.
 */
const PICKAXE = [
  ".KKK............",
  ".KLDKKK.........",
  "..KDDWWKKK......",
  "...KSSWWWRKK....",
  "....KKSSPRSWKK..",
  "......KSRSWWDKK.",
  ".......KCSKKDLK.",
  ".......KCRK.KKK.",
  "........KCSK....",
  "........KCRK....",
  ".........KCSK...",
  ".........KCRK...",
  "..........KCSK..",
  "..........KCRK..",
  "...........KKK..",
  "................",
];

/**
 * Text caret cursor: Telemetry Cyan & Chrome Pixel I-Beam.
 * Hotspot [15, 16] sits dead center on the 1px spine.
 */
const TEXT_BEAM = [
  "...KKKKKKKKK....",
  "...KDDWWWDDK....",
  "...KKKKWKKKK....",
  "......KWK.......",
  "......KDK.......",
  "......KWK.......",
  "......KDK.......",
  "......KWK.......",
  "......KDK.......",
  "......KWK.......",
  "......KDK.......",
  "......KWK.......",
  "......KDK.......",
  "...KKKKWKKKK....",
  "...KDDWWWDDK....",
  "...KKKKKKKKK....",
];

/**
 * Grab / drag / slider cursor: Chrome & Redstone Power Gauntlet.
 * Diamond-tipped pixel fingers, redstone palm reactor, carbon racing cuff.
 * Hotspot [16, 16] centered in the palm.
 */
const GAUNTLET = [
  "......KK.KK.....",
  "....KKLK.KLKK...",
  "...KLWKWWKWKK...",
  "...KWSWSWSWDK...",
  ".KKKWSWSWSWDK...",
  "KLWKWSWSWSWSK...",
  "KDWKWWWWWWWWK...",
  ".KWSWSSSSSSSK...",
  ".KWWSSSPRRSSK...",
  "..KWSSSPRRSSK...",
  "..KWSSSRRRSSK...",
  "...KSSGGGGSK....",
  "...KCCCCCCCCK...",
  "....KCRRRRCK....",
  "....KKKKKKKK....",
  "................",
];

/**
 * Disabled / blocked cursor: Minecraft Redstone Barrier Cross.
 * Hotspot [16, 16] centered at the intersection.
 */
const DENIED = [
  "................",
  ".KKK........KKK.",
  ".KPKK......KKRK.",
  ".KPPKK....KKRRK.",
  "..KPPKK..KKRRK..",
  "...KPPKKKKRRK...",
  "....KPPPRRRK....",
  ".....KPPRRK.....",
  ".....KPPRRK.....",
  "....KPPPRRRK....",
  "...KPPKKKKRRK...",
  "..KPPKK..KKRRK..",
  ".KPPKK....KKRRK.",
  ".KPKK......KKRK.",
  ".KKK........KKK.",
  "................",
];

export const CURSORS = [
  { name: "minecraft-arrow", art: ARROW, hotspot: [2, 2] },
  { name: "minecraft-hand", art: PICKAXE, hotspot: [4, 2] },
  { name: "minecraft-text", art: TEXT_BEAM, hotspot: [15, 16] },
  { name: "minecraft-grab", art: GAUNTLET, hotspot: [16, 16] },
  { name: "minecraft-denied", art: DENIED, hotspot: [16, 16] },
];

const CRC_TABLE = (() => {
  const table = new Int32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    table[n] = c;
  }
  return table;
})();

function crc32(buf) {
  let c = 0xffffffff;
  for (let i = 0; i < buf.length; i++) c = CRC_TABLE[(c ^ buf[i]) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}

function chunk(type, data) {
  const length = Buffer.alloc(4);
  length.writeUInt32BE(data.length, 0);
  const typeAndData = Buffer.concat([Buffer.from(type, "ascii"), data]);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(typeAndData), 0);
  return Buffer.concat([length, typeAndData, crc]);
}

/** RGBA pixels for one art grid at `scale` pixels per art cell. */
export function raster(art, scale, background) {
  const side = art.length * scale;
  const pixels = Buffer.alloc(side * side * 4);
  if (background) {
    for (let i = 0; i < pixels.length; i += 4) {
      pixels[i] = background[0];
      pixels[i + 1] = background[1];
      pixels[i + 2] = background[2];
      pixels[i + 3] = 255;
    }
  }
  for (let row = 0; row < art.length; row++) {
    const line = art[row];
    for (let col = 0; col < line.length; col++) {
      const cell = line[col];
      if (cell === ".") continue;
      const rgba = PALETTE[cell];
      if (!rgba) throw new Error(`Unknown palette key "${cell}" at row ${row}, col ${col}`);
      const [r, g, b, a] = rgba;
      for (let dy = 0; dy < scale; dy++) {
        for (let dx = 0; dx < scale; dx++) {
          const x = col * scale + dx;
          const y = row * scale + dy;
          const offset = (y * side + x) * 4;
          pixels[offset] = r;
          pixels[offset + 1] = g;
          pixels[offset + 2] = b;
          pixels[offset + 3] = a;
        }
      }
    }
  }
  return { side, pixels };
}

export function encodePng({ side, pixels }) {
  const raw = Buffer.alloc((side * 4 + 1) * side);
  for (let y = 0; y < side; y++) {
    const rowStart = y * (side * 4 + 1);
    raw[rowStart] = 0;
    pixels.copy(raw, rowStart + 1, y * side * 4, (y + 1) * side * 4);
  }

  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(side, 0);
  ihdr.writeUInt32BE(side, 4);
  ihdr[8] = 8;
  ihdr[9] = 6;
  ihdr[10] = 0;
  ihdr[11] = 0;
  ihdr[12] = 0;

  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk("IHDR", ihdr),
    chunk("IDAT", deflateSync(raw, { level: 9 })),
    chunk("IEND", Buffer.alloc(0)),
  ]);
}

function main() {
  const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
  const outDir = resolve(root, "public/cursors");
  mkdirSync(outDir, { recursive: true });

  for (const cursor of CURSORS) {
    if (cursor.art.length !== GRID || cursor.art.some((row) => row.length !== GRID)) {
      throw new Error(`${cursor.name} must be a ${GRID}x${GRID} grid`);
    }
    const png = encodePng(raster(cursor.art, SCALE));
    const outPath = resolve(outDir, `${cursor.name}.png`);
    writeFileSync(outPath, png);
    console.log(`${cursor.name}.png ${SIZE}x${SIZE} hotspot ${cursor.hotspot.join(" ")} (${png.length} bytes)`);

    if (process.env.PREVIEW) {
      const previewPath = resolve(tmpdir(), `${cursor.name}-preview.png`);
      // Render against Chrome Era carbon surface (#171a20) for visual inspection.
      writeFileSync(previewPath, encodePng(raster(cursor.art, 8, [0x17, 0x1a, 0x20])));
      console.log(`preview ${previewPath}`);
    }
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main();
}
