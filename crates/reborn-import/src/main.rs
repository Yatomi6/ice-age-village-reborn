//! Offline APK or extracted directory → local cache. See docs/import.md.
mod animaux2015;
use reborn_formats::aurora;
use std::collections::{hash_map::DefaultHasher, BTreeSet};
use std::hash::{Hash, Hasher};
use std::io::{self, Write};
use std::process::Command;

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

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn home(name: &str) -> Result<PathBuf> {
    Ok(PathBuf::from(std::env::var_os("HOME").ok_or("HOME absent")?).join(name))
}

// Check each component before creating it, including paths reached through aliases.
fn directory(path: &Path) -> Result<PathBuf> {
    let mut current = std::env::current_dir()?;
    for component in path.components() {
        current.push(component);
        if !current.try_exists()? {
            check_location(current.parent().ok_or("chemin invalide")?)?;
            fs::create_dir(&current)?;
        }
        current = fs::canonicalize(current)?;
    }
    check_location(&current)?;
    Ok(current)
}

fn check_location(path: &Path) -> Result<()> {
    for parent in path.ancestors() {
        if parent.join(".git").try_exists()? {
            return Err(format!("cache interdit dans un dépôt Git ({})", path.display()).into());
        }
    }
    Ok(())
}

fn subdir(root: &Path, name: &str) -> Result<PathBuf> {
    let path = root.join(name);
    if path.is_symlink() || path.join(".git").try_exists()? {
        return Err(format!("dossier de cache refusé : {}", path.display()).into());
    }
    if !path.try_exists()? {
        fs::create_dir(&path)?;
    }
    Ok(path)
}

fn publish(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if path.is_symlink() {
        return Err(io::Error::other(format!(
            "lien refusé : {}",
            path.display()
        )));
    }
    if path.try_exists()? && fs::read(path)? == bytes {
        return Ok(());
    }
    // One writer holds the cache lock. Remove only a stale temporary file.
    let tmp = path.with_file_name(".reborn-import.tmp");
    if tmp.try_exists()? {
        fs::remove_file(&tmp)?;
    }
    let mut file = fs::File::create_new(&tmp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    fs::rename(tmp, path)
}

fn write_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> std::io::Result<()> {
    let mut bytes = Vec::new();
    let w = &mut bytes;
    let mut enc = png::Encoder::new(w, width, height);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header()?;
    writer.write_image_data(rgba)?;
    writer.finish()?;
    publish(path, &bytes)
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

        if self.sheets.is_empty() || self.sheets.last().unwrap().1.len() >= per {
            let size = self.cols * self.rows * self.cell * self.cell * 4;
            self.sheets.push((vec![0u8; size], Vec::new()));
        }
        let sheet_idx = self.sheets.len() - 1;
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
            lines.push(format!(
                "sheet_{}.png ({}x{} cellules de {}px)",
                si, self.cols, self.rows, self.cell
            ));
            for (i, n) in names.iter().enumerate() {
                lines.push(format!(
                    "  [{}] {}  (col {}, row {})",
                    i,
                    n,
                    i % self.cols,
                    i / self.cols
                ));
            }
        }
        publish(
            &out_dir.join("index.txt"),
            (lines.join("\n") + "\n").as_bytes(),
        )?;
        Ok(())
    }
}

fn preview_string(data: &[u8]) -> String {
    data.iter()
        .take(48)
        .map(|&b| {
            if (32..127).contains(&b) {
                b as char
            } else {
                '.'
            }
        })
        .collect()
}

