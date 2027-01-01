//! P19 — liste active des catégories de la boutique.
//!
//! Provenance (ARM64, base d'image `0x100000`) :
//! - `FUN_004cff30` construit la liste `UI+0x10b0` des catégories affichables.
//!   Chaque entrée est un couple `(index visuel, identifiant de catégorie)` :
//!   d'abord le repère `-1`, puis la catégorie `8` (Nouveautés) seulement si la
//!   liste d'offres `UI+0xff0..+0xff8` n'est pas vide, puis `0`, `1`, `2`, `10`
//!   et `7` dans cet ordre (cas 1 à 6 du `switch`).
//! - `FUN_0049437c` (table de saut `016587c0`, documentée dans
//!   `research/92-boutique.md`) associe à chaque catégorie son index visuel
//!   `UI+0x11f20` et sa frame de sélection `UI+0x9bc..` :
//!   0→3/0x22, 1→4/0x23, 2→0/0x24, 7→1/0x25, 8→2/0x21, 10→5/0x26.
//! - L'index visuel est l'indice de la clé `.LANG` dans le catalogue
//!   (`22.pak_xxx`) : les neuf premières clés sont, dans l'ordre,
//!   `Mainstore_category_decoration` (0), `_special` (1), `_new` (2),
//!   `_animals` (3), `_fun` (4), `_social` (5), `_habitat` (6), `_holiday` (7)
//!   et `_vip` (8). L'indice 3 est confirmé par `research/92-boutique.md`
//!   (`Mainstore_category_animals`).
//!
//! Les cinq catégories retenues pour le tutoriel, offres présentes, sont donc
//! Nouveautés, Animaux, Attractions, Décorations, Amis et Spécial, dans cet
//! ordre. Aucune valeur n'est déduite d'une capture ou d'un portefeuille modifié.

use crate::collections::World;

/// Entrée de la liste active `UI+0x10b0` : `(index visuel, catégorie)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShopCategory {
    /// Identifiant de catégorie (`l'entrée +4` de la liste native).
    pub id: i32,
    /// Index visuel (`UI+0x11f20`), utilisé pour la clé `.LANG` et la frame.
    pub key_index: i32,
    /// Frame de sélection écrite par `FUN_0049437c` (`uVar7`).
    pub frame: u16,
    /// Clé `.LANG` correspondant à `key_index`.
    pub label_key: &'static str,
}

/// Clés `.LANG` dans l'ordre du catalogue (indices 0 à 8).
const CATEGORY_KEYS: [&str; 9] = [
    "Mainstore_category_decoration",
    "Mainstore_category_special",
    "Mainstore_category_new",
    "Mainstore_category_animals",
    "Mainstore_category_fun",
    "Mainstore_category_social",
    "Mainstore_category_habitat",
    "Mainstore_category_holiday",
    "Mainstore_category_vip",
];

/// Index visuel et frame de sélection pour chaque catégorie connue
/// (`FUN_0049437c`, table de saut `016587c0`).
fn visual(id: i32) -> Option<(i32, u16)> {
    match id {
        0 => Some((3, 0x22)),
        1 => Some((4, 0x23)),
        2 => Some((0, 0x24)),
        7 => Some((1, 0x25)),
        8 => Some((2, 0x21)),
        10 => Some((5, 0x26)),
        11 => Some((6, 0x22)),
        12 => Some((7, 0x21)),
        _ => None,
    }
}

/// Catégorie complète à partir de son identifiant.
fn category(id: i32) -> Option<ShopCategory> {
    let (key_index, frame) = visual(id)?;
    let label_key = *CATEGORY_KEYS.get(usize::try_from(key_index).ok()?)?;
    Some(ShopCategory {
        id,
        key_index,
        frame,
        label_key,
    })
}

/// Liste active des catégories de P19 (`FUN_004cff30`), sans le repère `-1`.
///
/// `has_offers` reflète `UI+0xff0..+0xff8` non vide : la catégorie `8`
/// (Nouveautés) n'est ajoutée qu'alors. L'ordre `0, 1, 2, 10, 7` est celui des
/// cas 2 à 6 du `switch` natif.
pub fn active_categories(has_offers: bool) -> Vec<ShopCategory> {
    let mut ids = Vec::with_capacity(6);
    if has_offers {
        ids.push(8);
    }
    ids.extend([0, 1, 2, 10, 7]);
    ids.into_iter().filter_map(category).collect()
}

