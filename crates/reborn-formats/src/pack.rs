//! Packs de version `IceAgeVillage_*_ETC_<version>_NNN.amz` (CDN Gameloft).
//!
//! Un pack de version est un conteneur « AMZ » différent de `iav_data.amz` :
//! un index en tête (chaîne `version: <n>` puis la liste des noms et tailles)
//! suivi d'**entrées ZIP individuelles concaténées** — chacune est un petit ZIP
//! à une seule entrée dont le nom est celui du fichier (`21`, `22.split_0001`,
//! `sfx_allosaurus.mpc`, …).
//!
//! Comme `amz`, la lecture se fait par balayage des en-têtes locaux ZIP
//! (`PK\x03\x04`) : chaque entrée est décompressée avec `flate2`. L'entrée
//! `21` contient les tables `21_0xx.bin`, à décoder par `aurora` puis
//! `xor32` (voir [recherche 267](../../../research/267-animaux-2015.md)).
//!
//! Le contenu des packs est propriétaire : ces fonctions ne font que lire des
//! fichiers fournis par l'opérateur, hors dépôt.

use std::io::Read;

/// Signature d'un en-tête local ZIP.
const LOCAL_HEADER: &[u8; 4] = b"PK\x03\x04";

fn u16_le(b: &[u8]) -> u16 {
    u16::from_le_bytes([b[0], b[1]])
}

fn u32_le(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

/// Une entrée ZIP telle qu'elle apparaît dans le pack.
///
/// Le nom du paquet n'est pas validé ici : l'appelant compare avec les noms
/// qu'il attend (`21`, `22.split_0001`, …).
pub struct PackEntry {
    pub name: String,
    pub data: Vec<u8>,
}

/// Gonfle un flux DEFLATE brut, sans connaître sa taille finale.
///
/// Lit jusqu'à la fin du flux (`PK\x03\x04` suivant ou fin du tampon) ; une
/// archive stockée (méthode 0) est recopiée telle quelle sur `size` octets.
fn inflate(raw: &[u8], size: usize) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(size.min(1 << 26));
    let mut dec = flate2::read::DeflateDecoder::new(raw);
    dec.read_to_end(&mut out).ok()?;
    Some(out)
}

/// Liste les entrées ZIP repérables dans un pack de version.
///
/// Chaque en-tête local porte le nom du fichier, la méthode de compression et
/// les tailles. Les tailles des entrées écrites en flux (`compressed size == 0`
/// avec descripteur de données) sont inconnues ici : le flux est alors gonflé
/// depuis son début jusqu'à sa fin.
pub fn zip_entries(data: &[u8]) -> Vec<PackEntry> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while pos + 30 <= data.len() {
        let Some(rel) = data[pos..].windows(4).position(|w| w == LOCAL_HEADER) else {
            break;
        };
        let start = pos + rel;
        pos = start + 4;
        let method = u16_le(&data[start + 8..]);
        let compressed = u32_le(&data[start + 18..]) as usize;
        let size = u32_le(&data[start + 22..]) as usize;
        let name_len = u16_le(&data[start + 26..]) as usize;
        let extra_len = u16_le(&data[start + 28..]) as usize;
        let name_at = start + 30;
        if name_at + name_len > data.len() {
            continue;
        }
        // Nom de 1 à 64 caractères imprimables ; un en-tête qui n'en porte pas
        // est une fausse signature (octets de données).
        let raw = &data[name_at..name_at + name_len];
        if raw.is_empty()
            || raw.len() > 64
            || !raw
                .iter()
                .all(|c| c.is_ascii_graphic() || *c == b' ' || *c == b'/')
        {
            continue;
        }
        let name = String::from_utf8_lossy(raw).into_owned();
        let body = name_at + name_len + extra_len;
        if body > data.len() {
            continue;
        }
        let window = &data[body..(body + compressed.min(data.len() - body))];
        let data_out = match method {
            0 if compressed > 0 && body + size <= data.len() => data[body..body + size].to_vec(),
            8 => match inflate(
                if compressed > 0 {
                    window
                } else {
                    &data[body..]
                },
                size,
            ) {
                Some(out) => out,
                None => continue,
            },
            _ => continue,
        };
        out.push(PackEntry {
            name,
            data: data_out,
        });
    }
    out
}

/// Contenu d'une entrée nommée du pack (`21` pour les tables, …).
pub fn entry(data: &[u8], name: &str) -> Option<Vec<u8>> {
    zip_entries(data)
        .into_iter()
        .find(|e| e.name == name)
        .map(|e| e.data)
}

/// Tables `21_0xx` d'un pack de version, décodées (`aurora` + `xor32`).
///
/// Renvoie `(numéro, octets décodés)` dans l'ordre des entrées de l'archive
/// `21`. Les entrées vides (tables à zéro enregistrement) sont conservées.
pub fn tables(data: &[u8]) -> Option<Vec<(u16, Vec<u8>)>> {
    let archive = entry(data, "21")?;
    let entries = crate::aurora::extract_archive(&archive)?;
    Some(
        entries
            .into_iter()
            .enumerate()
            .map(|(i, e)| {
                let decoded = if i == 10 {
                    // `21_010` n'est pas chiffrée (liste de mots, recherche 06).
                    e.data
                } else {
                    crate::xor32::decode(&e.data)
                };
                (i as u16, decoded)
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stored_entry(name: &str, payload: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(LOCAL_HEADER);
        out.extend_from_slice(&20u16.to_le_bytes()); // version
        out.extend_from_slice(&0u16.to_le_bytes()); // flags
        out.extend_from_slice(&0u16.to_le_bytes()); // method: stored
        out.extend_from_slice(&0u32.to_le_bytes()); // time/date
        out.extend_from_slice(&0u32.to_le_bytes()); // crc
        out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        out.extend_from_slice(&(name.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(payload);
        out
    }

    #[test]
    fn lit_les_entrees_concatenees() {
        let mut pack = b"version: 101".to_vec();
        pack.extend_from_slice(&stored_entry("21", b"tables"));
        pack.extend_from_slice(&stored_entry("sfx_bird.mpc", b"son"));
        let entries = zip_entries(&pack);
        let names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["21", "sfx_bird.mpc"]);
        assert_eq!(entries[0].data, b"tables");
        assert_eq!(entry(&pack, "21").as_deref(), Some(b"tables".as_slice()));
        assert!(entry(&pack, "absent").is_none());
    }

    #[test]
    fn ignore_une_fausse_signature() {
        let mut pack = b"PK\x03\x04".to_vec();
        pack.extend_from_slice(&[0u8; 40]);
        assert!(zip_entries(&pack).is_empty());
    }

    #[test]
    fn tables_absent_sans_archive_21() {
        assert!(tables(b"version: 101").is_none());
    }
}
