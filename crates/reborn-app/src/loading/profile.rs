//! Seul le nom du profil local est repris (research/243).
use reborn_core::{collections::World, progression::VillageName};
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

/// Carte séparée par monde (`IceAgeMap` / `IceAgeDinoMap`, FUN_004bb05c).
fn map_path_for_world(profile: &Path, world: World) -> PathBuf {
    let name = match world {
        World::Ice => "IceAgeMap",
        World::Dino => "IceAgeDinoMap",
    };
    profile.with_file_name(name)
}

/// Parcelles ouvertes de la carte locale : objets `land_lock` dont le premier
/// mot i16 vaut 1 (`word_0`, research/142). Lecture seule, vide si absente.
pub(super) fn load_plots_for_world(profile: &Path, world: World) -> Vec<(i32, i32)> {
    read_plots(map_path_for_world(profile, world))
}

fn read_plots(path: PathBuf) -> Vec<(i32, i32)> {
    let Ok(bytes) = std::fs::read(path) else {
        return Vec::new();
    };
    let Some(save) = save::SaveFile::decode(&bytes) else {
        return Vec::new();
    };
    save.objects
        .iter()
        .filter(|o| o.name == "land_lock" && i16::from_le_bytes([o.raw[0], o.raw[1]]) != 0)
        .map(|o| (i32::from(o.x), i32::from(o.y)))
        .collect()
}

/// Marque une parcelle comme ouverte dans la carte locale. L'entrée
/// `land_lock` de la parcelle passe à 1, sinon elle est ajoutée en recopiant
/// les 18 octets d'état d'une entrée `land_lock` de la carte : aucune valeur
/// inventée. Refuse la carte absente ou sans modèle `land_lock`.
pub(super) fn store_plot_for_world(
    profile: &Path,
    world: World,
    plot: (i32, i32),
) -> io::Result<()> {
    store_plot_at(map_path_for_world(profile, world), plot)
}

fn store_plot_at(path: PathBuf, plot: (i32, i32)) -> io::Result<()> {
    let bytes = std::fs::read(&path)?;
    let mut save = save::SaveFile::decode(&bytes).ok_or_else(invalid)?;
    let open = |raw: &mut [u8; 18]| raw[0..2].copy_from_slice(&1i16.to_le_bytes());
    if let Some(object) = save
        .objects
        .iter_mut()
        .find(|o| o.name == "land_lock" && (i32::from(o.x), i32::from(o.y)) == plot)
    {
        open(&mut object.raw);
    } else {
        let mut raw = save
            .objects
            .iter()
            .find(|o| o.name == "land_lock")
            .map(|o| o.raw)
            .ok_or_else(|| io::Error::other("modèle land_lock absent de la carte"))?;
        open(&mut raw);
        save.objects.push(save::SaveObject {
            name: "land_lock".into(),
            x: plot.0 as i16,
            y: plot.1 as i16,
            raw,
        });
    }
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut file = std::fs::File::create_new(&temp)?;
    let result = (|| {
        file.set_permissions(std::fs::metadata(&path)?.permissions())?;
        file.write_all(&xor32::encode(&save.encode()))?;
        file.sync_all()?;
        std::fs::rename(&temp, &path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(temp);
    }
    result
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

    fn land_lock(x: i16, y: i16, state: i16) -> save::SaveObject {
        let mut raw = [0u8; 18];
        raw[0..2].copy_from_slice(&state.to_le_bytes());
        raw[4] = 7;
        save::SaveObject {
            name: "land_lock".into(),
            x,
            y,
            raw,
        }
    }

    #[test]
    fn territory_plots_are_read_and_written_in_the_original_map() {
        let dir = std::env::temp_dir().join(format!("reborn-plots-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir(&dir).unwrap();
        let profile = dir.join("IceAgePlayerVO");
        assert!(load_plots_for_world(&profile, World::Ice).is_empty());
        assert!(store_plot_for_world(&profile, World::Ice, (14, 0)).is_err());
        let map = save::SaveFile {
            header: vec![0u8; save::HEADER_LEN],
            objects: vec![
                land_lock(0, 0, 1),
                land_lock(7, 0, 1),
                land_lock(14, 0, 0),
            ],
        };
        std::fs::write(
            map_path_for_world(&profile, World::Ice),
            map.encode_encrypted(),
        )
        .unwrap();
        assert_eq!(
            load_plots_for_world(&profile, World::Ice),
            vec![(0, 0), (7, 0)]
        );
        // Parcelle déjà listée : son état passe à 1.
        store_plot_for_world(&profile, World::Ice, (14, 0)).unwrap();
        assert_eq!(
            load_plots_for_world(&profile, World::Ice),
            vec![(0, 0), (7, 0), (14, 0)]
        );
        // Parcelle absente : ajout d'une entrée recopiée du modèle.
        store_plot_for_world(&profile, World::Ice, (0, 14)).unwrap();
        assert_eq!(
            load_plots_for_world(&profile, World::Ice),
            vec![(0, 0), (7, 0), (14, 0), (0, 14)]
        );
        let stored = save::SaveFile::decode(
            &std::fs::read(map_path_for_world(&profile, World::Ice)).unwrap(),
        )
        .unwrap();
        let added = stored
            .objects
            .iter()
            .find(|o| o.name == "land_lock" && (o.x, o.y) == (0, 14))
            .unwrap();
        assert_eq!(&added.raw[2..], &land_lock(0, 0, 1).raw[2..]);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn territory_plots_are_kept_in_the_selected_world_map() {
        let dir = std::env::temp_dir().join(format!("reborn-world-plots-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir(&dir).unwrap();
        let profile = dir.join("IceAgePlayerVO");
        let ice = save::SaveFile {
            header: vec![0u8; save::HEADER_LEN],
            objects: vec![land_lock(0, 0, 1), land_lock(7, 0, 0)],
        };
        let dino = save::SaveFile {
            header: vec![0u8; save::HEADER_LEN],
            objects: vec![land_lock(0, 0, 1), land_lock(0, 7, 0)],
        };
        std::fs::write(
            map_path_for_world(&profile, World::Ice),
            ice.encode_encrypted(),
        )
        .unwrap();
        std::fs::write(
            map_path_for_world(&profile, World::Dino),
            dino.encode_encrypted(),
        )
        .unwrap();
        let original_ice = std::fs::read(map_path_for_world(&profile, World::Ice)).unwrap();

        assert_eq!(load_plots_for_world(&profile, World::Ice), vec![(0, 0)]);
        assert_eq!(load_plots_for_world(&profile, World::Dino), vec![(0, 0)]);
        store_plot_for_world(&profile, World::Dino, (0, 7)).unwrap();
        assert_eq!(
            load_plots_for_world(&profile, World::Dino),
            vec![(0, 0), (0, 7)]
        );
        assert_eq!(
            std::fs::read(map_path_for_world(&profile, World::Ice)).unwrap(),
            original_ice
        );

        std::fs::remove_dir_all(dir).unwrap();
    }
}
