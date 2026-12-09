/**
 * Small, dependency-free PDF-1.4 writer used to render the role-targeted
 * resumes. It supports exactly what a resume needs: wrapped text, bold and
 * italic Helvetica runs, horizontal rules, and clickable link annotations,
 * over as many pages as the content needs.
 *
 * All text is transliterated to printable ASCII before it is written, because
 * the built-in Helvetica fonts are used without an embedded encoding table.
 */

export const PAGE_WIDTH = 612;
export const PAGE_HEIGHT = 792;
export const MARGIN = 36;
export const CONTENT_WIDTH = PAGE_WIDTH - MARGIN * 2;
const BOTTOM_LIMIT = 48;

export type Rgb = readonly [number, number, number];

export const INK: Rgb = [0.1, 0.1, 0.12];
export const BODY: Rgb = [0.2, 0.2, 0.24];
export const MUTED: Rgb = [0.4, 0.4, 0.45];
export const LINK: Rgb = [0.05, 0.3, 0.7];
export const ACCENT: Rgb = [0.9, 0.5, 0];

export type FontKey = "regular" | "bold" | "italic";

const FONT_RESOURCE: Record<FontKey, string> = {
  regular: "F1",
  bold: "F2",
  italic: "F3",
};

// Printable ASCII advances in 1/1000 em, for Helvetica and Helvetica-Bold.
const HELVETICA = [
  278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278,
  556, 556, 556, 556, 556, 556, 556, 556, 556, 556,
  278, 278, 584, 584, 584, 556, 1015,
  667, 667, 722, 722, 667, 611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667,
  778, 722, 667, 611, 722, 667, 944, 667, 667, 611,
  278, 278, 278, 469, 556, 333,
  556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500, 222, 833, 556, 556, 556,
  556, 333, 500, 278, 556, 500, 722, 500, 500, 500,
  334, 260, 334, 584,
];

const HELVETICA_BOLD = [
  278, 333, 474, 556, 556, 889, 722, 238, 333, 333, 389, 584, 278, 333, 278, 278,
  556, 556, 556, 556, 556, 556, 556, 556, 556, 556,
  333, 333, 584, 584, 584, 611, 975,
  722, 722, 722, 722, 667, 611, 778, 722, 278, 556, 722, 611, 833, 722, 778, 667,
  778, 722, 667, 611, 722, 667, 944, 667, 667, 611,
  333, 278, 333, 584, 556, 333,
  556, 611, 556, 611, 556, 333, 611, 611, 278, 278, 556, 278, 889, 611, 611, 611,
  611, 389, 556, 333, 611, 556, 778, 556, 556, 500,
  389, 280, 389, 584,
];

/** Maps the typographic characters used in the resume text onto ASCII. */
export function toAscii(text: string): string {
  return text
    .replace(/[\u2018\u2019\u201B]/g, "'")
    .replace(/[\u201C\u201D]/g, '"')
    .replace(/[\u2013\u2014\u2212]/g, "-")
    .replace(/\u00B7/g, "|")
    .replace(/\u2022/g, "*")
    .replace(/\u2192/g, "->")
    .replace(/\u2264/g, "<=")
    .replace(/\u2265/g, ">=")
    .replace(/\u00A0/g, " ")
    .replace(/[^\x20-\x7E]/g, "?");
}

export function measure(text: string, size: number, font: FontKey = "regular"): number {
  const table = font === "bold" ? HELVETICA_BOLD : HELVETICA;
  let width = 0;
  for (const char of toAscii(text)) {
    const code = char.charCodeAt(0);
    width += code >= 32 && code <= 126 ? table[code - 32] : 556;
  }
  return (width * size) / 1000;
}

