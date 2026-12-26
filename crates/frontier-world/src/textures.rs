use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use frontier_data::{CHROME_ERA, CHROME_SURFACES, SurfacePattern};
use std::collections::HashMap;

pub const REQUIRED_TEXTURE_KEYS: &[&str] = &[
    "engineer_hair",
    "engineer_skin",
    "engineer_trousers",
    "engineer_jacket",
    "chrome_polished",
    "chrome_brushed",
    "chrome_graphite",
    "chrome_carbon",
    "chrome_red",
    "chrome_floor",
    "chrome_light",
    "chrome_glass",
    "grass_top",
    "grass_side",
    "dirt",
    "stone",
    "stone_bricks",
    "oak_planks",
    "oak_log_side",
    "oak_log_top",
    "oak_leaves",
    "water",
    "asphalt",
    "curb_red",
    "curb_white",
    "tire_black",
    "glass",
    "glowstone",
    "carbon_f1",
    "monitor_screen",
    "pitch_grass_light",
    "pitch_grass_dark",
    "pitch_line",
    "football_leather",
];

#[derive(Debug, Clone)]
pub struct TextureBuffer {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl TextureBuffer {
    fn new(width: u32, height: u32, fill: [u8; 4]) -> Self {
        let mut rgba = Vec::with_capacity((width * height * 4) as usize);
        for _ in 0..(width * height) {
            rgba.extend_from_slice(&fill);
        }
        Self {
            width,
            height,
            rgba,
        }
    }

    fn set_px(&mut self, x: i32, y: i32, color: [u8; 4]) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let idx = ((y as u32 * self.width + x as u32) * 4) as usize;
        if idx + 4 <= self.rgba.len() {
            self.rgba[idx..idx + 4].copy_from_slice(&color);
        }
    }

    fn blend_px(&mut self, x: i32, y: i32, color: [u8; 4], alpha: f32) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let idx = ((y as u32 * self.width + x as u32) * 4) as usize;
        if idx + 4 <= self.rgba.len() {
            let inv = 1.0 - alpha;
            self.rgba[idx] = (f32::from(self.rgba[idx]) * inv + f32::from(color[0]) * alpha) as u8;
            self.rgba[idx + 1] =
                (f32::from(self.rgba[idx + 1]) * inv + f32::from(color[1]) * alpha) as u8;
            self.rgba[idx + 2] =
                (f32::from(self.rgba[idx + 2]) * inv + f32::from(color[2]) * alpha) as u8;
            self.rgba[idx + 3] = 255;
        }
    }

    fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: [u8; 4]) {
        for py in y..(y + h) {
            for px in x..(x + w) {
                self.set_px(px, py, color);
            }
        }
    }

    fn stroke_rect(&mut self, x: i32, y: i32, w: i32, h: i32, thickness: i32, color: [u8; 4]) {
        self.fill_rect(x, y, w, thickness, color);
        self.fill_rect(x, y + h - thickness, w, thickness, color);
        self.fill_rect(x, y, thickness, h, color);
        self.fill_rect(x + w - thickness, y, thickness, h, color);
    }

    fn draw_text_centered(
        &mut self,
        text: &str,
        center_x: i32,
        y: i32,
        scale: i32,
        color: [u8; 4],
    ) {
        let total_w = (text.chars().count() as i32) * 6 * scale - scale;
        let mut cursor = center_x - total_w / 2;
        for ch in text.chars() {
            draw_glyph_5x7(self, ch.to_ascii_uppercase(), cursor, y, scale, color);
            cursor += 6 * scale;
        }
    }

    fn flip_vertical(&mut self) {
        let row_bytes = (self.width * 4) as usize;
        let h = self.height as usize;
        for y in 0..(h / 2) {
            let a = y * row_bytes;
            let b = (h - 1 - y) * row_bytes;
            for x in 0..row_bytes {
                self.rgba.swap(a + x, b + x);
            }
        }
    }

    pub fn into_bevy_image(self) -> Image {
        let mut img = Image::new(
            Extent3d {
                width: self.width,
                height: self.height,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            self.rgba,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        img.sampler = ImageSampler::nearest();
        img
    }
}

fn parse_hex(hex: &str) -> [u8; 4] {
    let trimmed = hex.trim_start_matches('#');
    if trimmed.len() >= 6
        && let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&trimmed[0..2], 16),
            u8::from_str_radix(&trimmed[2..4], 16),
            u8::from_str_radix(&trimmed[4..6], 16),
        )
    {
        return [r, g, b, 255];
    }
    [122, 122, 122, 255]
}

