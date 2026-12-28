#![cfg(target_os = "linux")]
use std::fs;
use std::os::unix::fs::{symlink, MetadataExt, PermissionsExt};
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = PathBuf::from("/tmp").join(format!(
            "reborn-i2-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn apk(&self, mode: &str) {
        fs::write(
            self.0.join("encoded"),
            reborn_formats::xor32::encode(b"abcdefgh"),
        )
        .unwrap();
        assert!(Command::new("python3")
            .current_dir(&self.0)
            .args([
                "-I",
                "-c",
                r#"
from io import BytesIO
from pathlib import Path
import lzma,struct,sys,zipfile
mode=sys.argv[1]
def pack(*items):
    chunks=[b'\x7f'+lzma.compress(x,format=lzma.FORMAT_ALONE) for x in items]
    offsets=[10+4*len(items)]
    for chunk in chunks:
        offsets.append(offsets[-1]+len(chunk))
    return struct.pack('<HI'+'I'*len(offsets),len(items),1,*offsets)+b''.join(chunks)
def inner(name,data):
    f=BytesIO()
    with zipfile.ZipFile(f,'w',zipfile.ZIP_DEFLATED) as z:
        z.writestr(name,data)
    return f.getvalue()
with zipfile.ZipFile('jeu test.apk','w',zipfile.ZIP_DEFLATED) as z:
    z.writestr('../outside',b'ignored')
    plane=struct.pack('<I',512)+bytes(512)
    sprite=struct.pack('<HIBHHB',0x05df,0,1,32,32,2)+plane+plane
    z.writestr('assets/1',pack(sprite,sprite))
    tables=pack(*([Path('encoded').read_bytes()]*10+[b'abcdefgh']))
    z.writestr('assets/21',tables[:-1] if mode=='offset' else tables)
    lang=pack(b'\0\x01K\0\x01V\0\0\0\x01\0\0\0\x1c')
    z.writestr('assets/22001',lang[12:])
    if mode!='gap':
        z.writestr('assets/22000',lang[:12])
    if mode!='missing':
        amz=b'header'+inner('tile.data',b'first')+inner('dir/file',b'second')
        z.writestr('assets/iav_data.amz',amz[:-1] if mode=='truncated' else amz)
"#,
                mode
            ])
            .status()
            .unwrap()
            .success())
    }
    fn run(&self, args: &[&str], ok: bool) -> Output {
        let out = Command::new(env!("CARGO_BIN_EXE_reborn-import"))
            .current_dir(&self.0)
            .env("HOME", &self.0)
            .args(args)
            .output()
            .unwrap();
        assert_eq!(
            out.status.success(),
            ok,
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(!String::from_utf8_lossy(&out.stderr).contains("panicked"));
        out
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap()
    }
}

#[test]
fn full_import_and_verified_restart() {
    let t = Temp::new();
    t.apk("ok");
    let args = ["jeu test.apk"];
    t.run(&args, true);
    let cache = t.0.join("iav-cache");
    let read = |path: &str| fs::read(cache.join(path)).unwrap();
    let index = read("index.json");
    let json: serde_json::Value = serde_json::from_slice(&index).unwrap();
    assert_eq!(json["textures"][1]["sheet"], 0);
    assert_eq!(json["textures"][1]["cell"], 1);
    assert!(read("textures/1_000.png").starts_with(b"\x89PNG"));
    assert_eq!(read("meta/1_000.bin").len(), 20);
    assert_eq!(read("tables/21_000.bin"), b"abcdefgh");
    assert_eq!(read("tables/21_010.bin"), b"abcdefgh");
    assert_eq!(json["lang"][0], "22.pak_000.bin");
    assert_eq!(read("amz/dir_file"), b"second");
    assert!(!t.0.join("outside").exists());
    let inode = || fs::metadata(cache.join("blobs/1_000.bin")).unwrap().ino();
    let before = inode();
    fs::remove_file(cache.join("index.json")).unwrap();
    fs::write(cache.join("blobs/21_000.bin"), b"12345678").unwrap();
    fs::write(cache.join("tables/21_000.bin"), b"12345678").unwrap();
    fs::remove_file(cache.join("amz/tile.data")).unwrap();
    let out = t.run(&args, true);
    assert!(String::from_utf8_lossy(&out.stderr).contains("reprise vérifiée"));
    assert_eq!(before, inode());
    assert_eq!(read("index.json"), index);
    assert_eq!(read("amz/tile.data"), b"first");
    assert_eq!(read("tables/21_000.bin"), b"abcdefgh");
    t.run(&args, true);
    fs::OpenOptions::new()
        .append(true)
        .open(t.0.join(args[0]))
        .unwrap()
        .set_len(fs::metadata(t.0.join(args[0])).unwrap().len() + 1)
        .unwrap();
    t.run(&args, false);
    assert_eq!(read("index.json"), index);
}

#[test]
fn missing_and_corrupt_inputs() {
    let t = Temp::new();
    t.run(&["absent.apk"], false);
    fs::write(t.0.join("bad.apk"), b"no zip").unwrap();
    t.run(&["bad.apk"], false);
    for mode in ["missing", "gap", "offset", "truncated"] {
        t.apk(mode);
        t.run(&["jeu test.apk", mode], false);
        assert!(!t.0.join(mode).join("index.json").exists());
    }
}

#[test]
fn protects_repository_existing_files_and_links() {
    let t = Temp::new();
    t.apk("ok");
    fs::create_dir_all(t.0.join("repo/.git")).unwrap();
    symlink(t.0.join("repo"), t.0.join("alias")).unwrap();
    t.run(&["jeu test.apk", "alias/out"], false);
    assert!(!t.0.join("repo/out").exists());
    fs::create_dir(t.0.join("cache")).unwrap();
    fs::write(t.0.join("cache/keep"), b"keep").unwrap();
    t.run(&["jeu test.apk", "cache"], false);
    t.run(&["jeu test.apk"], true);
    let table = t.0.join("iav-cache/tables/21_000.bin");
    fs::remove_file(&table).unwrap();
    symlink(t.0.join("cache/keep"), table).unwrap();
    t.run(&["jeu test.apk"], false);
    assert_eq!(fs::read(t.0.join("cache/keep")).unwrap(), b"keep");
}

#[test]
fn directory_mode_permissions_and_lock() {
    let t = Temp::new();
    let dir = t.0.join("input");
    fs::create_dir(&dir).unwrap();
    t.run(&["input"], false);
    fs::write(dir.join("21_010.bin"), b"plain").unwrap();
    let cache = t.0.join("cache");
    fs::create_dir(&cache).unwrap();
    let lock = fs::File::open(&cache).unwrap();
    lock.lock().unwrap();
    t.run(&["input", "cache"], false);
    drop(lock);
    if fs::metadata(&dir).unwrap().uid() != 0 {
        fs::set_permissions(&cache, fs::Permissions::from_mode(0o500)).unwrap();
        t.run(&["input", "cache"], false);
        fs::set_permissions(&cache, fs::Permissions::from_mode(0o700)).unwrap();
    }
    t.run(&["input", "cache"], true);
    assert_eq!(fs::read(cache.join("tables/21_010.bin")).unwrap(), b"plain");
}

fn etc1_color_only(width: u16, height: u16, pixels: &[u8], with_tail_meta: bool) -> Vec<u8> {
    let mut data = vec![0xdf, 0x05];
    data.extend_from_slice(&0u32.to_le_bytes());
    data.push(1);
    data.extend_from_slice(&width.to_le_bytes());
    data.extend_from_slice(&height.to_le_bytes());
    data.push(2);
    data.extend_from_slice(&((width as u32 * height as u32) / 2).to_le_bytes());
    if with_tail_meta {
        data.extend_from_slice(&0u32.to_le_bytes());
    }
    data.extend_from_slice(pixels);
    data
}

#[test]
fn decodes_single_plane_etc1_and_rejects_truncated_pixels() {
    let t = Temp::new();
    let input = t.0.join("input");
    fs::create_dir(&input).unwrap();
    fs::write(
        input.join("single.bin"),
        etc1_color_only(4, 4, &[0; 8], true),
    )
    .unwrap();
    fs::write(
        input.join("overlap.bin"),
        etc1_color_only(4, 4, &[0; 8], false),
    )
    .unwrap();
    fs::write(
        input.join("truncated.bin"),
        etc1_color_only(4, 4, &[0; 3], true),
    )
    .unwrap();

    t.run(&["input", "cache"], true);
    let cache = t.0.join("cache");
    let index: serde_json::Value =
        serde_json::from_slice(&fs::read(cache.join("index.json")).unwrap()).unwrap();
    assert_eq!(index["textures"].as_array().unwrap().len(), 2);
    assert_eq!(index["failed"].as_array().unwrap().len(), 1);
    assert!(index["failed"][0]
        .as_str()
        .unwrap()
        .contains("ETC1 pixel payload incomplete"));

    for name in ["single.png", "overlap.png"] {
        let decoder = png::Decoder::new(fs::File::open(cache.join("textures").join(name)).unwrap());
        let mut reader = decoder.read_info().unwrap();
        let mut pixels = vec![0; reader.output_buffer_size()];
        let frame = reader.next_frame(&mut pixels).unwrap();
        assert!(pixels[..frame.buffer_size()]
            .as_chunks::<4>()
            .0
            .iter()
            .all(|pixel| pixel[3] == 255));
    }
}
