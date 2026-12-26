//! Single-writer Linux save directory. Publishing the journal commits intent.
//! Finish pending renames before any client reads. Keep one previous generation.
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
};

fn parent(path: &Path) -> &Path {
    path.parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
}
fn valid(name: &str) -> bool {
    !name.starts_with(".reborn-") && Path::new(name).file_name().is_some_and(|n| n == name)
}
fn invalid() -> io::Error {
    io::ErrorKind::InvalidData.into()
}
fn sync(dir: &Path) -> io::Result<()> {
    File::open(dir)?.sync_all()
}
fn write(path: &Path, data: &[u8]) -> io::Result<()> {
    let mut f = File::create_new(path)?;
    f.write_all(data)?;
    f.sync_all()
}
#[derive(Serialize, Deserialize)]
struct Entry {
    name: String,
    crc: u32,
    previous: bool,
}

fn parse_journal(bytes: &[u8]) -> io::Result<Vec<Entry>> {
    let entries: Vec<Entry> = serde_json::from_slice(bytes)?;
    let mut seen = std::collections::HashSet::new();
    if entries.is_empty()
        || entries
            .iter()
            .any(|e| !valid(&e.name) || !seen.insert(&e.name))
    {
        return Err(invalid());
    }
    Ok(entries)
}

#[test]
fn fuzz_journal() {
    crate::mutations::exercise(br#"[{"name":"map","previous":true,"crc":42}]"#, |bytes| {
        if let Ok(entries) = parse_journal(bytes) {
            for e in entries {
                assert_eq!(Path::new(&e.name).components().count(), 1);
                assert!(!Path::new(&e.name).is_absolute());
            }
        }
    });
}

pub struct Session {
    root: PathBuf,
    _lock: File,
}
impl Session {
    pub fn open(map: &Path) -> io::Result<Self> {
        let dir = parent(map);
        fs::create_dir_all(dir)?;
        let lock = File::open(dir)?;
        lock.try_lock()?;
        let session = Self {
            root: dir.into(),
            _lock: lock,
        };
        session.recover()?;
        Ok(session)
    }
    fn recover(&self) -> io::Result<()> {
        let dir = &self.root;
        let pending = dir.join(".reborn-pending");
        if !pending.try_exists()? {
            return Ok(());
        }
        if !pending.symlink_metadata()?.is_dir() {
            return Err(invalid());
        }
        let entries = parse_journal(&fs::read(pending.join("journal.json"))?)?;
        for (i, e) in entries.iter().enumerate() {
            let tmp = pending.join(format!("new-{i}"));
            let target = dir.join(&e.name);
            let source = if tmp.try_exists()? { &tmp } else { &target };
            if !source.symlink_metadata()?.is_file() || crc32fast::hash(&fs::read(source)?) != e.crc
            {
                return Err(invalid());
            }
        }
        for (i, e) in entries.iter().enumerate() {
            let tmp = pending.join(format!("new-{i}"));
            if tmp.try_exists()? {
                fs::rename(tmp, dir.join(&e.name))?
            }
        }
        sync(dir)?;
        sync(&pending)?;
        let backup = dir.join(".reborn-backup");
        if backup.try_exists()? {
            if !backup.join("journal.json").is_file() {
                return Err(invalid());
            }
            fs::rename(&backup, dir.join(".reborn-retired"))?;
        }
        fs::rename(pending, backup)?;
        sync(dir)?;
        Ok(())
    }
    fn clean(&self) -> io::Result<()> {
        for name in [".reborn-preparing", ".reborn-retired"] {
            let path = self.root.join(name);
            if path.try_exists()? {
                if !path.symlink_metadata()?.is_dir() {
                    return Err(invalid());
                }
                for item in fs::read_dir(&path)? {
                    let item = item?;
                    let n = item.file_name();
                    let n = n.to_str().ok_or_else(invalid)?;
                    let numbered = n
                        .strip_prefix("new-")
                        .or_else(|| n.strip_prefix("old-"))
                        .is_some_and(|v| v.parse::<usize>().is_ok());
                    if !item.file_type()?.is_file() || !(numbered || n == "journal.json") {
                        return Err(invalid());
                    }
                    fs::remove_file(item.path())?;
                }
                fs::remove_dir(path)?
            }
        }
        Ok(())
    }
}