fn pseudo_noise(x: i32, y: i32, seed: f64) -> f64 {
    let raw = (f64::from(x) * 12.9898 + f64::from(y) * 78.233 + seed).sin() * 43_758.545_3;
    raw - raw.floor()
}

fn pick_palette(palette: &[&str], x: i32, y: i32, seed: f64) -> [u8; 4] {
    let idx = (pseudo_noise(x, y, seed) * palette.len() as f64) as usize;
    parse_hex(palette[idx.min(palette.len() - 1)])
}

pub fn generate_texture_rgba(name: &str) -> TextureBuffer {
    let size: i32 = 16;
    if let Some(surface) = CHROME_SURFACES.get(name) {
        let mut buf = TextureBuffer::new(size as u32, size as u32, parse_hex(&surface.base));
        for y in 0..size {
            for x in 0..size {
                let grain = pseudo_noise(x, y, 43.0);
                if grain > 0.5 {
                    buf.blend_px(x, y, [255, 255, 255, 255], 0.07);
                } else {
                    buf.blend_px(x, y, [0, 0, 0, 255], 0.06);
                }
                if surface.pattern == SurfacePattern::Carbon {
                    let alt = ((x / 2) + (y / 2)) % 2 == 1;
                    buf.set_px(x, y, parse_hex(if alt { "#1D2229" } else { "#11151B" }));
                }
            }
        }
        match surface.pattern {
            SurfacePattern::Metal => {
                for x in 1..(size - 1) {
                    buf.blend_px(x, 1, [255, 255, 255, 255], 0.16);
                    buf.blend_px(x, 6, [255, 255, 255, 255], 0.16);
                }
                for i in 0..size {
                    buf.blend_px(i, size - 1, [0, 0, 0, 255], 0.22);
                    buf.blend_px(size - 1, i, [0, 0, 0, 255], 0.22);
                }
            }
            SurfacePattern::Floor => {
                let seam = parse_hex("#434A52");
                let rivet = parse_hex("#A6ADB3");
                buf.fill_rect(0, 0, size, 1, seam);
                buf.fill_rect(0, 0, 1, size, seam);
                buf.set_px(2, 2, rivet);
                buf.set_px(size - 3, size - 3, rivet);
            }
            SurfacePattern::Light => {
                buf.fill_rect(1, 1, size - 2, size - 2, parse_hex(&CHROME_ERA.white));
            }
            SurfacePattern::Glass => {
                let edge = parse_hex("#87939D");
                buf.fill_rect(0, 0, size, 1, edge);
                buf.fill_rect(0, 0, 1, size, edge);
            }
            SurfacePattern::Paint | SurfacePattern::Carbon => {}
        }
        return buf;
    }

    let mut buf = TextureBuffer::new(size as u32, size as u32, [122, 122, 122, 255]);
    match name {
        "grass_top" => {
            let pal = [
                "#4a8528", "#559c2f", "#3f7322", "#5fa835", "#447b25", "#508f2d",
            ];
            for y in 0..size {
                for x in 0..size {
                    buf.set_px(x, y, pick_palette(&pal, x, y, 101.0));
                }
            }
        }
        "grass_side" => {
            let dirt = ["#866043", "#724e35", "#5c3e29", "#946a4a", "#6b472e"];
            let grass = ["#4a8528", "#559c2f", "#3f7322", "#5fa835"];
            for y in 0..size {
                for x in 0..size {
                    buf.set_px(x, y, pick_palette(&dirt, x, y, 202.0));
                }
            }
            for x in 0..size {
                let depth = 2 + (pseudo_noise(x, 0, 303.0) * 3.0) as i32;
                for y in 0..depth {
                    buf.set_px(x, y, pick_palette(&grass, x, y, 404.0));
                }
                if pseudo_noise(x, 1, 505.0) > 0.6 && depth < size - 2 {
                    buf.set_px(x, depth, parse_hex(grass[0]));
                }
            }
        }
        "dirt" => {
            let pal = [
                "#866043", "#724e35", "#5c3e29", "#946a4a", "#6b472e", "#7b543a",
            ];
            for y in 0..size {
                for x in 0..size {
                    buf.set_px(x, y, pick_palette(&pal, x, y, 606.0));
                }
            }
        }
        "stone" => {
            let pal = [
                "#7a7a7a", "#6e6e6e", "#888888", "#5e5e5e", "#737373", "#828282",
            ];
            for y in 0..size {
                for x in 0..size {
                    buf.set_px(x, y, pick_palette(&pal, x, y, 707.0));
                }
            }
        }
        "stone_bricks" => {
            buf.fill_rect(0, 0, size, size, parse_hex("#737373"));
            let mortar = parse_hex("#4a4a4a");
            for y in [3, 7, 11, 15] {
                buf.fill_rect(0, y, size, 1, mortar);
            }
            for (x, y) in [
                (7, 0),
                (15, 0),
                (3, 4),
                (11, 4),
                (7, 8),
                (15, 8),
                (3, 12),
                (11, 12),
            ] {
                buf.fill_rect(x, y, 1, 3, mortar);
            }
            for y in 0..size {
                for x in 0..size {
                    if pseudo_noise(x, y, 808.0) > 0.72 {
                        let c = if pseudo_noise(x, y, 809.0) > 0.5 {
                            "#828282"
                        } else {
                            "#656565"
                        };
                        buf.blend_px(x, y, parse_hex(c), 0.5);
                    }
                }
            }
        }
        "oak_planks" => {
            let pal = ["#a57547", "#b2804f", "#96683d", "#bc8a57", "#8d6037"];
            for y in 0..size {
                let row = y / 4;
                for x in 0..size {
                    buf.set_px(x, y, pick_palette(&pal, x, row, 909.0));
                }
            }
            let seam = parse_hex("#5c3d20");
            for y in [3, 7, 11, 15] {
                buf.fill_rect(0, y, size, 1, seam);
            }
            let nail = parse_hex("#472e16");
            for (x, y) in [(1, 1), (14, 1), (1, 5), (14, 5)] {
                buf.set_px(x, y, nail);
            }
        }
        "oak_log_side" => {
            let pal = ["#6b5233", "#5c4327", "#7a5e3c", "#4d361d", "#826541"];
            for x in 0..size {
                let base = pick_palette(&pal, x, 0, 111.0);
                for y in 0..size {
                    if pseudo_noise(x, y, 222.0) > 0.7 {
                        buf.set_px(x, y, parse_hex("#432f18"));
                    } else {
                        buf.set_px(x, y, base);
                    }
                }
            }
        }
        "oak_log_top" => {
            buf.fill_rect(0, 0, size, size, parse_hex("#5c4327"));
            buf.fill_rect(1, 1, size - 2, size - 2, parse_hex("#a57547"));
            buf.fill_rect(3, 3, size - 6, size - 6, parse_hex("#8a6138"));
            buf.fill_rect(4, 4, size - 8, size - 8, parse_hex("#a57547"));
            buf.fill_rect(6, 6, size - 12, size - 12, parse_hex("#6e4a27"));
            buf.fill_rect(7, 7, 2, 2, parse_hex("#96683d"));
        }
        "oak_leaves" => {
            let pal = ["#387320", "#458c27", "#2f611a", "#4ea32a", "#295416"];
            for y in 0..size {
                for x in 0..size {
                    if pseudo_noise(x, y, 333.0) < 0.18 {
                        buf.set_px(x, y, [0, 0, 0, 0]);
                    } else {
                        buf.set_px(x, y, pick_palette(&pal, x, y, 444.0));
                    }
                }
            }
        }
        "water" => {
            let pal = ["#2d68c4", "#3878dd", "#2355a3", "#4388ed", "#3170ce"];
            for y in 0..size {
                for x in 0..size {
                    let mut c = pick_palette(&pal, x, y, 555.0);
                    c[3] = 210;
                    buf.set_px(x, y, c);
                }
            }
            buf.fill_rect(2, 4, 3, 1, [225, 240, 255, 230]);
            buf.fill_rect(9, 11, 4, 1, [225, 240, 255, 230]);
        }
        "asphalt" => {
            let pal = ["#2a2b30", "#222327", "#32333a", "#1b1c20", "#2e2f36"];
            for y in 0..size {
                for x in 0..size {
                    buf.set_px(x, y, pick_palette(&pal, x, y, 666.0));
                }
            }
        }
        "curb_red" => {
            let pal = ["#d92626", "#e83535", "#c21f1f", "#f04343", "#ad1818"];
            for y in 0..size {
                for x in 0..size {
                    buf.set_px(x, y, pick_palette(&pal, x, y, 777.0));
                }
            }
            for x in 0..size {
                buf.blend_px(x, 0, [255, 255, 255, 255], 0.2);
                buf.blend_px(x, size - 1, [0, 0, 0, 255], 0.3);
            }
        }
        "curb_white" => {
            let pal = ["#e9ecef", "#f8f9fa", "#dee2e6", "#f1f3f5", "#d8dce0"];
            for y in 0..size {
                for x in 0..size {
                    buf.set_px(x, y, pick_palette(&pal, x, y, 888.0));
                }
            }
            buf.fill_rect(0, 0, size, 1, [255, 255, 255, 255]);
            buf.fill_rect(0, size - 1, size, 1, parse_hex("#adb5bd"));
        }
        "tire_black" => {
            let pal = ["#1a1a1e", "#141417", "#222228", "#111113"];
            for y in 0..size {
                for x in 0..size {
                    buf.set_px(x, y, pick_palette(&pal, x, y, 999.0));
                }
            }
            for x in [3, 7, 11] {
                buf.fill_rect(x, 0, 1, size, parse_hex("#0a0a0c"));
            }
        }
        "glass" => {
            buf = TextureBuffer::new(size as u32, size as u32, [180, 220, 255, 70]);
            buf.stroke_rect(0, 0, size, size, 1, [255, 255, 255, 160]);
            for (x, y) in [
                (2, 2),
                (3, 2),
                (4, 3),
                (5, 3),
                (6, 4),
                (7, 4),
                (8, 5),
                (9, 5),
            ] {
                buf.set_px(x, y, [255, 255, 255, 180]);
            }
        }
        "glowstone" => {
            let pal = [
                "#fcc419", "#fab005", "#ffe066", "#ffd43b", "#f59f00", "#fff3bf",
            ];
            for y in 0..size {
                for x in 0..size {
                    buf.set_px(x, y, pick_palette(&pal, x, y, 123.0));
                }
            }
            buf.stroke_rect(0, 0, size, size, 1, parse_hex("#343a40"));
        }
        "carbon_f1" => {
            for y in 0..size {
                for x in 0..size {
                    let alt = ((x / 2) + (y / 2)) % 2 == 0;
                    buf.set_px(x, y, parse_hex(if alt { "#1c1c21" } else { "#121215" }));
                }
            }
        }
        "monitor_screen" => {
            buf.fill_rect(0, 0, size, size, parse_hex("#071224"));
            let g = parse_hex("#10b981");
            buf.fill_rect(2, 3, 7, 1, g);
            buf.fill_rect(2, 5, 11, 1, g);
            buf.fill_rect(2, 7, 5, 1, g);
            buf.fill_rect(2, 9, 12, 1, g);
            let b = parse_hex("#38bdf8");
            buf.fill_rect(2, 11, 8, 1, b);
            buf.fill_rect(2, 13, 6, 1, b);
            buf.stroke_rect(0, 0, size, size, 1, parse_hex("#0f172a"));
        }
        "pitch_grass_light" => {
            let pal = ["#4ca936", "#58ba41", "#429b30", "#63c64c", "#47a335"];
            for y in 0..size {
                for x in 0..size {
                    buf.set_px(x, y, pick_palette(&pal, x, y, 111.0));
                }
            }
        }
        "pitch_grass_dark" => {
            let pal = ["#2d7a22", "#348928", "#26691d", "#3d9b2f", "#297220"];
            for y in 0..size {
                for x in 0..size {
                    buf.set_px(x, y, pick_palette(&pal, x, y, 222.0));
                }
            }
        }
        "pitch_line" => {
            let pal = ["#f8fafc", "#f1f5f9", "#e2e8f0", "#cbd5e1"];
            for y in 0..size {
                for x in 0..size {
                    buf.set_px(x, y, pick_palette(&pal, x, y, 333.0));
                }
            }
        }
        "football_leather" => {
            buf.fill_rect(0, 0, size, size, parse_hex("#f8fafc"));
            let dark = parse_hex("#0f172a");
            buf.fill_rect(6, 6, 4, 4, dark);
            buf.fill_rect(7, 5, 2, 6, dark);
            buf.fill_rect(5, 7, 6, 2, dark);
            buf.fill_rect(0, 0, 3, 2, dark);
            buf.fill_rect(13, 0, 3, 2, dark);
            buf.fill_rect(0, 14, 3, 2, dark);
            buf.fill_rect(13, 14, 3, 2, dark);
            let seam = parse_hex("#94a3b8");
            buf.fill_rect(3, 3, 3, 1, seam);
            buf.fill_rect(10, 3, 3, 1, seam);
            buf.fill_rect(3, 12, 3, 1, seam);
            buf.fill_rect(10, 12, 3, 1, seam);
        }
        _ => {}
    }
    buf
}