/// Liste active du tutoriel : l'offre du paresseux remplit `UI+0xff0`, donc la
/// catégorie `8` (Nouveautés) est présente.
pub fn tutorial_categories() -> Vec<ShopCategory> {
    active_categories(true)
}

/// 00621a90 et 006aea64, monde initial hors événements. Les seuils de
/// niveau restent dans la liste jusqu'au plafond de 006ae7b0 (research/259).
pub fn market_catalog<'a>(
    models: &'a [reborn_formats::tables::ElementDef],
    offers: &'a [reborn_formats::tables::ShopEntry],
    settings: &[reborn_formats::tables::IndexedFloat],
    level: u16,
    section: i32,
    allow_model: &dyn Fn(&str) -> bool,
) -> Option<
    Vec<(
        &'a reborn_formats::tables::ElementDef,
        &'a reborn_formats::tables::ShopEntry,
    )>,
> {
    market_catalog_for_world(
        models,
        offers,
        settings,
        level,
        section,
        World::Ice,
        allow_model,
    )
}

/// `00621a90` catalogue filtré par le drapeau monde `list_a` de `21_001` /
/// `21_002` : 0 pour la glace, 1 pour Dino World.
pub fn market_catalog_for_world<'a>(
    models: &'a [reborn_formats::tables::ElementDef],
    offers: &'a [reborn_formats::tables::ShopEntry],
    settings: &[reborn_formats::tables::IndexedFloat],
    level: u16,
    section: i32,
    world: World,
    allow_model: &dyn Fn(&str) -> bool,
) -> Option<
    Vec<(
        &'a reborn_formats::tables::ElementDef,
        &'a reborn_formats::tables::ShopEntry,
    )>,
> {
    let get = |id| {
        settings
            .iter()
            .find(|s| s.index == id)
            .map(|s| s.value)
            .filter(|v| v.is_finite())
    };
    let world_flag = match world {
        World::Ice => 0,
        World::Dino => 1,
    };
    let rank = f32::from(level);
    let limited = rank < get(823)?;
    let mut ceiling = None;
    if limited {
        let mut band = 0;
        while band < 6 && rank > get(817 + band)? {
            band += 1;
        }
        ceiling = Some(get(824 + band)? as i32);
    }
    let coins = if !limited {
        None
    } else if rank <= get(831)? {
        Some(get(834)?)
    } else if rank <= get(832)? {
        Some(get(835)?)
    } else {
        None
    };
    let premium = if !limited {
        None
    } else if rank < get(838)? {
        Some(get(841)?)
    } else if rank < get(839)? {
        Some(get(842)?)
    } else {
        None
    };
    let mut list = Vec::new();
    for offer in offers {
        let threshold = offer.category as i16;
        // 00621a90 cas 10 (Amis) garde `+0x6c == 3`, la branche par défaut
        // écarte `+0x6c == 3` et ne garde que 0 et 1 (research/104, 259).
        let currency_kept = match offer.flags {
            0 | 1 => true,
            3 => section == 10,
            _ => false,
        };
        if ceiling.is_some_and(|c| i32::from(threshold) > c) || !currency_kept {
            continue;
        }
        let Some(m) = models.iter().find(|m| m.name == offer.name) else {
            continue;
        };
        let visible = match section {
            0 | 2 => i32::from(m.type_) == section,
            1 => m.type_ == 1 && m.subtype == 0,
            7 => m.type_ == 3 && m.subtype != 10,
            8 => m.type_ <= 3 && offer.flags == 0 && i32::from(threshold) <= i32::from(level),
            // 00621a90 cas 10 : 006aea64 sans filtre, puis seules les offres
            // dont le drapeau `+0x6c` vaut 3 sont conservées.
            10 => offer.flags == 3,
            _ => false,
        };
        if !visible
            || !allow_model(&m.name)
            || m.flag143 != 0
            || m.b60 != 0
            || m.flags_a[2] != 0
            || m.flags_a[3] != 0
            || m.v138 & 6 != 6
            || !m.list_a.contains(&world_flag)
        {
            continue;
        }
        if threshold == 0
            && m.flags_a[0] == 0
            && ((offer.flags == 0 && coins.is_some_and(|c| offer.price as f32 > c))
                || (offer.flags == 1 && premium.is_some_and(|c| offer.field_48 as f32 >= c)))
        {
            continue;
        }
        list.push((m, offer));
    }
    list.sort_by_key(|(_, offer)| {
        (
            i32::from(offer.category as i16) > i32::from(level),
            offer.tag as i32,
        )
    });
    Some(list)
}

