//! Fusion des animaux d'événement du pack 2015 dans les tables du cache.
//!
//! Les 36 animaux `ani_*` de la liste serveur de 2015 (253 familles animales)
//! qui manquent à nos tables `21_001` (217 animaux, 3.6.9a) sont présents,
//! avec leur offre `21_002` (prix, monnaie `flags`, catégorie), dans le pack de
//! version `3.5.0i` / `3.5.2p` ([267](../../../research/267-animaux-2015.md)).
//! Cette fusion les ajoute au cache local, sans jamais écrire de donnée
//! propriétaire dans le dépôt : la source reste le pack fourni par
//! l'opérateur, le cache reste hors dépôt.
//!
//! La fusion est idempotente : seuls les `ani_*` absents du cache sont ajoutés
//! et une seconde exécution ne change rien.

use reborn_formats::table_roundtrip::{encode_elements, encode_shop_entries};
use reborn_formats::tables::{parse_elements, parse_shop_entries};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Résultat d'une fusion : noms ajoutés et total du modèle d'éléments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeReport {
    /// Animaux ajoutés à `21_001`, dans l'ordre du pack.
    pub animals: Vec<String>,
    /// Offres ajoutées à `21_002`.
    pub offers: Vec<String>,
    /// Nombre total d'enregistrements de `21_001` après fusion.
    pub elements: usize,
}

/// Fusionne les animaux `ani_*` du pack dans les tables du cache.
///
/// - `cache_001` / `cache_002` : tables `21_001` / `21_002` du cache (décodées).
/// - `pack_001` / `pack_002` : mêmes tables lues dans le pack de version.
///
/// Un animal sans offre `21_002` dans le pack n'est **pas** ajouté : sa carte
/// de boutique n'aurait ni prix ni monnaie, et aucune valeur n'est inventée.
pub fn merge(
    cache_001: &[u8],
    cache_002: &[u8],
    pack_001: &[u8],
    pack_002: &[u8],
) -> Result<(Vec<u8>, Vec<u8>, MergeReport)> {
    let mut elements = parse_elements(cache_001).ok_or("table 21_001 du cache illisible")?;
    let mut offers = parse_shop_entries(cache_002).ok_or("table 21_002 du cache illisible")?;
    let pack_elements = parse_elements(pack_001).ok_or("table 21_001 du pack illisible")?;
    let pack_offers = parse_shop_entries(pack_002).ok_or("table 21_002 du pack illisible")?;
    let known: Vec<String> = elements.iter().map(|e| e.name.clone()).collect();
    let mut report = MergeReport {
        animals: Vec::new(),
        offers: Vec::new(),
        elements: 0,
    };
    for element in pack_elements {
        if !element.name.starts_with("ani_") || known.contains(&element.name) {
            continue;
        }
        let Some(offer) = pack_offers.iter().find(|o| o.name == element.name).cloned() else {
            continue;
        };
        if !offers.iter().any(|o| o.name == offer.name) {
            report.offers.push(offer.name.clone());
            offers.push(offer);
        }
        report.animals.push(element.name.clone());
        elements.push(element);
    }
    report.elements = elements.len();
    let out_001 = encode_elements(&elements).ok_or("encodage de 21_001 impossible")?;
    let out_002 = encode_shop_entries(&offers).ok_or("encodage de 21_002 impossible")?;
    Ok((out_001, out_002, report))
}

#[cfg(test)]
mod tests {
    use super::*;
    use reborn_formats::tables::{ElementDef, ShopEntry};

    fn element(name: &str) -> ElementDef {
        ElementDef {
            name: name.to_owned(),
            type_: 0,
            subtype: 0,
            loc_key: format!("ElementName_{name}"),
            sprite_id: 8,
            anim: 8,
            v12c: 0,
            v12e: 0,
            v130: 8,
            v132: 8,
            v134: 65535,
            v136: 0,
            a0: String::new(),
            ints: [0; 8],
            width: 4,
            height: 4,
            v144: 0,
            v110: 0,
            flags_a: [0; 4],
            b64: 0,
            list_a: vec![0],
            flag142: 0,
            list_strings: Vec::new(),
            v108: 0,
            v10c: 0,
            b60: 0,
            holiday: String::new(),
            v138: 7,
            flag143: 0,
            v114: 0,
            v118: 0,
            extra: [0; 2],
            v128: 0,
        }
    }

    fn offer(name: &str, price: u32, flags: u8) -> ShopEntry {
        ShopEntry {
            tag: 0,
            name: name.to_owned(),
            price,
            flags,
            price2: price,
            category: 0,
            field_44: 1,
            id: 1,
            field_5c: 0,
            field_48: 0,
            field_4c: 0,
        }
    }

    fn tables(cache: &[&str], pack: &[&str]) -> (Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>) {
        let c1: Vec<ElementDef> = cache.iter().map(|n| element(n)).collect();
        let p1: Vec<ElementDef> = pack.iter().map(|n| element(n)).collect();
        let c2: Vec<ShopEntry> = cache.iter().map(|n| offer(n, 100, 0)).collect();
        let p2: Vec<ShopEntry> = pack.iter().map(|n| offer(n, 50, 1)).collect();
        (
            encode_elements(&c1).unwrap(),
            encode_shop_entries(&c2).unwrap(),
            encode_elements(&p1).unwrap(),
            encode_shop_entries(&p2).unwrap(),
        )
    }

    #[test]
    fn ajoute_les_animaux_absents_avec_leur_offre() {
        let (c1, c2, p1, p2) = tables(
            &["ani_sloth", "deco_sign"],
            &["ani_sloth", "ani_camel", "deco_up25calliope"],
        );
        let (m1, m2, report) = merge(&c1, &c2, &p1, &p2).unwrap();
        assert_eq!(report.animals, ["ani_camel"]);
        assert_eq!(report.offers, ["ani_camel"]);
        assert_eq!(report.elements, 3);
        let elements = parse_elements(&m1).unwrap();
        let names: Vec<&str> = elements.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["ani_sloth", "deco_sign", "ani_camel"]);
        let offers = parse_shop_entries(&m2).unwrap();
        let camel = offers.iter().find(|o| o.name == "ani_camel").unwrap();
        assert_eq!((camel.price, camel.flags, camel.category), (50, 1, 0));
    }

    #[test]
    fn ignore_un_animal_sans_offre() {
        let (c1, c2, p1, _p2) = tables(&["ani_sloth"], &["ani_camel"]);
        let other = encode_shop_entries(&[offer("deco_sign", 10, 0)]).unwrap();
        let (m1, _m2, report) = merge(&c1, &c2, &p1, &other).unwrap();
        assert!(report.animals.is_empty());
        assert_eq!(parse_elements(&m1).unwrap().len(), 1);
    }

    #[test]
    fn deux_fusions_ne_changent_rien() {
        let (c1, c2, p1, p2) = tables(&["ani_sloth"], &["ani_camel", "ani_zebra"]);
        let (m1, m2, first) = merge(&c1, &c2, &p1, &p2).unwrap();
        assert_eq!(first.animals.len(), 2);
        let (n1, n2, second) = merge(&m1, &m2, &p1, &p2).unwrap();
        assert!(second.animals.is_empty() && second.offers.is_empty());
        assert_eq!(n1, m1);
        assert_eq!(n2, m2);
    }

    #[test]
    fn refuse_une_table_illisible() {
        let (c1, c2, _p1, _p2) = tables(&["ani_sloth"], &["ani_camel"]);
        assert!(merge(&[0, 1, 2], &c2, &c1, &c1).is_err());
        assert!(merge(&c1, &[0, 1, 2], &c1, &c1).is_err());
    }
}
