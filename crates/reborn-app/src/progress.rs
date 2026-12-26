use reborn_core::{Game, QuestLog};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, io::{self, Write}, path::Path};

#[derive(Serialize, Deserialize)]
struct Progress {
    version: u32,
    map_crc: u32,
    coins: u64,
    level: u32,
    xp: u64,
    acorns: u64,
    tasks: HashMap<String, Vec<String>>,
    collected: HashMap<String, u64>,
}

// Prepare every file before replacing any existing data. Renames are atomic
// per file. A system crash between renames can still interrupt the batch.
#[derive(Default)]
pub struct Batch(Vec<(std::path::PathBuf, std::path::PathBuf)>);

impl Batch {
    pub fn stage(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        if path.is_dir() {
            return Err(io::Error::from(io::ErrorKind::IsADirectory));
        }
        let mut tmp = path.as_os_str().to_owned();
        tmp.push(".reborn.tmp");
        let mut file = fs::File::create_new(&tmp)?;
        self.0.push((tmp.into(), path.into()));
        file.write_all(bytes)?;
        file.sync_all()
    }

    pub fn commit(mut self) -> io::Result<()> {
        while let Some((tmp, dest)) = self.0.last() {
            fs::rename(tmp, dest)?;
            self.0.pop();
        }
        Ok(())
    }
}

impl Drop for Batch {
    fn drop(&mut self) {
        for (tmp, _) in &self.0 {
            let _ = fs::remove_file(tmp);
        }
    }
}

fn sibling(map: &Path) -> std::path::PathBuf {
    let mut path = map.as_os_str().to_owned();
    path.push(".reborn.json");
    path.into()
}

pub fn save(batch: &mut Batch, map: &Path, bytes: &[u8], g: &Game, log: Option<&QuestLog>) -> io::Result<()> {
    let state = Progress {
        version: 1,
        map_crc: crc32fast::hash(bytes),
        coins: g.coins,
        level: g.level,
        xp: g.xp,
        acorns: g.acorns,
        tasks: log.map(|q| q.done_tasks.clone()).unwrap_or_default(),
        collected: log.map(|q| q.collected.clone()).unwrap_or_default(),
    };
    batch.stage(&sibling(map), &serde_json::to_vec(&state)?)
}

pub fn restore(map: &Path, bytes: &[u8], g: &mut Game, log: Option<&mut QuestLog>) -> io::Result<()> {
    let data = match fs::read(sibling(map)) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        result => result?,
    };
    let p: Progress = serde_json::from_slice(&data)?;
    if p.version != 1 || p.map_crc != crc32fast::hash(bytes) || p.level == 0 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "incompatible local progress"));
    }
    g.coins = p.coins;
    g.level = p.level;
    g.xp = p.xp;
    g.acorns = p.acorns;
    if let Some(q) = log {
        q.done_tasks = p.tasks;
        q.collected = p.collected;
    }
    Ok(())
}

pub fn load_levels(cache: &Path, game: &mut Game) {
    let path = cache.join("tables/21_011.bin");
    let entries = fs::read(&path)
        .ok()
        .and_then(|b| reborn_formats::tables::parse_levels(&b));
    match entries {
        Some(entries) => {
            if let Some(steps) = reborn_formats::tables::level_steps(&entries) {
                if game.set_level_steps(steps) {
                    return;
                }
            }
            event!(2, "invalid level table: {}", path.display());
        }
        None => event!(2, "cannot read level table: {}", path.display()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use reborn_formats::save::{SaveFile, HEADER_LEN};

    #[test]
    fn local_progress_roundtrip_and_replacement() {
        let dir = std::env::temp_dir().join(format!("reborn-test-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("map");
        let map = SaveFile { header: vec![0; HEADER_LEN], objects: vec![] };
        let mut game = Game::from_save(&map);
        let bytes = map.encode_encrypted();
        restore(&path, &bytes, &mut game, None).unwrap();
        game.coins = 0;
        game.acorns = 7;
        game.xp = 12345;
        game.level = 8;
        let mut batch = Batch::default();
        batch.stage(&path, &bytes).unwrap();
        save(&mut batch, &path, &bytes, &game, None).unwrap();
        batch.commit().unwrap();
        let disk = fs::read(&path).unwrap();
        let mut loaded = Game::from_save(&SaveFile::decode(&disk).unwrap());
        restore(&path, &disk, &mut loaded, None).unwrap();
        assert_eq!((loaded.coins, loaded.acorns, loaded.xp, loaded.level), (0, 7, 12345, 8));
        loaded.coins = 11;
        assert!(restore(&path, b"other", &mut loaded, None).is_err());
        assert_eq!(loaded.coins, 11);
        {
            let mut failed = Batch::default();
            failed.stage(&path, b"changed").unwrap();
            assert!(failed.stage(&dir, b"invalid").is_err());
        }
        assert_eq!(fs::read(&path).unwrap(), bytes);
        fs::write(sibling(&path), b"bad").unwrap();
        assert!(restore(&path, &bytes, &mut loaded, None).is_err());
        assert_eq!(loaded.coins, 11);
        fs::remove_file(sibling(&path)).unwrap();
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
