use image::{ImageEncoder, Rgba, RgbaImage, codecs::png::PngEncoder};
use std::f64::consts::PI;
use std::path::Path;

pub const OG_WIDTH: u32 = 1200;
pub const OG_HEIGHT: u32 = 630;

const BG: [u8; 3] = [0x0e, 0x0e, 0x13];
const GRID: [u8; 3] = [0x1c, 0x1c, 0x24];
const ORANGE: [u8; 3] = [0xff, 0x80, 0x00];
const CYAN: [u8; 3] = [0x00, 0xd2, 0xbe];
const YELLOW: [u8; 3] = [0xfa, 0xcc, 0x15];
const GREEN: [u8; 3] = [0x34, 0xd3, 0x99];
const WHITE: [u8; 3] = [0xf4, 0xf4, 0xf5];
const MUTED: [u8; 3] = [0xa1, 0xa1, 0xaa];
const FAINT: [u8; 3] = [0x5a, 0x5a, 0x66];

fn glyph_spec(c: char) -> &'static str {
    match c {
        'A' => ".###.|#...#|#...#|#####|#...#|#...#|#...#",
        'B' => "####.|#...#|#...#|####.|#...#|#...#|####.",
        'C' => ".###.|#...#|#....|#....|#....|#...#|.###.",
        'D' => "####.|#...#|#...#|#...#|#...#|#...#|####.",
        'E' => "#####|#....|#....|####.|#....|#....|#####",
        'F' => "#####|#....|#....|####.|#....|#....|#....",
        'G' => ".###.|#...#|#....|#.###|#...#|#...#|.###.",
        'H' => "#...#|#...#|#...#|#####|#...#|#...#|#...#",
        'I' => "#####|..#..|..#..|..#..|..#..|..#..|#####",
        'J' => "...##|....#|....#|....#|#...#|#...#|.###.",
        'K' => "#...#|#..#.|#.#..|##...|#.#..|#..#.|#...#",
        'L' => "#....|#....|#....|#....|#....|#....|#####",
        'M' => "#...#|##.##|#.#.#|#.#.#|#...#|#...#|#...#",
        'N' => "#...#|##..#|#.#.#|#.#.#|#..##|#...#|#...#",
        'O' => ".###.|#...#|#...#|#...#|#...#|#...#|.###.",
        'P' => "####.|#...#|#...#|####.|#....|#....|#....",
        'Q' => ".###.|#...#|#...#|#...#|#.#.#|#..#.|.##.#",
        'R' => "####.|#...#|#...#|####.|#.#..|#..#.|#...#",
        'S' => ".####|#....|#....|.###.|....#|....#|####.",
        'T' => "#####|..#..|..#..|..#..|..#..|..#..|..#..",
        'U' => "#...#|#...#|#...#|#...#|#...#|#...#|.###.",
        'V' => "#...#|#...#|#...#|#...#|#...#|.#.#.|..#..",
        'W' => "#...#|#...#|#...#|#.#.#|#.#.#|##.##|#...#",
        'X' => "#...#|#...#|.#.#.|..#..|.#.#.|#...#|#...#",
        'Y' => "#...#|#...#|.#.#.|..#..|..#..|..#..|..#..",
        'Z' => "#####|....#|...#.|..#..|.#...|#....|#####",
        '0' => ".###.|#...#|#..##|#.#.#|##..#|#...#|.###.",
        '1' => "..#..|.##..|..#..|..#..|..#..|..#..|.###.",
        '2' => ".###.|#...#|....#|...#.|..#..|.#...|#####",
        '3' => "####.|....#|....#|.###.|....#|....#|####.",
        '4' => "...#.|..##.|.#.#.|#..#.|#####|...#.|...#.",
        '5' => "#####|#....|####.|....#|....#|#...#|.###.",
        '6' => ".###.|#...#|#....|####.|#...#|#...#|.###.",
        '7' => "#####|....#|...#.|..#..|.#...|.#...|.#...",
        '8' => ".###.|#...#|#...#|.###.|#...#|#...#|.###.",
        '9' => ".###.|#...#|#...#|.####|....#|#...#|.###.",
        '/' => "....#|....#|...#.|..#..|.#...|#....|#....",
        '.' => ".....|.....|.....|.....|.....|.##..|.##..",
        '-' => ".....|.....|.....|#####|.....|.....|.....",
        ',' => ".....|.....|.....|.....|.##..|.##..|.#...",
        ':' => ".....|.##..|.##..|.....|.##..|.##..|.....",
        '&' => ".##..|#..#.|#.#..|.#...|#.#.#|#..#.|.##.#",
        '+' => ".....|..#..|..#..|#####|..#..|..#..|.....",
        '!' => "..#..|..#..|..#..|..#..|..#..|.....|..#..",
        '\'' => "..#..|..#..|.....|.....|.....|.....|.....",
        '*' => ".....|#.#.#|.###.|#####|.###.|#.#.#|.....",
        _ => ".....|.....|.....|.....|.....|.....|.....",
    }
}