/// 006aea64 puis 00621a90, seules les offres ordinaires déjà accessibles
/// au premier village sans habitant ni promotion. Voir research/104.
pub fn initial_animals<'a>(
    models: &'a [reborn_formats::tables::ElementDef],
    offers: &'a [reborn_formats::tables::ShopEntry],
    settings: &[reborn_formats::tables::IndexedFloat],
    level: u16,
    allow_model: &dyn Fn(&str) -> bool,
) -> Option<
    Vec<(
        &'a reborn_formats::tables::ElementDef,
        &'a reborn_formats::tables::ShopEntry,
    )>,
> {
    initial_animals_for_world(models, offers, settings, level, World::Ice, allow_model)
}

/// Animaux accessibles du catalogue pour le monde demandé.
pub fn initial_animals_for_world<'a>(
    models: &'a [reborn_formats::tables::ElementDef],
    offers: &'a [reborn_formats::tables::ShopEntry],
    settings: &[reborn_formats::tables::IndexedFloat],
    level: u16,
    world: World,
    allow_model: &dyn Fn(&str) -> bool,
) -> Option<
    Vec<(
        &'a reborn_formats::tables::ElementDef,
        &'a reborn_formats::tables::ShopEntry,
    )>,
> {
    Some(
        market_catalog_for_world(models, offers, settings, level, 0, world, allow_model)?
            .into_iter()
            .take_while(|(_, o)| i32::from(o.category as i16) <= i32::from(level))
            .collect(),
    )
}

/// Compteur `(unlocked, total)` de la fiche 175 de P19 (`00621a90` + `006ae098`).
///
/// - `UI+0x1120` = nombre total d'entrées dans la liste filtrée `UI+0xff0..+0xff8`
///   (jusqu'au plafond `settings[824]`).
/// - `UI+0x1128` = nombre d'entrées pour lesquelles `006ae098` renvoie faux
///   (ici `offer.category as i16 > level as i16` sur le profil neuf sans
///   déblocage anticipé ni drapeau `0xa37`).
/// - `unlocked = total - locked`.
///
/// Voir `research/124-boutique-compteur.md`.
pub fn animal_unlock_counts(
    models: &[reborn_formats::tables::ElementDef],
    offers: &[reborn_formats::tables::ShopEntry],
    settings: &[reborn_formats::tables::IndexedFloat],
    level: u16,
    section: i32,
    allow_model: &dyn Fn(&str) -> bool,
) -> Option<(usize, usize)> {
    // 00621a90 calcule le compteur juste après la liste de la section active.
    let list = market_catalog(models, offers, settings, level, section, allow_model)?;
    let total = list.len();
    let locked = list
        .iter()
        .filter(|(_, offer)| i32::from(offer.category as i16) > i32::from(level))
        .count();
    Some((total - locked, total))
}

/// Case du portefeuille affichée par P19 pour une monnaie `+0x6c` de `21_002`.
///
/// Provenance : fiches 150, 151 et 152 de `19_019` ; `005a195c` lit le slot `0`,
/// `005a19f4` le slot `1` et `005a1c40` appelle `00808580(3)` (research/98).
/// `008087d0` refuse une monnaie au-delà de `10`.
pub fn displayed_balance_index(flags: u8) -> Option<usize> {
    match flags {
        0 => Some(0),
        1 => Some(1),
        3 => Some(2),
        _ => None,
    }
}

/// `008087d0` : le solde du slot de la monnaie de l'offre couvre le prix.
///
/// `param_3` vaut `-prix` dans `004dcfd0` et la fonction renvoie vrai quand
/// `solde + param_3 >= 0`, soit `solde >= prix`.
pub fn can_afford(balances: &[i64; 3], flags: u8, price: i64) -> Option<bool> {
    let index = displayed_balance_index(flags)?;
    Some(balances[index] >= price)
}

