//! Seul le nom du profil local est repris (research/243).
use reborn_core::progression::VillageName;
use reborn_formats::{save, xor32};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub(super) fn path() -> io::Result<PathBuf> {
    let map = std::env::var_os("REBORN_SAVE")
        .map(PathBuf::from)
        .or_else(|| std::env::home_dir().map(|home| home.join("iav-save/IceAgeMap")))
        .ok_or_else(|| io::Error::other("répertoire du profil absent"))?;
    Ok(map.with_file_name("IceAgePlayerVO"))
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "IceAgePlayerVO v38 illisible")
}

pub(super) fn load(path: &Path) -> io::Result<VillageName> {
    let data = xor32::decode(&std::fs::read(path)?);
    Ok(VillageName::from_profile(
        save::village_name(&data).ok_or_else(invalid)?,
    ))
}

pub(super) fn store(path: &Path, name: &VillageName) -> io::Result<()> {
    let data = xor32::decode(&std::fs::read(path)?);
    if !save::village_name(&data).ok_or_else(invalid)?.is_empty() {
        return Err(io::Error::other("nom déjà enregistré dans le profil"));
    }
    let Some(text) = name.stored() else {
        return Ok(());
    };
    let updated = save::patch_village_name(&data, text).ok_or_else(invalid)?;
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut file = std::fs::File::create_new(&temp)?;
    let result = (|| {
        file.set_permissions(std::fs::metadata(path)?.permissions())?;
        file.write_all(&xor32::encode(&updated))?;
        file.sync_all()?;
        std::fs::rename(&temp, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(temp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn village_name_survives_reload_without_changing_other_fields() {
        let dir = std::env::temp_dir().join(format!("reborn-name-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("IceAgePlayerVO");
        assert!(load(&path).is_err());
        let mut data = vec![38, 0, 1, 0, b'x'];
        data.extend([0; 33]);
        data.extend(b"\x06\0Player");
        data.extend([0; 16]);
        let start = data.len();
        data.extend([0, 0]);
        data.extend([0x42; 32]);
        let original = xor32::encode(&data);
        std::fs::write(&path, &original).unwrap();
        assert_eq!(load(&path).unwrap().stored(), None);
        store(&path, &VillageName::default()).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), original);
        let mut name = VillageName::default();
        let typed = "Étoile";
        name.validate(typed, "default");
        store(&path, &name).unwrap();
        assert_eq!(load(&path).unwrap(), name);
        let updated = xor32::decode(&std::fs::read(&path).unwrap());
        assert_eq!(&updated[..start], &data[..start]);
        let tail = start + 2 + typed.len();
        assert_eq!(&updated[tail..tail + 32], &data[start + 2..]);
        assert!(updated[tail + 32..].iter().all(|&b| b == 0));
        assert!(store(&path, &VillageName::default()).is_err());
        for corrupt in [&data[..32], &data[..data.len() - 1], &[0; 96]] {
            let bytes = xor32::encode(corrupt);
            std::fs::write(&path, &bytes).unwrap();
            assert!(store(&path, &name).is_err());
            assert_eq!(std::fs::read(&path).unwrap(), bytes);
        }
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