fn glyph_rows(c: char) -> [u8; 7] {
    let spec = glyph_spec(c);
    let mut rows = [0u8; 7];
    for (r_idx, row) in spec.split('|').take(7).enumerate() {
        let mut bits = 0u8;
        for (c_idx, ch) in row.chars().take(5).enumerate() {
            if ch == '#' {
                bits |= 1 << c_idx;
            }
        }
        rows[r_idx] = bits;
    }
    rows
}

fn js_round(val: f64) -> i32 {
    (val + 0.5).floor() as i32
}

struct Canvas {
    img: RgbaImage,
}

impl Canvas {
    fn new() -> Self {
        Self {
            img: RgbaImage::from_pixel(OG_WIDTH, OG_HEIGHT, Rgba([BG[0], BG[1], BG[2], 255])),
        }
    }

    fn set_pixel(&mut self, x: i32, y: i32, rgb: [u8; 3], alpha: f64) {
        if x < 0 || y < 0 || x >= OG_WIDTH as i32 || y >= OG_HEIGHT as i32 {
            return;
        }
        let px = self.img.get_pixel_mut(x as u32, y as u32);
        let r = js_round(px.0[0] as f64 * (1.0 - alpha) + rgb[0] as f64 * alpha) as u8;
        let g = js_round(px.0[1] as f64 * (1.0 - alpha) + rgb[1] as f64 * alpha) as u8;
        let b = js_round(px.0[2] as f64 * (1.0 - alpha) + rgb[2] as f64 * alpha) as u8;
        px.0 = [r, g, b, 255];
    }

    fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgb: [u8; 3], alpha: f64) {
        for dy in 0..h {
            for dx in 0..w {
                self.set_pixel(x + dx, y + dy, rgb, alpha);
            }
        }
    }

    fn draw_text(
        &mut self,
        text: &str,
        x: i32,
        y: i32,
        scale: i32,
        rgb: [u8; 3],
        alpha: f64,
    ) -> i32 {
        let mut cursor = x;
        for ch in text.chars() {
            let upper = ch.to_ascii_uppercase();
            let rows = glyph_rows(upper);
            for (row_idx, bits) in rows.iter().enumerate() {
                for col_idx in 0..5 {
                    if (bits & (1 << col_idx)) != 0 {
                        self.fill_rect(
                            cursor + col_idx * scale,
                            y + (row_idx as i32) * scale,
                            scale,
                            scale,
                            rgb,
                            alpha,
                        );
                    }
                }
            }
            cursor += 6 * scale;
        }
        cursor - x
    }
}

fn text_width(text: &str, scale: i32) -> i32 {
    (text.chars().count() as i32) * 6 * scale
}