/// Format du compteur de la fiche 175 de P19 (`0x005a141c` → `0x004c2cd0`).
///
/// Chaîne native `0x15603d8` : `"%u/%u %s"` avec la clé `.LANG`
/// `MarketUnlocked` (`0x15603e1`).
pub fn format_unlocked_counter(unlocked: usize, total: usize, label: &str) -> String {
    format!("{unlocked}/{total} {label}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use reborn_formats::tables::{ElementDef, IndexedFloat, ShopEntry};

    fn test_settings() -> Vec<IndexedFloat> {
        vec![
            IndexedFloat {
                index: 817,
                value: 10.0,
            },
            IndexedFloat {
                index: 823,
                value: 10.0,
            },
            IndexedFloat {
                index: 824,
                value: 5.0,
            },
            IndexedFloat {
                index: 831,
                value: 10.0,
            },
            IndexedFloat {
                index: 834,
                value: 5000.0,
            },
            IndexedFloat {
                index: 838,
                value: 10.0,
            },
            IndexedFloat {
                index: 841,
                value: 50.0,
            },
        ]
    }

    fn test_model(name: &str) -> ElementDef {
        ElementDef {
            name: name.to_owned(),
            type_: 0,
            subtype: 0,
            loc_key: name.to_owned(),
            sprite_id: 0,
            anim: 0,
            v12c: 0,
            v12e: 0,
            v130: 0,
            v132: 0,
            v134: 0,
            v136: 0,
            a0: String::new(),
            ints: [0; 8],
            width: 0,
            height: 0,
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
            v138: 6,
            flag143: 0,
            v114: 0,
            v118: 0,
            extra: [0; 2],
            v128: 0,
        }
    }

    fn test_offer(name: &str, level_req: u16, tag: u32) -> ShopEntry {
        ShopEntry {
            tag,
            name: name.to_owned(),
            price: 100,
            flags: 0,
            price2: 0,
            category: level_req,
            field_44: 0,
            id: 0,
            field_5c: 0,
            field_48: 0,
            field_4c: 0,
        }
    }

    #[test]
    fn unlock_counts_split_unlocked_and_locked_up_to_ceiling() {
        let settings = test_settings();
        let models = vec![
            test_model("a"),
            test_model("b"),
            test_model("c"),
            test_model("d"),
        ];
        let offers = vec![
            test_offer("a", 0, 1), // unlocked at level 1
            test_offer("b", 1, 2), // unlocked at level 1
            test_offer("c", 3, 3), // locked at level 1, <= ceiling 5
            test_offer("d", 6, 4), // above ceiling 5 -> excluded
        ];
        assert_eq!(
            animal_unlock_counts(&models, &offers, &settings, 1, 0, &|_| true),
            Some((2, 3))
        );
        assert_eq!(format_unlocked_counter(2, 3, "Unlocked"), "2/3 Unlocked");
    }

    #[test]
    fn initial_animal_catalog_is_filtered_by_world_list_a() {
        let settings = test_settings();
        let mut ice = test_model("ice_only");
        ice.list_a = vec![0];
        let mut dino = test_model("dino_only");
        dino.list_a = vec![1];
        let models = vec![ice, dino];
        let offers = vec![test_offer("ice_only", 0, 1), test_offer("dino_only", 0, 2)];
        let allow = |_: &str| true;

        let ice_catalog =
            initial_animals_for_world(&models, &offers, &settings, 1, World::Ice, &allow).unwrap();
        let dino_catalog =
            initial_animals_for_world(&models, &offers, &settings, 1, World::Dino, &allow).unwrap();

        assert_eq!(
            ice_catalog
                .iter()
                .map(|(model, _)| model.name.as_str())
                .collect::<Vec<_>>(),
            vec!["ice_only"]
        );
        assert_eq!(
            dino_catalog
                .iter()
                .map(|(model, _)| model.name.as_str())
                .collect::<Vec<_>>(),
            vec!["dino_only"]
        );
    }

    #[test]
    fn un_element_de_collection_reste_masque_tant_qu_il_n_est_pas_debloque() {
        let mut models = [test_model("a"), test_model("b")];
        models[0].type_ = 0;
        models[1].type_ = 0;
        let offers = [test_offer("a", 0, 1), test_offer("b", 0, 2)];
        let settings = test_settings();
        let locked = |n: &str| n != "b";
        let list = market_catalog(&models, &offers, &settings, 1, 0, &locked).unwrap();
        assert_eq!(
            list.iter().map(|(m, _)| m.name.as_str()).collect::<Vec<_>>(),
            ["a"]
        );
        let list = market_catalog(&models, &offers, &settings, 1, 0, &|_| true).unwrap();
        assert_eq!(
            list.iter().map(|(m, _)| m.name.as_str()).collect::<Vec<_>>(),
            ["a", "b"]
        );
    }

    #[test]
    fn le_marche_separe_les_types_et_conserve_les_verrous() {
        let mut models = [
            test_model("a"),
            test_model("b"),
            test_model("c"),
            test_model("d"),
        ];
        models[0].type_ = 1;
        models[1].type_ = 1;
        models[2].type_ = 2;
        models[3].type_ = 3;
        let offers = [
            test_offer("a", 4, 1),
            test_offer("b", 2, 3),
            test_offer("c", 1, 2),
            test_offer("d", 5, 0),
        ];
        let names = |section, level| {
            market_catalog(&models, &offers, &test_settings(), level, section, &|_| true)
                .unwrap()
                .into_iter()
                .map(|(m, _)| m.name.as_str())
                .collect::<Vec<_>>()
        };
        assert_eq!(names(1, 2), ["b", "a"]);
        assert_eq!(names(1, 4), ["a", "b"]);
        assert_eq!(names(2, 2), ["c"]);
        assert_eq!(names(7, 2), ["d"]);
        assert!(names(10, 2).is_empty());
    }

    #[test]
    fn l_onglet_amis_garde_la_monnaie_3_et_eux_seuls() {
        let mut models = [test_model("a"), test_model("b"), test_model("c")];
        models[0].type_ = 0;
        models[1].type_ = 2;
        models[1].subtype = 1;
        models[2].type_ = 3;
        let mut offers = [
            test_offer("a", 0, 1),
            test_offer("b", 0, 2),
            test_offer("c", 0, 3),
        ];
        offers[0].flags = 3;
        offers[1].flags = 3;
        offers[2].flags = 0;
        let names = |section| {
            market_catalog(&models, &offers, &test_settings(), 1, section, &|_| true)
                .unwrap()
                .into_iter()
                .map(|(m, _)| m.name.as_str())
                .collect::<Vec<_>>()
        };
        assert_eq!(names(10), ["a", "b"]);
        assert!(names(0).is_empty());
        assert_eq!(names(7), ["c"]);
    }

    #[test]
    fn l_onglet_special_ecarte_le_sous_type_dix() {
        // 006aea64 branche `param_3 == 3` : `*(short*)(+0x32) == 10` est écarté.
        let mut models = [test_model("a"), test_model("b")];
        models[0].type_ = 3;
        models[0].subtype = 4;
        models[1].type_ = 3;
        models[1].subtype = 10;
        let offers = [test_offer("a", 0, 1), test_offer("b", 0, 2)];
        let list = market_catalog(&models, &offers, &test_settings(), 1, 7, &|_| true).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].0.name, "a");
    }

    #[test]
    fn le_solde_est_lu_dans_la_case_de_sa_monnaie() {
        let balances = [5000, 20, 0];
        assert_eq!(can_afford(&balances, 0, 5000), Some(true));
        assert_eq!(can_afford(&balances, 0, 5001), Some(false));
        assert_eq!(can_afford(&balances, 1, 20), Some(true));
        assert_eq!(can_afford(&balances, 1, 21), Some(false));
        // La case affichée par la fiche 152 est le slot 3 : solde nul.
        assert_eq!(displayed_balance_index(3), Some(2));
        assert_eq!(can_afford(&balances, 3, 1000), Some(false));
        assert_eq!(can_afford(&balances, 0, 0), Some(true));
        assert_eq!(can_afford(&balances, 2, 1), None);
        assert_eq!(can_afford(&balances, 5, 1), None);
    }

    #[test]
    fn active_list_follows_native_switch_order() {
        let with = active_categories(true);
        assert_eq!(
            with.iter().map(|c| c.id).collect::<Vec<_>>(),
            vec![8, 0, 1, 2, 10, 7]
        );
        let without = active_categories(false);
        assert_eq!(
            without.iter().map(|c| c.id).collect::<Vec<_>>(),
            vec![0, 1, 2, 10, 7]
        );
    }

    #[test]
    fn labels_and_selection_frames_match_the_catalogue() {
        let list = tutorial_categories();
        let labels: Vec<_> = list.iter().map(|c| c.label_key).collect();
        assert_eq!(
            labels,
            vec![
                "Mainstore_category_new",
                "Mainstore_category_animals",
                "Mainstore_category_fun",
                "Mainstore_category_decoration",
                "Mainstore_category_social",
                "Mainstore_category_special",
            ]
        );
        assert_eq!(list[0].key_index, 2);
        assert_eq!(list[1].key_index, 3);
        assert_eq!(list[1].frame, 0x22);
        assert_eq!(list[2].frame, 0x23);
        assert_eq!(list[3].frame, 0x24);
        assert_eq!(list[4].frame, 0x26);
        assert_eq!(list[5].frame, 0x25);
    }
}