fn decode_opaque_etc1_plane(data: &[u8]) -> Option<reborn_formats::BspriteImage> {
    let header = parse_bsprite_header(data)?;
    if header.pixel_format.is_some() || header.width % 4 != 0 || header.height % 4 != 0 {
        return None;
    }

    let width = usize::from(header.width);
    let height = usize::from(header.height);
    let pixels = width.checked_mul(height)?;
    let plane = pixels.checked_div(2)?;
    let plane_size = u32::try_from(plane).ok()?;
    if plane == 0 || header.image_size != plane_size {
        return None;
    }
    let rgb_size = pixels.checked_mul(3)?;
    let rgba_size = pixels.checked_mul(4)?;

    // In this observed layout the parsed tail may consume the first four colour bytes.
    let start = data.len().checked_sub(plane)?;
    if start != header.header_len && Some(start) != header.header_len.checked_sub(4) {
        return None;
    }
    let colour = data.get(start..start.checked_add(plane)?)?;
    let colour = reborn_formats::etc1::swap_block_words(colour);
    let rgb = reborn_formats::etc1::decode_etc1_rgb(&colour, width, height);
    if rgb.len() != rgb_size {
        return None;
    }

    let mut rgba = Vec::with_capacity(rgba_size);
    for pixel in rgb.as_chunks::<3>().0 {
        rgba.extend_from_slice(&[pixel[0], pixel[1], pixel[2], 255]);
    }
    Some(reborn_formats::BspriteImage {
        width,
        height,
        header_len: header.header_len,
        rgba,
        header,
    })
}

fn embedded_png_failure(tail: &[u8]) -> Option<&'static str> {
    let (size, payload) = tail.split_first_chunk::<2>()?;
    let size = usize::from(u16::from_le_bytes(*size));
    if !payload.starts_with(b"\x89PNG\r\n\x1a\n") || payload.len() != size + 2 {
        return None;
    }
    let Ok(mut reader) = png::Decoder::new(&payload[..size]).read_info() else {
        return Some("invalid embedded PNG header");
    };
    let info = reader.info();
    if (info.width, info.height) == (1, 1)
        && info.color_type == png::ColorType::Indexed
        && info.bit_depth == png::BitDepth::Eight
        && reader.next_frame(&mut [0]).is_err()
    {
        return Some("invalid embedded PNG pixel data (indexed 1x1)");
    }
    Some("unsupported embedded PNG")
}

fn bsprite_failure_reason(data: &[u8]) -> &'static str {
    let Some(header) = parse_bsprite_header(data) else {
        return "BSprite header parse failed";
    };
    // research/50: the generic reader interpreted a length-prefixed PNG as
    // a 14-byte ETC1 tail. Verify the envelope and the actual PNG scanline.
    if header.pixel_format.is_none() {
        if let Some(tail) = header
            .header_len
            .checked_sub(14)
            .and_then(|pos| data.get(pos..))
        {
            if let Some(reason) = embedded_png_failure(tail) {
                return reason;
            }
        }
        if header.width == 0 && matches!(data.get(header.header_len..), Some([1, _, _, _, _])) {
            return "BSprite dimensions only, no pixel data";
        }
    }
    if header.width == 0 || header.height == 0 || header.image_size == 0 {
        return "BSprite header has no image payload";
    }
    if header
        .pixel_format
        .is_some_and(|format| !matches!(format, 0x8888 | 0x4444))
    {
        return "unsupported BSprite pixel format";
    }
    if header.pixel_format.is_none()
        && (header.width % 4 != 0
            || header.height % 4 != 0
            || header.image_size != u32::from(header.width) * u32::from(header.height) / 2)
    {
        return "inconsistent BSprite ETC1 dimensions or plane size";
    }
    "ETC1 pixel payload incomplete or unsupported"
}

