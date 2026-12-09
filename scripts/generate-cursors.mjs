/**
 * Draws the pixel-art cursors the site uses instead of the system pointer.
 *
 *   node scripts/generate-cursors.mjs
 *
 * Each cursor is 16x16 art scaled by 2 to a 32x32 PNG. 32x32 is the size every
 * browser and OS cursor path is built around, it stays far below the 128px cap
 * that Firefox and Chromium enforce, and it decodes in a few hundred bytes.
 * The art is white with a black outline so it reads on both the dark UI and the
 * bright 3D world, the same way the in-game pointer does.
 *
 * Set PREVIEW=1 to also write 8x enlargements to the system temp folder.
 *
 * No dependencies: a small RGBA PNG encoder, like scripts/generate-og.mjs uses.
 */

import { deflateSync } from "node:zlib";
import { writeFileSync, mkdirSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { tmpdir } from "node:os";
import { fileURLToPath } from "node:url";

const GRID = 16;
const SCALE = 2;
const SIZE = GRID * SCALE;

const OUTLINE = [0x0b, 0x0b, 0x0f, 242];
const FILL = [0xf8, 0xf8, 0xf5, 255];

/** Classic arrow: 'X' outline, '#' white fill, '.' transparent. */
const ARROW = [
  "X...............",
  "XX..............",
  "X#X.............",
  "X##X............",
  "X###X...........",
  "X####X..........",
  "X#####X.........",
  "X######X........",
  "X#######X.......",
  "X########X......",
  "X#####XXXX......",
  "X##X##X.........",
  "X#X.X##X........",
  "XX...X##X.......",
  "......X##X......",
  ".......XX.......",
];

/** Open hand for links and buttons, drawn one finger up like a pointing hand. */
const HAND = [
  "................",
  "....XX..........",
  "...X##X.........",
  "...X##X.........",
  "...X##X.........",
  "...X##X.........",
  "...X##X.........",
  "...X##XXX.......",
  "...X##X##XX.....",
  "...X##X##X#X....",
  "XX.X##X##X#X....",
  "X#XX#########X..",
  "X##X#########X..",
  ".X###########X..",
  "..X##########X..",
  "...XXXXXXXXXX...",
];

const CURSORS = [
  { name: "minecraft-arrow", art: ARROW, hotspot: [2, 2] },
  { name: "minecraft-hand", art: HAND, hotspot: [8, 2] },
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
function raster(art, scale, background) {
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
      const [r, g, b, a] = cell === "X" ? OUTLINE : FILL;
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

function encodePng({ side, pixels }) {
  const raw = Buffer.alloc((side * 4 + 1) * side);
  for (let y = 0; y < side; y++) {
    const rowStart = y * (side * 4 + 1);
    raw[rowStart] = 0; // filter: none
    pixels.copy(raw, rowStart + 1, y * side * 4, (y + 1) * side * 4);
  }

  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(side, 0);
  ihdr.writeUInt32BE(side, 4);
  ihdr[8] = 8; // bit depth
  ihdr[9] = 6; // colour type: truecolour with alpha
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
    // Drawn on the site's dark surface, so the white fill is visible.
    writeFileSync(previewPath, encodePng(raster(cursor.art, 8, [0x12, 0x12, 0x15])));
    console.log(`preview ${previewPath}`);
  }
}