/** Breaks text into lines that fit `width`, never splitting a word. */
export function wrap(text: string, size: number, width: number, font: FontKey = "regular"): string[] {
  const words = toAscii(text).split(/\s+/).filter(Boolean);
  const lines: string[] = [];
  let line = "";
  for (const word of words) {
    const candidate = line ? `${line} ${word}` : word;
    if (measure(candidate, size, font) <= width || !line) {
      line = candidate;
    } else {
      lines.push(line);
      line = word;
    }
  }
  if (line) lines.push(line);
  return lines;
}

export interface TextOptions {
  font?: FontKey;
  size?: number;
  color?: Rgb;
  /** Horizontal offset from the left margin. */
  indent?: number;
  /** Column width; defaults to the rest of the content width. */
  width?: number;
  /** Extra space added after the last line. */
  after?: number;
}

export interface Annotation {
  page: number;
  rect: [number, number, number, number];
  uri: string;
}

export class PdfBuilder {
  private pages: string[] = [];
  private annotations: Annotation[] = [];
  private current = 0;
  private y = 0;

  constructor() {
    this.startPage();
  }

  get pageCount(): number {
    return this.pages.length;
  }

  get cursor(): number {
    return this.y;
  }

  private startPage(): void {
    const header = `${ACCENT[0]} ${ACCENT[1]} ${ACCENT[2]} rg ${MARGIN} ${PAGE_HEIGHT - 50} ${CONTENT_WIDTH} 2 re f\n`;
    this.pages.push(header);
    this.current = this.pages.length - 1;
    this.y = PAGE_HEIGHT - MARGIN - 18;
  }

  /** Starts a new page when `height` would cross the bottom margin. */
  ensure(height: number): void {
    if (this.y - height < BOTTOM_LIMIT) this.startPage();
  }

  space(height: number): void {
    this.y -= height;
  }

  /** Places the cursor at an absolute height, used after the page header. */
  moveTo(y: number): void {
    this.y = y;
  }

  private emit(source: string): void {
    this.pages[this.current] += source;
  }

  text(value: string, x: number, y: number, font: FontKey = "regular", size = 9, color: Rgb = INK): void {
    const escaped = toAscii(value).replace(/\\/g, "\\\\").replace(/\(/g, "\\(").replace(/\)/g, "\\)");
    this.emit(
      `BT /${FONT_RESOURCE[font]} ${size} Tf ${color[0]} ${color[1]} ${color[2]} rg 1 0 0 1 ${x} ${y} Tm (${escaped}) Tj ET\n`
    );
  }

  /** Draws text at the right edge of the content column. */
  textRight(value: string, y: number, font: FontKey = "regular", size = 9, color: Rgb = MUTED): void {
    const width = measure(value, size, font);
    this.text(value, PAGE_WIDTH - MARGIN - width, y, font, size, color);
  }

  rule(y: number, color: Rgb = MUTED, lineWidth = 1, from = MARGIN, to = PAGE_WIDTH - MARGIN): void {
    this.emit(`${lineWidth} w ${color[0]} ${color[1]} ${color[2]} RG ${from} ${y} m ${to} ${y} l S\n`);
  }

  link(value: string, x: number, y: number, size: number, uri: string, font: FontKey = "regular"): void {
    const width = measure(value, size, font);
    this.text(value, x, y, font, size, LINK);
    this.emit(`${0.6} w ${LINK[0]} ${LINK[1]} ${LINK[2]} RG ${x} ${y - 1.4} m ${x + width} ${y - 1.4} l S\n`);
    this.annotations.push({ page: this.current, rect: [x, y - 2, x + width, y + size], uri });
  }

  /** A wrapped paragraph. Returns the number of lines drawn. */
  paragraph(value: string, options: TextOptions = {}): number {
    const font = options.font ?? "regular";
    const size = options.size ?? 8.6;
    const indent = options.indent ?? 0;
    const width = options.width ?? CONTENT_WIDTH - indent;
    const lineHeight = size * 1.32;
    const lines = wrap(value, size, width, font);
    for (const line of lines) {
      this.ensure(lineHeight);
      this.text(line, MARGIN + indent, this.y, font, size, options.color ?? BODY);
      this.y -= lineHeight;
    }
    this.y -= options.after ?? 0;
    return lines.length;
  }

