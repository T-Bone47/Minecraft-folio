/**
 * Verifies that every committed generated PDF and pixel-art cursor PNG in
 * /public matches a fresh render from its source generator, without writing
 * files on disk.
 *
 *   npm run assets:verify
 */

import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { inflateSync } from "node:zlib";
import { roleResumes } from "../data/roleResumes";
import { siteAssets } from "../data/site";
import { renderFullResumePdf, renderRoleResumePdf } from "./generate-role-resumes";
import { CURSORS, SCALE, raster } from "./generate-cursors.mjs";

const PNG_SIGNATURE = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);

function decodePngRgba(buffer: Buffer): { width: number; height: number; pixels: Buffer } {
  if (buffer.length < 24 || !buffer.subarray(0, 8).equals(PNG_SIGNATURE)) {
    throw new Error("Invalid PNG header");
  }
  let offset = 8;
  let width = 0;
  let height = 0;
  const idatParts: Buffer[] = [];

  while (offset + 8 <= buffer.length) {
    const length = buffer.readUInt32BE(offset);
    const type = buffer.subarray(offset + 4, offset + 8).toString("ascii");
    const dataStart = offset + 8;
    const dataEnd = dataStart + length;
    if (dataEnd + 4 > buffer.length) break;

    const data = buffer.subarray(dataStart, dataEnd);
    if (type === "IHDR") {
      width = data.readUInt32BE(0);
      height = data.readUInt32BE(4);
    } else if (type === "IDAT") {
      idatParts.push(data);
    } else if (type === "IEND") {
      break;
    }
    offset = dataEnd + 4;
  }

  const raw = inflateSync(Buffer.concat(idatParts));
  const rowBytes = width * 4;
  const pixels = Buffer.alloc(rowBytes * height);
  for (let y = 0; y < height; y += 1) {
    const scanStart = y * (rowBytes + 1);
    if (raw[scanStart] !== 0) {
      throw new Error(`Unexpected PNG filter byte ${raw[scanStart]} on row ${y}`);
    }
    raw.copy(pixels, y * rowBytes, scanStart + 1, scanStart + 1 + rowBytes);
  }
  return { width, height, pixels };
}

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const failures: string[] = [];

for (const resume of roleResumes) {
  const path = resolve(root, "public", resume.fileName);
  const actual = readFileSync(path);
  const expected = renderRoleResumePdf(resume);
  if (!actual.equals(expected)) {
    failures.push(`public/${resume.fileName} is out of date with data/roleResumes.ts (run: npm run resume:build)`);
  }
}

const fullName = siteAssets.resumePdf.replace(/^\//, "");
const actualFull = readFileSync(resolve(root, "public", fullName));
const expectedFull = renderFullResumePdf();
if (!actualFull.equals(expectedFull)) {
  failures.push(`public/${fullName} is out of date with data/fullResume.ts (run: npm run resume:build)`);
}

for (const cursor of CURSORS) {
  const filePath = resolve(root, "public/cursors", `${cursor.name}.png`);
  const actualPng = readFileSync(filePath);
  const decoded = decodePngRgba(actualPng);
  const expected = raster(cursor.art, SCALE);
  if (decoded.width !== expected.side || decoded.height !== expected.side || !decoded.pixels.equals(expected.pixels)) {
    failures.push(`public/cursors/${cursor.name}.png is out of date with scripts/generate-cursors.mjs (run: node scripts/generate-cursors.mjs)`);
  }
}

if (failures.length > 0) {
  console.error("Generated asset drift detected:");
  for (const failure of failures) console.error(`  - ${failure}`);
  process.exit(1);
}

console.log(`assets:verify passed (${roleResumes.length + 1} PDFs, ${CURSORS.length} cursor PNGs)`);