pub fn render_og_image() -> RgbaImage {
    let mut canvas = Canvas::new();

    // Engineering grid backdrop
    let mut gx = 0;
    while gx < OG_WIDTH as i32 {
        canvas.fill_rect(gx, 0, 1, OG_HEIGHT as i32, GRID, 0.85);
        gx += 48;
    }
    let mut gy = 0;
    while gy < OG_HEIGHT as i32 {
        canvas.fill_rect(0, gy, OG_WIDTH as i32, 1, GRID, 0.85);
        gy += 48;
    }

    // Deterministic voxel skyline along the bottom edge
    let mut seed: u64 = 20240607;
    let mut rand = || -> f64 {
        seed = (seed.wrapping_mul(1664525).wrapping_add(1013904223)) % 4294967296;
        (seed as f64) / 4294967296.0
    };
    let mut sx = 0;
    while sx < OG_WIDTH as i32 {
        let w = 24 + js_round(rand() * 52.0);
        let h = 12 + js_round(rand() * 48.0);
        canvas.fill_rect(sx, OG_HEIGHT as i32 - h, w, h, ORANGE, 0.10 + rand() * 0.14);
        sx += w + 6;
    }

    // Status chip + wordmark
    canvas.fill_rect(56, 56, 12, 12, GREEN, 1.0);
    canvas.draw_text("ASISH ENGINEERING WORLD", 80, 55, 3, ORANGE, 1.0);

    // Identity
    canvas.draw_text("ASISH OLIVER M", 56, 150, 11, WHITE, 1.0);

    canvas.draw_text("AI / ML ENGINEER", 56, 262, 4, CYAN, 1.0);
    let ai_ml_w = text_width("AI / ML ENGINEER", 4);
    canvas.fill_rect(56 + ai_ml_w + 14, 278, 16, 3, FAINT, 1.0);
    canvas.draw_text("SOFTWARE ENGINEER", 56 + ai_ml_w + 44, 262, 4, YELLOW, 1.0);

    // Supporting statement
    let statement = [
        "BUILDING SOFTWARE, SIMULATION, TELEMETRY AND",
        "INTELLIGENT SYSTEMS FOR ENGINEERING PROBLEMS.",
    ];
    for (i, line) in statement.iter().enumerate() {
        canvas.draw_text(line, 56, 312 + (i as i32) * 30, 2, MUTED, 1.0);
    }

    // Telemetry trace across the lower third
    let trace_top = 396.0;
    let trace_height = 78.0;
    let mut points: Vec<(f64, f64)> = Vec::new();
    let mut i = 0;
    while i <= 1088 {
        let t = (i as f64) / 1088.0;
        let value = 0.32 + (t * PI * 2.1).sin() * 0.2 + (t * PI * 6.4).sin() * 0.06 + t * 0.3;
        points.push((
            56.0 + i as f64,
            trace_top + trace_height - value * trace_height * 1.55,
        ));
        i += 4;
    }
    for &(x, y) in &points {
        canvas.fill_rect(x as i32, js_round(y), 4, 3, CYAN, 1.0);
    }
    for idx in 1..points.len() {
        let (x0, y0) = points[idx - 1];
        let (x1, y1) = points[idx];
        let steps = (x1 - x0).abs().max((y1 - y0).abs());
        let mut s = 0.0;
        while s <= steps {
            let px = js_round(x0 + ((x1 - x0) * s) / steps);
            let py = js_round(y0 + ((y1 - y0) * s) / steps);
            canvas.fill_rect(px, py, 4, 3, CYAN, 1.0);
            s += 1.0;
        }
    }

    // Capability row
    let caps = [
        "APPLIED AI / ML",
        "PYTHON AND TYPESCRIPT APIS",
        "REAL-TIME TELEMETRY",
    ];
    let mut cap_x = 56;
    for cap in caps {
        canvas.fill_rect(cap_x, 556, 10, 10, GREEN, 1.0);
        canvas.draw_text(cap, cap_x + 20, 553, 2, FAINT, 1.0);
        cap_x += 20 + text_width(cap, 2) + 34;
    }

    canvas.img
}

pub fn encode_og_png() -> Result<Vec<u8>, String> {
    let img = render_og_image();
    let mut buf = Vec::new();
    let encoder = PngEncoder::new(&mut buf);
    encoder
        .write_image(
            img.as_raw(),
            OG_WIDTH,
            OG_HEIGHT,
            image::ExtendedColorType::Rgba8,
        )
        .map_err(|e| format!("PNG encoding failed for OG image: {e}"))?;
    Ok(buf)
}

pub fn write_og_image(out_path: &Path) -> Result<(), String> {
    if let Some(parent) = out_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create directory for OG image: {e}"))?;
    }
    let bytes = encode_og_png()?;
    std::fs::write(out_path, bytes)
        .map_err(|e| format!("Failed to write {}: {e}", out_path.display()))
}