  /** A bullet with a hanging indent, so wrapped lines stay indented. */
  bullet(value: string, options: TextOptions = {}): void {
    const size = options.size ?? 8.4;
    const indent = options.indent ?? 6;
    const width = CONTENT_WIDTH - indent - 8;
    const lineHeight = size * 1.32;
    const lines = wrap(value, size, width, "regular");
    lines.forEach((line, index) => {
      this.ensure(lineHeight);
      if (index === 0) this.text("-", MARGIN + indent, this.y, "regular", size, options.color ?? BODY);
      this.text(line, MARGIN + indent + 8, this.y, "regular", size, options.color ?? BODY);
      this.y -= lineHeight;
    });
    this.y -= options.after ?? 0;
  }

  /** A numbered section heading with the rule that separates it from body text. */
  section(title: string): void {
    this.ensure(46);
    this.y -= 6;
    this.text(title, MARGIN, this.y, "bold", 10, INK);
    this.y -= 5;
    this.rule(this.y, ACCENT, 1.4);
    this.y -= 13;
  }

  build(): Buffer {
    const pageCount = this.pages.length;
    const fontBase = 3 + pageCount * 2; // F1 object number
    const annotBase = fontBase + 3;

    const objects: string[] = [];
    objects.push("<< /Type /Catalog /Pages 2 0 R >>");
    objects.push(`<< /Type /Pages /Kids [${this.pages.map((_, index) => `${3 + index} 0 R`).join(" ")}] /Count ${pageCount} >>`);

    for (let index = 0; index < pageCount; index += 1) {
      const annots = this.annotations
        .map((annotation, order) => ({ annotation, order }))
        .filter((entry) => entry.annotation.page === index)
        .map((entry) => `${annotBase + entry.order} 0 R`);
      const annotsRef = annots.length ? ` /Annots [${annots.join(" ")}]` : "";
      objects.push(
        `<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${PAGE_WIDTH} ${PAGE_HEIGHT}] /Contents ${3 + pageCount + index} 0 R ` +
          `/Resources << /Font << /F1 ${fontBase} 0 R /F2 ${fontBase + 1} 0 R /F3 ${fontBase + 2} 0 R >> >>${annotsRef} >>`
      );
    }

    for (const page of this.pages) {
      const stream = page;
      objects.push(`<< /Length ${Buffer.byteLength(stream, "utf-8")} >>\nstream\n${stream}\nendstream`);
    }

    objects.push("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>");
    objects.push("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>");
    objects.push("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Oblique /Encoding /WinAnsiEncoding >>");

    for (const annotation of this.annotations) {
      objects.push(
        `<< /Type /Annot /Subtype /Link /Rect [${annotation.rect.join(" ")}] /Border [0 0 0] ` +
          `/A << /S /URI /URI (${annotation.uri}) >> >>`
      );
    }

    let offset = "%PDF-1.4\n".length;
    const xref = ["0000000000 65535 f \n"];
    const body: Buffer[] = [];
    for (let index = 0; index < objects.length; index += 1) {
      xref.push(`${String(offset).padStart(10, "0")} 00000 n \n`);
      const bytes = Buffer.from(`${index + 1} 0 obj\n${objects[index]}\nendobj\n`, "utf-8");
      offset += bytes.length;
      body.push(bytes);
    }

    const xrefOffset = offset;
    const trailer = `xref\n0 ${objects.length + 1}\n${xref.join("")}trailer\n<< /Size ${objects.length + 1} /Root 1 0 R >>\nstartxref\n${xrefOffset}\n%%EOF\n`;

    return Buffer.concat([Buffer.from("%PDF-1.4\n", "utf-8"), ...body, Buffer.from(trailer, "utf-8")]);
  }
}