fn convert(files: Vec<PathBuf>, cache: &Path, strict: bool) -> Result<()> {
    let textures_dir = subdir(cache, "textures")?;
    let tables_dir = subdir(cache, "tables")?;
    let lang_dir = subdir(cache, "lang")?;
    let meta_dir = subdir(cache, "meta")?;
    let contact = subdir(cache, "contact")?;
    let mut index = CacheIndex::default();
    let mut sheets = SheetBuilder::new(128, 8, 8);

    for (i, path) in files.iter().enumerate() {
        if i % 50 == 0 {
            eprintln!("Conversion {}/{}", i + 1, files.len());
        }
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let data = fs::read(path)?;
        // Le mode APK conserve déjà les blobs bruts. Voir recherche 78.
        if name == "27_003.bin" {
            if !strict {
                publish(&subdir(cache, "blobs")?.join(&name), &data)?;
            }
            continue;
        }
        if name == "19_055.bin" {
            publish(&subdir(cache, "panels")?.join(&name), &data)?;
            continue;
        }
        let is_bsprite = data.len() >= 2 && data[0] == 0xdf && data[1] == 0x05;
        let is_table = name.starts_with("21_");

        if is_bsprite && !is_table && !name.starts_with("22.pak_") {
            match decode_bsprite(&data).or_else(|| decode_opaque_etc1_plane(&data)) {
                Some(img) => {
                    let png_name = format!("{}.png", name.trim_end_matches(".bin"));
                    write_png(
                        &textures_dir.join(&png_name),
                        img.width as u32,
                        img.height as u32,
                        &img.rgba,
                    )?;
                    publish(&meta_dir.join(&name), &data[..img.header_len])?;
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
                    }
                    index.textures.push(entry);
                }
                None => {
                    // Keep the header parse info for diagnostics.
                    index
                        .failed
                        .push(format!("{}: {}", name, bsprite_failure_reason(&data)));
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
            if strict && dec.len() < 4 {
                return Err(format!("table tronquée : {name}").into());
            }
            publish(&tables_dir.join(&out_name), &dec)?;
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
            if strict && reborn_formats::lang::parse_lang(&data).is_empty() {
                return Err(format!("langue illisible : {name}").into());
            }
            publish(&lang_dir.join(&name), &data)?;
            index.lang.push(name.clone());
        }
    }

    sheets.save(&contact)?;
    publish(
        &cache.join("index.json"),
        &serde_json::to_vec_pretty(&index)?,
    )?;
    println!(
        "cache: {} textures, {} tables, {} lang files, {} failed -> {}",
        index.textures.len(),
        index.tables.len(),
        index.lang.len(),
        index.failed.len(),
        cache.display()
    );
    Ok(())
}

// zipfile understands the APK signing block and checks CRC on read. No ZIP
// filename is ever passed to the filesystem or interpreted by a shell.
const ZIP: &str = r#"
import hashlib,json,re,sys,zipfile
with zipfile.ZipFile(sys.argv[1]) as z:
    if len(sys.argv)==2:
        h=hashlib.sha256()
        with open(sys.argv[1],'rb') as f:
            for buf in iter(lambda:f.read(1048576),b''):
                h.update(buf)
        print(json.dumps([h.hexdigest(),[i.filename[7:] for i in z.infolist()
            if re.fullmatch(r'assets/([0-9]{1,9}|iav_data\.amz)',i.filename)]]))
    else:
        for name in sys.argv[2:]:
            key = name[1:] if name.startswith('@') else 'assets/'+name
            sys.stdout.buffer.write(z.read(key))
"#;

// Android binary XML (AXML) minimal reader for the splash gradient drawable.
const SPLASH: &str = r#"
import json,struct,sys,zipfile
z=zipfile.ZipFile(sys.argv[1])
data=z.read('res/drawable/logo_background_color.xml')
pos=8
strings=[]
resmap=[]
attrs={}
while pos < len(data):
    typ,hsz,size=struct.unpack_from('<HHI',data,pos)
    if typ==0x0001:
        cnt,sty_cnt,flags,str_start,sty_start=struct.unpack_from('<IIIII',data,pos+8)
        offs=struct.unpack_from('<%dI'%cnt,data,pos+hsz)
        base=pos+str_start
        for o in offs:
            p=base+o
            if flags & 0x100:
                x=data[p]; p+=1
                if x & 0x80:
                    x=((x & 0x7f)<<8)|data[p]; p+=1
                l=data[p]; p+=1
                if l & 0x80:
                    l=((l & 0x7f)<<8)|data[p]; p+=1
                strings.append(data[p:p+l].decode('utf-8','replace'))
            else:
                l=struct.unpack_from('<H',data,p)[0]
                strings.append(data[p+2:p+2+l*2].decode('utf-16-le','replace'))
    elif typ==0x0180:
        resmap=list(struct.unpack_from('<%dI'%((size-hsz)//4),data,pos+hsz))
    elif typ==0x0102:
        ns,name,attr_start,attr_size,attr_count=struct.unpack_from('<IIHHH',data,pos+16)
        ap=pos+16+attr_start
        for i in range(attr_count):
            a_ns,a_name,a_raw,a_size,a_res0,a_type,a_data=struct.unpack_from('<IIIHBBi',data,ap)
            attrs[strings[a_name]]=a_data & 0xffffffff
            ap+=attr_size
    pos+=size
def rgb(v):
    return [(v>>16)&255,(v>>8)&255,v&255]
angle=struct.unpack('<f',struct.pack('<I',attrs.get('angle',0)))[0]
print(json.dumps({'shape':attrs.get('shape',0),'type':attrs.get('type',0),
    'angle':angle,'start':rgb(attrs.get('startColor',0xff000000)),
    'end':rgb(attrs.get('endColor',0xff000000))}))
"#;

fn zip(apk: &Path, names: &[String]) -> Result<Vec<u8>> {
    let output = Command::new("python3")
        .args(["-I", "-c", ZIP])
        .arg(apk)
        .args(names)
        .output()
        .map_err(|e| format!("python3 requis : {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "APK illisible {} : {}",
            apk.display(),
            String::from_utf8_lossy(&output.stderr)
                .lines()
                .last()
                .unwrap_or("ZIP invalide")
        )
        .into());
    }
    Ok(output.stdout)
}

const SPLASH_LOGOS: [(&str, &str); 2] = [
    ("res/drawable/gameloft_logo.png", "gameloft_logo.png"),
    ("res/drawable/data_downloader_spash_logo.png", "logo.png"),
];

const LOADING_ASSETS: [(&str, &str); 9] = [
    ("res/drawable/loading_bg.png", "loading_bg.png"),
    (
        "res/drawable/data_downloader_slideshow_image_1.png",
        "data_downloader_slideshow_image_1.png",
    ),
    (
        "res/drawable/data_downloader_slideshow_image_2.png",
        "data_downloader_slideshow_image_2.png",
    ),
    (
        "res/drawable/data_downloader_slideshow_image_3.png",
        "data_downloader_slideshow_image_3.png",
    ),
    (
        "res/drawable/data_downloader_slideshow_image_4.png",
        "data_downloader_slideshow_image_4.png",
    ),
    (
        "res/drawable/data_downloader_background.9.png",
        "data_downloader_background.9.png",
    ),
    (
        "res/drawable/data_downloader_background_nexus9.9.png",
        "data_downloader_background_nexus9.9.png",
    ),
    ("res/layout/loadingbg.xml", "loadingbg.xml"),
    (
        "res/drawable/progress_bar_blue.xml",
        "progress_bar_blue.xml",
    ),
];

fn extract_loading_assets(apk: &Path, cache: &Path) -> Result<()> {
    let splash = subdir(cache, "splash")?;
    let out = subdir(&splash, "loading")?;
    for (resource, name) in LOADING_ASSETS {
        let member = format!("@{resource}");
        let bytes = zip(apk, &[member]).map_err(|error| {
            format!("ressource Android absente ou illisible ({resource}) : {error}")
        })?;
        if bytes.is_empty() {
            return Err(format!("ressource Android vide : {resource}").into());
        }
        publish(&out.join(name), &bytes)?;
    }
    Ok(())
}

fn extract_splash_logos(apk: &Path, cache: &Path) -> Result<()> {
    let splash = subdir(cache, "splash")?;
    for (resource, name) in SPLASH_LOGOS {
        let member = format!("@{resource}");
        let bytes = zip(apk, &[member]).map_err(|error| {
            format!("ressource Android absente ou illisible ({resource}) : {error}")
        })?;
        if bytes.is_empty() {
            return Err(format!("logo de démarrage absent de l’APK : {resource}").into());
        }
        publish(&splash.join(name), &bytes)?;
    }
    Ok(())
}

fn extract_splash(apk: &Path, cache: &Path) -> Result<()> {
    let out = subdir(cache, "splash")?;
    extract_splash_logos(apk, cache)?;
    let output = Command::new("python3")
        .args(["-I", "-c", SPLASH])
        .arg(apk)
        .output()
        .map_err(|e| format!("python3 requis : {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "ressource de démarrage illisible : {}",
            String::from_utf8_lossy(&output.stderr).lines().last().unwrap_or("erreur")
        )
        .into());
    }
    publish(&out.join("background.json"), &output.stdout)?;
    extract_loading_assets(apk, cache)?;
    Ok(())
}

fn groups(names: Vec<String>) -> Result<BTreeMap<String, Vec<String>>> {
    let mut groups = BTreeMap::<String, Vec<String>>::new();
    for name in names {
        let key = if name == "iav_data.amz" || name.len() < 4 {
            name.clone()
        } else {
            name[..name.len() - 3].to_owned()
        };
        groups.entry(key).or_default().push(name);
    }
    for (key, parts) in &mut groups {
        parts.sort();
        if parts[0] != *key {
            if parts
                .iter()
                .enumerate()
                .any(|(i, name)| *name != format!("{key}{i:03}"))
            {
                return Err(format!("fragments absents ou dupliqués : {key}").into());
            }
        } else if parts.len() != 1 {
            return Err(format!("archive ambiguë : {key}").into());
        }
    }
    for required in ["21", "22", "iav_data.amz"] {
        if !groups.contains_key(required) {
            return Err(format!("APK incomplet : assets/{required} absent").into());
        }
    }
    Ok(groups)
}

fn extract_group(key: &str, split: bool, data: &[u8]) -> Result<Vec<(String, Vec<u8>)>> {
    if key == "iav_data.amz" {
        let mut files = Vec::new();
        let mut seen = BTreeSet::new();
        for entry in reborn_formats::amz::extract_amz(data) {
            let name = entry.name.replace('/', "_");
            if !safe_name(&name) || !seen.insert(name.clone()) {
                return Err(format!("nom AMZ refusé : {name:?}").into());
            }
            files.push((name, entry.data));
        }
        if files.is_empty()
            || !data
                .windows(4)
                .rposition(|w| w == b"PK\x05\x06")
                .is_some_and(|pos| {
                    data.get(pos + 20..pos + 22).is_some_and(|b| {
                        pos + 22 + u16::from_le_bytes([b[0], b[1]]) as usize == data.len()
                    })
                })
        {
            return Err("AMZ vide, tronqué ou invalide".into());
        }
        return Ok(files);
    }
    let (count, _, offsets) = aurora::parse_header(data).ok_or("en-tête AuroraX invalide")?;
    if (offsets[0] as usize) < 6 + 4 * (count + 1)
        || offsets[count] as usize != data.len()
        || offsets.windows(2).any(|p| p[1].saturating_sub(p[0]) <= 1)
    {
        return Err("offsets AuroraX invalides ou archive tronquée".into());
    }
    let prefix = match key {
        "21" => "21".to_owned(),
        "22" => "22.pak".to_owned(),
        _ if split => format!("{key}.pak"),
        _ => key.to_owned(),
    };
    let mut files = Vec::new();
    for entry in aurora::extract_archive(data).ok_or("AuroraX invalide")? {
        let i = entry.index;
        let start = offsets[i] as usize;
        let raw = &data[start + 1..offsets[i + 1] as usize];
        // The formats reader falls back to raw bytes on LZMA errors.
        if entry.data == raw && data[start] == 0x7f {
            return Err(format!("flux LZMA invalide à l’entrée {i}").into());
        }
        files.push((format!("{prefix}_{i:03}.bin"), entry.data));
    }
    Ok(files)
}

fn safe_name(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('.') && !name.contains(['/', '\\', '\0'])
}

fn fingerprint(bytes: &[u8]) -> u64 {
    let mut h = DefaultHasher::new();
    bytes.hash(&mut h);
    h.finish()
}

type Checkpoint = BTreeMap<String, u64>;

fn resume(marker: &Path, out: &Path) -> Option<Checkpoint> {
    if marker.is_symlink() {
        return None;
    }
    let (checksum, saved): (u64, Checkpoint) =
        serde_json::from_slice(&fs::read(marker).ok()?).ok()?;
    if fingerprint(&serde_json::to_vec(&saved).ok()?) != checksum {
        return None;
    }
    if saved.is_empty() {
        return None;
    }
    for (name, hash) in &saved {
        let file = out.join(name);
        if !safe_name(name) || file.is_symlink() || fingerprint(&fs::read(file).ok()?) != *hash {
            return None;
        }
    }
    Some(saved)
}

fn import_apk(apk: &Path, cache: &Path) -> Result<()> {
    eprintln!("Vérification de l’APK {}", apk.display());
    let (digest, names): (String, Vec<String>) = serde_json::from_slice(&zip(apk, &[])?)?;
    let groups = groups(names)?;
    if !cache.join(".import-v1").try_exists()? && fs::read_dir(cache)?.next().is_some() {
        return Err("cache non vide sans état de reprise, choisir un dossier vide".into());
    }
    let state = subdir(cache, ".import-v1")?;
    let source = state.join("sha256");
    if !source.try_exists()?
        && fs::read_dir(&state)?
            .filter_map(|e| e.ok())
            .any(|e| e.path().extension().is_some_and(|x| x == "json"))
    {
        return Err("empreinte APK manquante, choisir un cache distinct".into());
    }
    if source.try_exists()? && fs::read(&source)? != digest.as_bytes() {
        return Err("autre APK détecté, choisir un cache distinct".into());
    }
    publish(&source, digest.as_bytes())?;
    let blobs = subdir(cache, "blobs")?;
    let amz = subdir(cache, "amz")?;
    let mut files = Vec::new();
    for (i, (key, parts)) in groups.iter().enumerate() {
        let is_amz = key == "iav_data.amz";
        let out = if is_amz { &amz } else { &blobs };
        let marker = state.join(format!("{key}.json"));
        let progress = format!("[{}/{}] {key}", i + 1, groups.len());
        let saved = if let Some(saved) = resume(&marker, out) {
            eprintln!("{progress} reprise vérifiée ({} fichiers)", saved.len());
            saved
        } else {
            eprintln!("{progress} extraction");
            let data = zip(apk, parts)?;
            let entries = match key.as_str() {
                "0" | "999" => vec![(format!("raw_{key}.bin"), data)],
                _ => extract_group(key, parts.len() > 1, &data)
                    .map_err(|e| format!("archive {key} : {e}"))?,
            };
            let mut saved = Checkpoint::new();
            for (name, bytes) in entries {
                publish(&out.join(&name), &bytes)?;
                saved.insert(name, fingerprint(&bytes));
            }
            let checksum = fingerprint(&serde_json::to_vec(&saved)?);
            publish(&marker, &serde_json::to_vec(&(checksum, &saved))?)?;
            saved
        };
        if !is_amz {
            files.extend(saved.keys().map(|name| out.join(name)));
        }
    }
    files.sort();
    if let Err(e) = extract_splash(apk, cache) {
        eprintln!("ressources de démarrage absentes de l’APK : {e}");
    }
    convert(files, cache, true)
}

fn import_splash(apk: &Path, target: &Path) -> Result<PathBuf> {
    let cache = directory(target)
        .map_err(|error| format!("cache {} : {error}", target.display()))?;
    extract_splash(apk, &cache)?;
    Ok(cache)
}

fn run() -> Result<()> {
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    if args
        .first()
        .is_some_and(|p| p == Path::new("--help") || p == Path::new("-h"))
    {
        println!("reborn-import <jeu.apk> [cache]\nreborn-import [dossier_extrait] [cache] [iav_data.amz]\nreborn-import --splash <jeu.apk> [cache]\nreborn-import --animaux-2015 <pack.amz> [cache]\nCache par défaut : ~/iav-cache. Reprise automatique.");
        return Ok(());
    }
    if args
        .first()
        .is_some_and(|p| p == Path::new("--animaux-2015"))
    {
        let pack = args.get(1).ok_or("pack de version requis pour --animaux-2015")?;
        let target = args.get(2).cloned().unwrap_or(home("iav-cache")?);
        return merge_animaux2015(pack, &target);
    }
    if args.first().is_some_and(|p| p == Path::new("--splash")) {
        let apk = args.get(1).ok_or("APK requis pour --splash")?;
        let target = args.get(2).cloned().unwrap_or(home("iav-cache")?);
        let cache = import_splash(apk, &target)?;
        println!("splash extrait dans {}", cache.join("splash").display());
        return Ok(());
    }
    let input = match args.first() {
        Some(p) => p.clone(),
        None => home("iav-extracted")?,
    };
    let dir = input.is_dir();
    if args.len() > if dir { 3 } else { 2 } {
        return Err("arguments invalides, voir --help".into());
    }
    if !dir && !input.is_file() {
        return Err(format!("entrée absente : {}", input.display()).into());
    }
    let target = match args.get(1) {
        Some(p) => p.clone(),
        None => home("iav-cache")?,
    };
    let cache = directory(&target).map_err(|e| format!("cache {} : {e}", target.display()))?;
    let lock = fs::File::open(&cache)?;
    lock.try_lock()
        .map_err(|e| format!("verrou du cache {} : {e}", cache.display()))?;
    if !dir {
        return import_apk(&input, &cache);
    }
    if cache.join(".import-v1").try_exists()? {
        return Err("cache APK réservé, choisir un autre dossier".into());
    }
    let mut files = Vec::new();
    for entry in fs::read_dir(input)? {
        let entry = entry?;
        if entry.file_type()?.is_file() && entry.path().extension().is_some_and(|x| x == "bin") {
            files.push(entry.path())
        }
    }
    if files.is_empty() {
        return Err("aucun blob .bin".into());
    }
    files.sort();
    let amz = args.get(2).cloned().or_else(|| {
        home("apks/iav_assets/assets/iav_data.amz")
            .ok()
            .filter(|p| p.is_file())
    });
    if let Some(path) = amz {
        let out = subdir(&cache, "amz")?;
        for (name, data) in extract_group("iav_data.amz", false, &fs::read(path)?)? {
            publish(&out.join(name), &data)?;
        }
    }
    convert(files, &cache, false)
}

/// Fusionne les 36 animaux d'événement du pack 2015 dans les tables du cache.
///
/// Le pack et le cache restent hors dépôt ; seules les tables `21_001` et
/// `21_002` du cache sont réécrites (voir `animaux2015`).
fn merge_animaux2015(pack: &Path, target: &Path) -> Result<()> {
    if !pack.is_file() {
        return Err(format!("pack absent : {}", pack.display()).into());
    }
    let cache = directory(target).map_err(|e| format!("cache {} : {e}", target.display()))?;
    let lock = fs::File::open(&cache)?;
    lock.try_lock()
        .map_err(|e| format!("verrou du cache {} : {e}", cache.display()))?;
    let tables = reborn_formats::pack::tables(&fs::read(pack)?)
        .ok_or("archive 21 absente ou illisible dans le pack")?;
    let table = |n: u16| {
        tables
            .iter()
            .find(|(index, _)| *index == n)
            .map(|(_, data)| data.clone())
            .ok_or_else(|| {
                Box::<dyn std::error::Error>::from(format!("table 21_{n:03} absente du pack"))
            })
    };
    let dir = subdir(&cache, "tables")?;
    let cache_001 = fs::read(dir.join("21_001.bin"))?;
    let cache_002 = fs::read(dir.join("21_002.bin"))?;
    let (merged_001, merged_002, report) =
        animaux2015::merge(&cache_001, &cache_002, &table(1)?, &table(2)?)?;
    publish(&dir.join("21_001.bin"), &merged_001)?;
    publish(&dir.join("21_002.bin"), &merged_002)?;
    println!(
        "animaux d'événement 2015 : {} ajouté(s) [{}], {} offre(s), {} éléments au total",
        report.animals.len(),
        report.animals.join(" "),
        report.offers.len(),
        report.elements
    );
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Import impossible : {e}");
        std::process::exit(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temporary_directory() -> PathBuf {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "reborn-import-loading-{}-{stamp}",
            std::process::id()
        ));
        fs::create_dir(&dir).unwrap();
        dir
    }

    fn synthetic_apk(path: &Path, omit: Option<&str>) {
        let mut command = Command::new("python3");
        command
            .args([
                "-I",
                "-c",
                "import sys,zipfile\nwith zipfile.ZipFile(sys.argv[1], 'w') as z:\n    for name in sys.argv[2:]: z.writestr(name, name.encode())\n",
            ])
            .arg(path);
        command.args(
            SPLASH_LOGOS
                .iter()
                .map(|(resource, _)| *resource)
                .chain(LOADING_ASSETS.iter().map(|(resource, _)| *resource))
                .filter(|resource| Some(*resource) != omit),
        );
        assert!(command.status().unwrap().success());
    }

    #[test]
    fn copies_gameloft_and_downloader_logos_to_distinct_cache_files() {
        let root = temporary_directory();
        let apk = root.join("synthetic.apk");
        let cache = root.join("cache");
        fs::create_dir(&cache).unwrap();
        synthetic_apk(&apk, None);

        extract_splash_logos(&apk, &cache).unwrap();

        let splash = cache.join("splash");
        for (resource, name) in SPLASH_LOGOS {
            assert_eq!(fs::read(splash.join(name)).unwrap(), resource.as_bytes());
        }
        assert_ne!(
            fs::read(splash.join("gameloft_logo.png")).unwrap(),
            fs::read(splash.join("logo.png")).unwrap()
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn reports_a_missing_gameloft_logo_by_apk_path() {
        let root = temporary_directory();
        let apk = root.join("synthetic.apk");
        let cache = root.join("cache");
        fs::create_dir(&cache).unwrap();
        let missing = "res/drawable/gameloft_logo.png";
        synthetic_apk(&apk, Some(missing));

        let error = extract_splash_logos(&apk, &cache).unwrap_err();

        assert!(error.to_string().contains(missing));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn copies_loading_assets_and_android_layout_to_the_cache() {
        let root = temporary_directory();
        let apk = root.join("synthetic.apk");
        let cache = root.join("cache");
        fs::create_dir(&cache).unwrap();
        synthetic_apk(&apk, None);

        extract_loading_assets(&apk, &cache).unwrap();

        let loading = cache.join("splash/loading");
        for (resource, name) in LOADING_ASSETS {
            assert_eq!(fs::read(loading.join(name)).unwrap(), resource.as_bytes());
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn reports_the_missing_loading_resource_by_apk_path() {
        let root = temporary_directory();
        let apk = root.join("synthetic.apk");
        let cache = root.join("cache");
        fs::create_dir(&cache).unwrap();
        let missing = "res/drawable/loading_bg.png";
        synthetic_apk(&apk, Some(missing));

        let error = extract_loading_assets(&apk, &cache).unwrap_err();

        assert!(error.to_string().contains(missing));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn refuses_splash_cache_inside_the_repository() {
        let cache = std::env::current_dir()
            .unwrap()
            .join(format!(
                "target/reborn-splash-cache-guard-{}",
                std::process::id()
            ));

        let error = directory(&cache).unwrap_err();

        assert!(error.to_string().contains("cache interdit dans un dépôt Git"));
        assert!(!cache.exists());
    }

    #[test]
    fn splash_import_accepts_an_existing_imported_cache() {
        let root = temporary_directory();
        let cache = root.join("cache");
        fs::create_dir(&cache).unwrap();
        fs::create_dir(cache.join(".import-v1")).unwrap();
        let apk = root.join("invalid.apk");
        fs::write(&apk, b"not an APK").unwrap();

        let error = import_splash(&apk, &cache).unwrap_err().to_string();
        fs::remove_dir_all(root).unwrap();

        assert!(error.contains("APK illisible"));
    }

    #[test]
    fn distinguishes_missing_pixels_from_missing_dimensions() {
        let mut data = vec![0xdf, 5, 0, 0, 0, 0];
        assert_eq!(
            bsprite_failure_reason(&data),
            "BSprite header has no image payload"
        );
        data.extend([1, 4, 0, 8, 0]);
        assert_eq!(
            bsprite_failure_reason(&data),
            "BSprite dimensions only, no pixel data"
        );
    }

    #[test]
    fn checks_png_length_and_pixel_stream() {
        let mut image = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut image, 1, 1);
            enc.set_color(png::ColorType::Indexed);
            enc.set_depth(png::BitDepth::Eight);
            enc.set_palette(vec![0, 1, 2]);
            enc.write_header().unwrap().write_image_data(&[0]).unwrap();
        }
        let mut tail = (image.len() as u16).to_le_bytes().to_vec();
        tail.extend(image);
        tail.extend([0, 0]);
        assert_eq!(
            embedded_png_failure(&tail),
            Some("unsupported embedded PNG")
        );
        let idat = tail.windows(4).position(|w| w == b"IDAT").unwrap();
        tail[idat + 4] ^= 255;
        assert_eq!(
            embedded_png_failure(&tail),
            Some("invalid embedded PNG pixel data (indexed 1x1)")
        );
        tail.pop();
        assert_eq!(embedded_png_failure(&tail), None);
    }
}
