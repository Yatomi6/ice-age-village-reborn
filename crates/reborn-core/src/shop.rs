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

/// 006aea64 puis 00621a90, seules les offres ordinaires déjà accessibles
/// au premier village sans habitant ni promotion. Voir research/104.
pub fn initial_animals<'a>(
    models: &'a [reborn_formats::tables::ElementDef],
    offers: &'a [reborn_formats::tables::ShopEntry],
    settings: &[reborn_formats::tables::IndexedFloat],
    level: u16,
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
    let rank = f32::from(level);
    if rank >= get(823)? || rank > get(817)? || rank > get(831)? || rank >= get(838)? {
        return None;
    }
    let ceiling = get(824)? as i32;
    let coins = get(834)?;
    let premium = get(841)?;
    let mut list = Vec::new();
    for offer in offers {
        let threshold = offer.category as i16;
        if i32::from(threshold) > ceiling
            || i32::from(threshold) > i32::from(level)
            || !matches!(offer.flags, 0 | 1)
        {
            continue;
        }
        let Some(m) = models.iter().find(|m| m.name == offer.name) else {
            continue;
        };
        if m.type_ != 0
            || m.flag143 != 0
            || m.b60 != 0
            || m.flags_a[2] != 0
            || m.flags_a[3] != 0
            || m.v138 & 6 != 6
            || !m.list_a.contains(&0)
        {
            continue;
        }
        if threshold == 0
            && m.flags_a[0] == 0
            && ((offer.flags == 0 && offer.price as f32 > coins)
                || (offer.flags == 1 && offer.field_48 as f32 >= premium))
        {
            continue;
        }
        list.push((m, offer));
    }
    list.sort_by_key(|(_, offer)| offer.tag as i32);
    Some(list)
}

#[cfg(test)]
mod tests {
    use super::*;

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