pub fn generate_sign_rgba(title: &str, subtitle: &str) -> TextureBuffer {
    let mut buf = TextureBuffer::new(512, 128, parse_hex("#111318"));
    buf.fill_rect(3, 3, 506, 122, parse_hex("#9aa3ad"));
    buf.fill_rect(6, 6, 500, 116, parse_hex("#1a1f28"));
    buf.fill_rect(8, 8, 9, 112, parse_hex(&CHROME_ERA.red));
    buf.draw_text_centered(title, 262, 28, 3, [255, 255, 255, 255]);
    buf.draw_text_centered(subtitle, 262, 76, 2, [226, 232, 240, 255]);
    buf.flip_vertical();
    buf
}

pub fn generate_eafc_led_rgba() -> TextureBuffer {
    let mut buf = TextureBuffer::new(512, 64, parse_hex("#020617"));
    buf.fill_rect(0, 0, 512, 4, parse_hex("#10b981"));
    buf.fill_rect(0, 60, 512, 4, parse_hex("#38bdf8"));
    buf.draw_text_centered(
        "EA FC VECTOR INTELLIGENCE FC26",
        256,
        24,
        2,
        parse_hex("#f8fafc"),
    );
    buf.flip_vertical();
    buf
}

pub fn generate_eafc_card_rgba() -> TextureBuffer {
    let mut buf = TextureBuffer::new(256, 384, parse_hex("#713f12"));
    for y in 0..384 {
        let t = y as f32 / 383.0;
        let r = (234.0 * (1.0 - t) + 28.0 * t) as u8;
        let g = (179.0 * (1.0 - t) + 25.0 * t) as u8;
        let b = (8.0 * (1.0 - t) + 23.0 * t) as u8;
        buf.fill_rect(0, y, 256, 1, [r, g, b, 255]);
    }
    buf.stroke_rect(8, 8, 240, 368, 6, parse_hex("#fef08a"));
    buf.draw_text_centered("91", 52, 42, 4, [255, 255, 255, 255]);
    buf.draw_text_centered("ST", 52, 82, 2, parse_hex("#fef08a"));
    // Silhouette
    buf.fill_rect(136, 62, 64, 64, parse_hex("#0f172a"));
    buf.fill_rect(112, 130, 112, 54, parse_hex("#0f172a"));
    // Name banner
    buf.fill_rect(18, 192, 220, 32, parse_hex("#0f172a"));
    buf.stroke_rect(18, 192, 220, 32, 2, parse_hex("#fef08a"));
    buf.draw_text_centered("A OLIVER", 128, 200, 2, [255, 255, 255, 255]);
    // Stat grid
    let stats = [
        ("89 PAC", 28, 244),
        ("92 DRI", 136, 244),
        ("94 SHO", 28, 272),
        ("48 DEF", 136, 272),
        ("88 PAS", 28, 300),
        ("86 PHY", 136, 300),
    ];
    for (label, x, y) in stats {
        buf.draw_text_centered(label, x + 40, y, 2, parse_hex("#fef08a"));
    }
    buf.fill_rect(18, 340, 220, 22, parse_hex("#09090b"));
    buf.draw_text_centered("VECTOR SCOUT", 128, 344, 2, parse_hex("#10b981"));
    buf.flip_vertical();
    buf
}

