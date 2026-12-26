//! `reborn-import` — build the local asset cache from the extracted APK blobs.
//!
//! Usage:
//!   reborn-import [<extracted_dir>] [<cache_dir>] [<iav_data.amz>]
//!
//! Defaults: extracted dir `~/iav-extracted`, cache dir `~/iav-cache`.
//!
//! What it does:
//!  1. Decodes every BSPRITE blob (ETC1+alpha) to `cache/textures/<name>.png`.
//!  2. Decrypts the archive-21 tables ("XOR32" = XTEA) to `cache/tables/<name>.bin`.
//!  3. Copies `.LANG` blobs to `cache/lang/`.
//!  4. Writes `cache/index.json` (manifest of everything, with sprite metadata).
//!  5. Builds contact sheets `cache/contact/sheet_N.png` (128px thumbnails, 8x8)
//!     plus `cache/contact/index.txt` mapping cells to blob names.

use reborn_formats::{decode_bsprite, parse_bsprite_header, xor32};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Serialize, Default)]
struct CacheIndex {
    textures: Vec<TextureEntry>,
    tables: Vec<TableEntry>,
    lang: Vec<String>,
    failed: Vec<String>,
}

#[derive(Serialize)]
struct TextureEntry {
    source: String,
    output: String,
    width: u32,
    height: u32,
    header_len: usize,
    modules: usize,
    fmodules: usize,
    frames: usize,
    aframes: usize,
    anims: usize,
    /// Index of the contact sheet this texture appears on (if any).
    sheet: Option<usize>,
    cell: Option<u32>,
}

#[derive(Serialize)]
struct TableEntry {
    source: String,
    output: String,
    size: usize,
    first_u32: u32,
    preview: String,
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()))
}

fn write_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> std::io::Result<()> {
    let file = fs::File::create(path)?;
    let w = std::io::BufWriter::new(file);
    let mut enc = png::Encoder::new(w, width, height);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header()?;
    writer.write_image_data(rgba)?;
    Ok(())
}

fn thumbnail(rgba: &[u8], w: usize, h: usize, cell: usize) -> Vec<u8> {
    // Fit into `cell` x `cell`, preserving aspect, nearest-neighbour.
    let scale = (w.max(h) as f64) / (cell as f64);
    let tw = ((w as f64) / scale).max(1.0) as usize;
    let th = ((h as f64) / scale).max(1.0) as usize;
    let mut out = vec![0u8; cell * cell * 4];
    for y in 0..th {
        for x in 0..tw {
            let sx = (x as f64 * scale) as usize;
            let sy = (y as f64 * scale) as usize;
            let si = (sy.min(h - 1) * w + sx.min(w - 1)) * 4;
            let di = ((cell - th) / 2 + y) * cell * 4 + ((cell - tw) / 2 + x) * 4;
            out[di..di + 4].copy_from_slice(&rgba[si..si + 4]);
        }
    }
    out
}

struct SheetBuilder {
    cell: usize,
    cols: usize,
    rows: usize,
    sheets: Vec<(Vec<u8>, Vec<String>)>,
}

impl SheetBuilder {
    fn new(cell: usize, cols: usize, rows: usize) -> Self {
        Self {
            cell,
            cols,
            rows,
            sheets: Vec::new(),
        }
    }
    fn push(&mut self, name: &str, rgba: &[u8], w: usize, h: usize) -> (usize, u32) {
        let per = self.cols * self.rows;
        let sheet_idx = self.sheets.len();
        if self.sheets.is_empty() || self.sheets.last().unwrap().1.len() >= per {
            let size = self.cols * self.rows * self.cell * self.cell * 4;
            self.sheets.push((vec![0u8; size], Vec::new()));
        }
        let sheet = self.sheets.last_mut().unwrap();
        let cell = sheet.1.len();
        let cx = cell % self.cols;
        let cy = cell / self.cols;
        let thumb = thumbnail(rgba, w, h, self.cell);
        let sheet_w = self.cols * self.cell;
        for y in 0..self.cell {
            for x in 0..self.cell {
                let src = (y * self.cell + x) * 4;
                let dst = ((cy * self.cell + y) * sheet_w + cx * self.cell + x) * 4;
                sheet.0[dst..dst + 4].copy_from_slice(&thumb[src..src + 4]);
            }
        }
        sheet.1.push(name.to_string());
        (sheet_idx, cell as u32)
    }
    fn save(&self, out_dir: &Path) -> std::io::Result<()> {
        fs::create_dir_all(out_dir)?;
        let size = (self.cols * self.cell) as u32;
        let mut lines = Vec::new();
        for (si, (data, names)) in self.sheets.iter().enumerate() {
            write_png(&out_dir.join(format!("sheet_{}.png", si)), size, size, data)?;
            lines.push(format!("sheet_{}.png ({}x{} cellules de {}px)", si, self.cols, self.rows, self.cell));
            for (i, n) in names.iter().enumerate() {
                lines.push(format!("  [{}] {}  (col {}, row {})", i, n, i % self.cols, i / self.cols));
            }
        }
        fs::write(out_dir.join("index.txt"), lines.join("\n") + "\n")?;
        Ok(())
    }
}

