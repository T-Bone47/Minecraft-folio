use image::{ImageEncoder, Rgba, RgbaImage, codecs::png::PngEncoder};
use std::path::{Path, PathBuf};

pub const GRID: u32 = 16;
pub const SCALE: u32 = 2;
pub const SIZE: u32 = GRID * SCALE;

pub const CURSOR_NAMES: [&str; 5] = [
    "minecraft-arrow",
    "minecraft-hand",
    "minecraft-text",
    "minecraft-grab",
    "minecraft-denied",
];

pub struct CursorSpec {
    pub name: &'static str,
    pub hotspot: [u32; 2],
    pub art: [&'static str; 16],
}

const ARROW: [&str; 16] = [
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

const PICKAXE: [&str; 16] = [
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

const TEXT_BEAM: [&str; 16] = [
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

const GAUNTLET: [&str; 16] = [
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

const DENIED: [&str; 16] = [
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

pub const CURSORS: [CursorSpec; 5] = [
    CursorSpec {
        name: "minecraft-arrow",
        hotspot: [2, 2],
        art: ARROW,
    },
    CursorSpec {
        name: "minecraft-hand",
        hotspot: [4, 2],
        art: PICKAXE,
    },
    CursorSpec {
        name: "minecraft-text",
        hotspot: [15, 16],
        art: TEXT_BEAM,
    },
    CursorSpec {
        name: "minecraft-grab",
        hotspot: [16, 16],
        art: GAUNTLET,
    },
    CursorSpec {
        name: "minecraft-denied",
        hotspot: [16, 16],
        art: DENIED,
    },
];

fn palette(cell: char) -> Result<[u8; 4], String> {
    match cell {
        'K' => Ok([0x0b, 0x0c, 0x10, 245]),
        'W' => Ok([0xf1, 0xf5, 0xf9, 255]),
        'S' => Ok([0xc8, 0xcd, 0xd2, 255]),
        'G' => Ok([0x4b, 0x52, 0x5d, 255]),
        'C' => Ok([0x22, 0x26, 0x2e, 255]),
        'R' => Ok([0xd7, 0x1d, 0x35, 255]),
        'P' => Ok([0xff, 0x4b, 0x62, 255]),
        'D' => Ok([0x22, 0xd3, 0xee, 255]),
        'L' => Ok([0xa5, 0xf3, 0xfc, 255]),
        'Y' => Ok([0xea, 0xbf, 0x52, 255]),
        other => Err(format!("Unknown palette key \"{other}\"")),
    }
}

pub fn get_cursor_spec(name: &str) -> Option<&'static CursorSpec> {
    CURSORS.iter().find(|c| c.name == name)
}

pub fn raster_cursor(name: &str, scale: u32) -> Result<RgbaImage, String> {
    let spec = get_cursor_spec(name).ok_or_else(|| format!("Unknown cursor \"{name}\""))?;
    let side = GRID * scale;
    let mut img = RgbaImage::from_pixel(side, side, Rgba([0, 0, 0, 0]));

    for (row, line) in spec.art.iter().enumerate() {
        if line.len() != GRID as usize {
            return Err(format!("{} row {row} must have length {GRID}", spec.name));
        }
        for (col, cell) in line.chars().enumerate() {
            if cell == '.' {
                continue;
            }
            let rgba = palette(cell)?;
            for dy in 0..scale {
                for dx in 0..scale {
                    let x = (col as u32) * scale + dx;
                    let y = (row as u32) * scale + dy;
                    img.put_pixel(x, y, Rgba(rgba));
                }
            }
        }
    }

    Ok(img)
}

pub fn encode_cursor_png(name: &str) -> Result<Vec<u8>, String> {
    let img = raster_cursor(name, SCALE)?;
    let mut buf = Vec::new();
    let encoder = PngEncoder::new(&mut buf);
    encoder
        .write_image(img.as_raw(), SIZE, SIZE, image::ExtendedColorType::Rgba8)
        .map_err(|e| format!("PNG encoding failed for {name}: {e}"))?;
    Ok(buf)
}

pub fn write_all_cursors(out_dir: &Path) -> Result<Vec<PathBuf>, String> {
    std::fs::create_dir_all(out_dir)
        .map_err(|e| format!("Failed to create cursor output directory: {e}"))?;
    let mut written = Vec::with_capacity(CURSORS.len());
    for cursor in CURSORS.iter() {
        let bytes = encode_cursor_png(cursor.name)?;
        let out_path = out_dir.join(format!("{}.png", cursor.name));
        std::fs::write(&out_path, bytes)
            .map_err(|e| format!("Failed to write {}: {e}", out_path.display()))?;
        written.push(out_path);
    }
    Ok(written)
}