fn glyph_bits(ch: char) -> [u8; 7] {
    match ch {
        'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        'D' => [0x1C, 0x12, 0x11, 0x11, 0x11, 0x12, 0x1C],
        'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F],
        'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'J' => [0x07, 0x02, 0x02, 0x02, 0x12, 0x12, 0x0C],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
        'N' => [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
        'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
        'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
        'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11],
        'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
        'Y' => [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
        'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
        '0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
        '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        '2' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F],
        '3' => [0x1E, 0x01, 0x01, 0x0E, 0x01, 0x01, 0x1E],
        '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        '5' => [0x1F, 0x10, 0x10, 0x1E, 0x01, 0x01, 0x1E],
        '6' => [0x0E, 0x10, 0x10, 0x1E, 0x11, 0x11, 0x0E],
        '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        '8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        '9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x01, 0x0E],
        '/' => [0x01, 0x02, 0x02, 0x04, 0x08, 0x08, 0x10],
        '-' => [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
        ':' => [0x00, 0x04, 0x04, 0x00, 0x04, 0x04, 0x00],
        '.' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C],
        '&' => [0x0C, 0x12, 0x14, 0x08, 0x15, 0x12, 0x0D],
        _ => [0x00; 7],
    }
}

fn draw_glyph_5x7(buf: &mut TextureBuffer, ch: char, ox: i32, oy: i32, scale: i32, color: [u8; 4]) {
    let rows = glyph_bits(ch);
    for (ry, bits) in rows.iter().enumerate() {
        for rx in 0..5 {
            if (bits >> (4 - rx)) & 1 == 1 {
                buf.fill_rect(ox + rx * scale, oy + ry as i32 * scale, scale, scale, color);
            }
        }
    }
}

#[derive(Resource, Default)]
pub struct MaterialPalette {
    pub materials: HashMap<String, Handle<StandardMaterial>>,
    pub images: HashMap<String, Handle<Image>>,
}

impl MaterialPalette {
    pub fn build(images: &mut Assets<Image>, materials: &mut Assets<StandardMaterial>) -> Self {
        let mut palette = Self::default();
        for &key in REQUIRED_TEXTURE_KEYS {
            let img_handle = images.add(generate_texture_rgba(key).into_bevy_image());
            let mut mat = StandardMaterial {
                base_color_texture: Some(img_handle.clone()),
                metallic: CHROME_SURFACES.get(key).map(|s| s.metalness).unwrap_or(0.1),
                perceptual_roughness: CHROME_SURFACES
                    .get(key)
                    .map(|s| s.roughness)
                    .unwrap_or(0.88),
                ..default()
            };
            match key {
                "oak_leaves" => {
                    mat.alpha_mode = AlphaMode::Mask(0.35);
                    mat.cull_mode = None;
                    mat.double_sided = true;
                }
                "water" => {
                    mat.alpha_mode = AlphaMode::Blend;
                    mat.base_color = Color::srgba(1.0, 1.0, 1.0, 0.82);
                    mat.metallic = 0.35;
                    mat.perceptual_roughness = 0.15;
                }
                "chrome_glass" => {
                    mat.alpha_mode = AlphaMode::Blend;
                    mat.base_color = Color::srgba(1.0, 1.0, 1.0, 0.52);
                    mat.metallic = 0.2;
                    mat.perceptual_roughness = 0.18;
                }
                "glass" => {
                    mat.alpha_mode = AlphaMode::Blend;
                    mat.base_color = Color::srgba(1.0, 1.0, 1.0, 0.35);
                }
                "chrome_light" => {
                    mat.emissive = LinearRgba::rgb(2.2, 2.2, 2.1);
                }
                "glowstone" => {
                    mat.emissive = LinearRgba::rgb(2.4, 1.9, 0.6);
                }
                "monitor_screen" => {
                    mat.emissive = LinearRgba::rgb(0.15, 0.85, 0.65);
                }
                _ => {}
            }
            palette.images.insert(key.to_string(), img_handle);
            palette
                .materials
                .insert(key.to_string(), materials.add(mat));
        }

        // Solid accent materials reused across facilities, signs, and avatars
        for (key, color, emissive, metal, rough) in [
            (
                "accent_red",
                [0.84, 0.11, 0.21],
                Some([1.8, 0.2, 0.3]),
                0.35,
                0.35,
            ),
            (
                "accent_cyan",
                [0.02, 0.71, 0.83],
                Some([0.1, 1.2, 1.5]),
                0.35,
                0.3,
            ),
            (
                "accent_emerald",
                [0.06, 0.73, 0.51],
                Some([0.1, 1.2, 0.8]),
                0.2,
                0.4,
            ),
            (
                "accent_amber",
                [0.96, 0.62, 0.04],
                Some([1.4, 0.85, 0.1]),
                0.35,
                0.35,
            ),
            (
                "accent_blue",
                [0.23, 0.51, 0.96],
                Some([0.3, 0.7, 1.5]),
                0.3,
                0.35,
            ),
            (
                "accent_purple",
                [0.55, 0.36, 0.96],
                Some([0.8, 0.4, 1.5]),
                0.3,
                0.35,
            ),
            ("dark_void", [0.04, 0.04, 0.05], None, 0.1, 0.9),
            ("white_matte", [0.96, 0.95, 0.94], None, 0.05, 0.85),
            (
                "ghost_body",
                [0.0, 0.82, 0.75],
                Some([0.0, 0.6, 0.55]),
                0.7,
                0.2,
            ),
            (
                "ghost_accent",
                [0.22, 0.74, 0.97],
                Some([0.1, 0.7, 1.2]),
                0.6,
                0.2,
            ),
        ] {
            let mut mat = StandardMaterial {
                base_color: if key.starts_with("ghost_") {
                    Color::srgba(color[0], color[1], color[2], 0.42)
                } else {
                    Color::srgb(color[0], color[1], color[2])
                },
                metallic: metal,
                perceptual_roughness: rough,
                ..default()
            };
            if key.starts_with("ghost_") {
                mat.alpha_mode = AlphaMode::Blend;
            }
            if let Some(em) = emissive {
                mat.emissive = LinearRgba::rgb(em[0], em[1], em[2]);
            }
            palette
                .materials
                .insert(key.to_string(), materials.add(mat));
        }

        // Pre-built billboards
        let led_img = images.add(generate_eafc_led_rgba().into_bevy_image());
        palette.materials.insert(
            "eafc_led_ribbon".to_string(),
            materials.add(StandardMaterial {
                base_color_texture: Some(led_img),
                emissive: LinearRgba::rgb(0.2, 0.65, 0.45),
                perceptual_roughness: 0.25,
                ..default()
            }),
        );
        let card_img = images.add(generate_eafc_card_rgba().into_bevy_image());
        palette.materials.insert(
            "eafc_gold_card".to_string(),
            materials.add(StandardMaterial {
                base_color_texture: Some(card_img),
                metallic: 0.6,
                perceptual_roughness: 0.28,
                emissive: LinearRgba::rgb(0.35, 0.28, 0.05),
                ..default()
            }),
        );

        palette
    }

    pub fn get(&self, key: &str) -> Handle<StandardMaterial> {
        self.materials
            .get(key)
            .cloned()
            .or_else(|| self.materials.get("stone").cloned())
            .unwrap_or_default()
    }

    pub fn sign_material(
        &mut self,
        title: &str,
        subtitle: &str,
        images: &mut Assets<Image>,
        materials: &mut Assets<StandardMaterial>,
    ) -> Handle<StandardMaterial> {
        let key = format!("sign:{title}:{subtitle}");
        if let Some(existing) = self.materials.get(&key) {
            return existing.clone();
        }
        let img = images.add(generate_sign_rgba(title, subtitle).into_bevy_image());
        let handle = materials.add(StandardMaterial {
            base_color_texture: Some(img.clone()),
            emissive: LinearRgba::rgb(0.65, 0.68, 0.72),
            emissive_texture: Some(img),
            perceptual_roughness: 0.75,
            metallic: 0.08,
            ..default()
        });
        self.materials.insert(key, handle.clone());
        handle
    }
}