fn preview_string(data: &[u8]) -> String {
    data.iter()
        .take(48)
        .map(|&b| if (32..127).contains(&b) { b as char } else { '.' })
        .collect()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let input = args
        .get(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join("iav-extracted"));
    let cache = args
        .get(2)
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join("iav-cache"));

    let textures_dir = cache.join("textures");
    let tables_dir = cache.join("tables");
    let lang_dir = cache.join("lang");
    for d in [&textures_dir, &tables_dir, &lang_dir, &cache.join("contact")] {
        fs::create_dir_all(d).expect("create cache dirs");
    }

    let mut files: Vec<PathBuf> = fs::read_dir(&input)
        .expect("read extracted dir")
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().map(|x| x == "bin").unwrap_or(false))
        .collect();
    files.sort();

    let mut index = CacheIndex::default();
    let mut sheets = SheetBuilder::new(128, 8, 8);
    let mut sheet_sizes: BTreeMap<usize, ()> = BTreeMap::new();

    for path in &files {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let data = fs::read(path).expect("read blob");
        let is_bsprite = data.len() >= 2 && data[0] == 0xdf && data[1] == 0x05;
        let is_table = name.starts_with("21_");

        if is_bsprite {
            match decode_bsprite(&data) {
                Some(img) => {
                    let png_name = format!("{}.png", name.trim_end_matches(".bin"));
                    if let Err(e) = write_png(&textures_dir.join(&png_name), img.width as u32, img.height as u32, &img.rgba) {
                        index.failed.push(format!("{}: {}", name, e));
                        continue;
                    }
                    let meta_dir = cache.join("meta");
                    fs::create_dir_all(&meta_dir).expect("create meta dir");
                    fs::write(meta_dir.join(format!("{}.bin", name.trim_end_matches(".bin"))), &data[..img.header_len]).expect("write meta");
                    let h = &img.header;
                    let mut entry = TextureEntry {
                        source: name.clone(),
                        output: png_name,
                        width: img.width as u32,
                        height: img.height as u32,
                        header_len: img.header_len,
                        modules: h.modules.len(),
                        fmodules: h.fmodules.len(),
                        frames: h.frames.len(),
                        aframes: h.aframes.len(),
                        anims: h.anims.len(),
                        sheet: None,
                        cell: None,
                    };
                    // Only put reasonably sized textures on the contact sheets.
                    if img.width >= 32 && img.height >= 32 {
                        let (s, c) = sheets.push(&name, &img.rgba, img.width, img.height);
                        entry.sheet = Some(s);
                        entry.cell = Some(c);
                        sheet_sizes.insert(s, ());
                    }
                    index.textures.push(entry);
                }
                None => {
                    // Keep the header parse info for diagnostics.
                    if parse_bsprite_header(&data).is_some() {
                        index.failed.push(format!("{}: header ok, decode failed", name));
                    } else {
                        index.failed.push(format!("{}: bsprite parse failed", name));
                    }
                }
            }
            continue;
        }

        if is_table {
            // `21_010` is not XTEA-encrypted: it is a plaintext profanity word list
            // (8 language sections, u16-length-prefixed UTF-8 words). See
            // research/06-xor32.md. Keep the raw bytes.
            let dec = if name == "21_010.bin" {
                data.clone()
            } else {
                xor32::decode(&data)
            };
            let out_name = name.clone();
            fs::write(tables_dir.join(&out_name), &dec).expect("write table");
            let first_u32 = if dec.len() >= 4 {
                u32::from_le_bytes([dec[0], dec[1], dec[2], dec[3]])
            } else {
                0
            };
            index.tables.push(TableEntry {
                source: name.clone(),
                output: out_name,
                size: dec.len(),
                first_u32,
                preview: preview_string(&dec),
            });
            continue;
        }

        // Localization files (22.pak_*.bin) are kept for reference.
        if name.starts_with("22.pak_") {
            fs::write(lang_dir.join(&name), &data).expect("write lang");
            index.lang.push(name.clone());
        }
    }

    // Optional: extract the iav_data.amz container (map tiles + DLC data files).
    let amz_path = args
        .get(3)
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join("apks/iav_assets/assets/iav_data.amz"));
    if amz_path.exists() {
        let data = fs::read(&amz_path).expect("read amz");
        let entries = reborn_formats::amz::extract_amz(&data);
        let amz_dir = cache.join("amz");
        fs::create_dir_all(&amz_dir).expect("create amz dir");
        for e in &entries {
            fs::write(amz_dir.join(e.name.replace('/', "_")), &e.data).expect("write amz entry");
        }
        println!("amz: {} entries -> {}", entries.len(), amz_dir.display());
    }

    sheets.save(&cache.join("contact")).expect("save contact sheets");
    let json = serde_json::to_string_pretty(&index).expect("serialize index");
    fs::write(cache.join("index.json"), json).expect("write index");

    println!(
        "cache: {} textures, {} tables, {} lang files, {} failed -> {}",
        index.textures.len(),
        index.tables.len(),
        index.lang.len(),
        index.failed.len(),
        cache.display()
    );
    for f in &index.failed {
        println!("  FAILED {}", f);
    }
}