#[derive(Default)]
pub struct Batch(Vec<(PathBuf, Vec<u8>)>);
impl Batch {
    pub fn stage(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        if !path.file_name().and_then(|n| n.to_str()).is_some_and(valid)
            || self
                .0
                .iter()
                .any(|(p, _)| p == path || parent(p) != parent(path))
            || path.is_symlink()
            || (path.try_exists()? && !path.is_file())
        {
            return Err(invalid());
        }
        self.0.push((path.into(), bytes.into()));
        Ok(())
    }
    fn publish(self, s: &Session) -> io::Result<()> {
        let root = &s.root;
        if self.0.is_empty() || self.0.iter().any(|(p, _)| parent(p) != root) {
            return Err(invalid());
        }
        s.recover()?;
        s.clean()?;
        let tmp = root.join(".reborn-preparing");
        fs::create_dir(&tmp)?;
        let mut list = Vec::new();
        for (i, (path, data)) in self.0.iter().enumerate() {
            let previous = path.try_exists()?;
            if previous {
                fs::hard_link(path, tmp.join(format!("old-{i}")))?
            }
            write(&tmp.join(format!("new-{i}")), data)?;
            list.push(Entry {
                name: path.file_name().unwrap().to_str().unwrap().into(),
                crc: crc32fast::hash(data),
                previous,
            });
        }
        write(&tmp.join("journal.json"), &serde_json::to_vec(&list)?)?;
        sync(&tmp)?;
        fs::rename(tmp, root.join(".reborn-pending"))?;
        sync(root)
    }
    pub fn commit(self, s: &Session) -> io::Result<()> {
        self.publish(s)?;
        s.recover()?;
        s.clean()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn damaged_pending_batch_is_rejected_before_first_replacement() {
        let root = std::env::temp_dir().join(format!("damaged-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let a = root.join("a");
        let b = root.join("b");
        fs::write(&a, b"old").unwrap();
        let session = Session::open(&a).unwrap();
        let mut batch = Batch::default();
        batch.stage(&a, b"one").unwrap();
        batch.stage(&b, b"two").unwrap();
        batch.publish(&session).unwrap();
        drop(session);
        fs::write(root.join(".reborn-pending/new-1"), b"bad").unwrap();
        assert!(Session::open(&a).is_err());
        assert_eq!(fs::read(&a).unwrap(), b"old");
        assert!(!b.exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn restart_after_partial_rename() {
        let root = std::env::temp_dir().join(format!("txn-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let a = root.join("a");
        let b = root.join("b");
        fs::write(&a, b"old").unwrap();
        let session = Session::open(&a).unwrap();
        assert!(Session::open(&b).is_err());
        let mut batch = Batch::default();
        batch.stage(&a, b"1").unwrap();
        assert!(batch.stage(&a, b"2").is_err());
        batch.stage(&b, b"2").unwrap();
        batch.publish(&session).unwrap();
        fs::rename(root.join(".reborn-pending/new-0"), &a).unwrap();
        drop(session);
        let s = Session::open(&a).unwrap();
        assert_eq!(fs::read(&a).unwrap(), b"1");
        assert_eq!(fs::read(&b).unwrap(), b"2");
        assert_eq!(fs::read(root.join(".reborn-backup/old-0")).unwrap(), b"old");
        for i in 0..4 {
            let mut batch = Batch::default();
            batch.stage(&a, &[i]).unwrap();
            batch.commit(&s).unwrap();
        }
        assert_eq!(fs::read(root.join(".reborn-backup/old-0")).unwrap(), [2]);
        fs::remove_dir_all(root).unwrap();
    }
}
