//! Marcheurs du village, circuit QuestNPC. Sources : research/106-v1-marcheurs.md.
//!
//! Décodés ici : création des acteurs (006cc45c), affectation des sprites
//! (005328a4), recherche de case (0065d37c, masque 0x801) et index
//! d'animation (0071b45c). La mise à jour qui fait avancer les marcheurs
//! (slot +0x10 de la table 01934c40, 0071ee64) est absente du dump : elle
//! reste une inconnue déclarée, aucun mouvement n'est inventé.

use reborn_core::village::{villager_key, Grid, Rect};
use reborn_formats::tables::ElementDef;
use reborn_formats::village::Village;

/// 006cc45c : trois acteurs quand g_preferSDFolder est nul.
pub(super) const ACTORS: usize = 3;
/// 006cc798 : masque littéral transmis à 0065d37c.
pub(super) const SEARCH_MASK: u32 = 0x801;
/// 0073b304 : champ +0x284 de l'acteur.
const PRIORITY: i32 = 3;
/// 0071c050 pose l'échelle entière du sprite par 008565e4 : zoom × 0,75.
/// 006e21f8 écrit 2,0 (0x40000000) dans +0x254 de la feuille /46 pour les
/// indices 3 à 7, mais ce champ n'est lu que par 00878b830/00878b868 (taille
/// des frames) et par 00856608, jamais par le dessin du marcheur.
pub(super) const SCALE: f32 = 0.75;
/// Facteur +0x254 réellement appliqué à la feuille du marcheur.
pub(super) const SHEET_FACTOR: f32 = 1.;
/// 0048c754 et 0065bdbc, même grille que le placement de l'habitat.
const SIDE: i32 = 98;

/// 005328a4 : indice dans le groupe /46 par acteur, et activation sans quête
/// (+0x354 pour les cas 0 et 1, le cas 2 sort sans le poser).
const SLOTS: [(u16, bool); ACTORS] = [(5, true), (3, true), (4, false)];
/// 006cc798 : origines de recherche par acteur, acteur +0x340.
const ORIGINS: [[i32; 2]; ACTORS] = [[10, 7], [4, 13], [7, 9]];

pub(super) struct Walker {
    /// Indice /46, qui est aussi l'identifiant de sprite du chargeur.
    pub(super) slot: u16,
    pub(super) world: [f32; 2],
    pub(super) animation: usize,
    pub(super) key: i32,
}

/// 0065d37c : première case de la grille portant le masque, en spirale depuis
/// l'origine. La case d'origine est renvoyée telle quelle si elle porte déjà
/// le masque. Un indice dans la grille vaut x + largeur × y.
///
/// La spirale suit les quatre directions 1, 0, 3, 2 avec deux longueurs de
/// branche qui augmentent chacune après sa paire de branches.
pub(super) fn search(
    cells: &[u32],
    width: i32,
    height: i32,
    start: [i32; 2],
    mask: u32,
) -> Option<[i32; 2]> {
    if width <= 0
        || height <= 0
        || u64::from(width as u32) * u64::from(height as u32) != cells.len() as u64
    {
        return None;
    }
    let mut x = start[0];
    let mut y = start[1];
    if x < 0 || y < 0 || x >= width || y >= height {
        return None;
    }
    let cell = |x: i32, y: i32| cells[(x + width * y) as usize];
    if cell(x, y) & mask != 0 {
        return Some([x, y]);
    }
    let mut step = 0_i32;
    let mut horizontal = 1_i32;
    let mut vertical = 1_i32;
    let mut direction = 1_u8;
    loop {
        match direction {
            1 => x += 1,
            2 => y -= 1,
            3 => x -= 1,
            _ => y += 1,
        }
        if x < 0 || y < 0 || x >= width || y >= height {
            return None;
        }
        if cell(x, y) & mask != 0 {
            return Some([x, y]);
        }
        step += 1;
        let (length, next, flat) = match direction {
            1 => (horizontal, 0, true),
            3 => (horizontal, 2, true),
            0 => (vertical, 3, false),
            _ => (vertical, 1, false),
        };
        if step < length {
            continue;
        }
        // La branche parcourue augmente sa longueur avant de passer à la
        // suivante ; le compteur de pas repart de zéro.
        direction = next;
        step = 0;
        if flat {
            horizontal += 1;
        } else {
            vertical += 1;
        }
    }
}

/// 0071b45c : index d'animation pour une direction, variante en +0x2f0.
/// Renvoie aussi la direction retenue, qui devient le champ +0x2b8.
pub(super) fn animation(direction: u32, previous: u32, variant: i32) -> Option<i32> {
    let base = match direction {
        0 => match previous {
            3 => 6,
            2 => 5,
            1 => 8,
            _ => 7,
        },
        1 => 3,
        2 => 0,
        3 => 1,
        4 => 2,
        _ => return None,
    };
    Some(base + variant * 9)
}

// 00665054, 0073b570, table 01665c40 : même table que la copie privée de
// reborn_core::tutorial, non exportable ici.
fn collision(model: &ElementDef) -> Option<u32> {
    match (model.type_, model.subtype) {
        (2, 2) => Some(0x802),
        (2, _) => Some(
            [0x46, 0x44, 2, 6, 0x46, 0x46, 0x46, 0x200]
                .get(usize::from(model.v144))
                .copied()
                .unwrap_or(0),
        ),
        (99, 0) => Some(0x400),
        (0..=4, _) | (99, 1) => Some(0x46),
        _ => None,
    }
}

/// Grille de collision de start.data : cases 0x401, parcelles 7 × 7 libérées
/// de 0x400, puis empreinte de chaque objet posé.
fn village_cells(map: &Village, elements: &[ElementDef]) -> Option<Vec<u32>> {
    let mut grid = Grid::new(SIDE, SIDE, vec![0x401; (SIDE * SIDE) as usize])?;
    for &(x, y) in &map.plots {
        grid.release(
            Rect {
                x,
                y,
                width: 7,
                height: 7,
            },
            0x400,
        );
    }
    for object in &map.objects {
        let model = elements.iter().find(|m| m.name == object.name)?;
        grid.occupy(
            Rect {
                x: object.x,
                y: object.y,
                width: u32::from(model.height),
                height: u32::from(model.width),
            },
            collision(model)?,
        );
    }
    Some(grid.cells().to_vec())
}

/// 006cc45c, 005328a4 puis 006cc798 : position, direction et animation des
/// acteurs activés. L'acteur 0 reçoit la direction 3, les autres la 2 ; le
/// second passage 0071ed8c remet la direction à zéro et laisse l'animation
/// d'arrêt de la direction précédente.
pub(super) fn load(map: &Village, elements: &[ElementDef]) -> Option<Vec<Walker>> {
    let cells = village_cells(map, elements)?;
    let mut walkers = Vec::new();
    for (acteur, &(slot, enabled)) in SLOTS.iter().enumerate() {
        if !enabled {
            continue;
        }
        let Some([x, y]) = search(&cells, SIDE, SIDE, ORIGINS[acteur], SEARCH_MASK) else {
            continue;
        };
        // 0065bfd0 et 0065c000 sur la case trouvée.
        let world = super::GRID.project([x as f32, y as f32]).map(|v| v as f32);
        let direction = if acteur == 0 { 3 } else { 2 };
        // 0071ed54 puis 0071ed8c : la seconde passe lit la direction posée
        // par la première avant de la remettre à zéro.
        if animation(direction, 0, 0).is_none() {
            continue;
        }
        let Some(animation) = animation(0, direction, 0) else {
            continue;
        };
        walkers.push(Walker {
            slot,
            world,
            animation: usize::try_from(animation).ok()?,
            key: villager_key(PRIORITY, world[0], world[1]),
        });
    }
    Some(walkers)
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: i32 = 8;
    const H: i32 = 8;
    /// Case occupée : ni bit vide 0x01, ni bit 0x800, donc hors du masque.
    const BUSY: u32 = 0x46;
    /// Case libre de start.data : 0x401 porte le bit vide, donc le masque.
    const FREE: u32 = 0x401;

    fn grid(fill: u32) -> Vec<u32> {
        vec![fill; (W * H) as usize]
    }

    #[test]
    fn origin_carrying_the_mask_is_returned_as_is() {
        let mut cells = grid(BUSY);
        cells[(3 + W * 4) as usize] = FREE;
        assert_eq!(search(&cells, W, H, [3, 4], 0x801), Some([3, 4]));
    }

    #[test]
    fn spiral_visits_right_then_down_then_left_then_up() {
        let mut cells = grid(BUSY);
        // Branche droite : (5,4).
        cells[(5 + W * 4) as usize] = FREE;
        assert_eq!(search(&cells, W, H, [4, 4], 0x801), Some([5, 4]));
        // Branche basse : (4,5).
        let mut cells = grid(BUSY);
        cells[(4 + W * 5) as usize] = FREE;
        assert_eq!(search(&cells, W, H, [4, 4], 0x801), Some([4, 5]));
        // Deuxième branche droite, longueur deux : (6,4) après (5,4).
        let mut cells = grid(BUSY);
        cells[(6 + W * 4) as usize] = FREE;
        assert_eq!(search(&cells, W, H, [4, 4], 0x801), Some([6, 4]));
        // Branche gauche, longueur deux : (2,4) atteint en quatre pas.
        let mut cells = grid(BUSY);
        cells[(2 + W * 4) as usize] = FREE;
        assert_eq!(search(&cells, W, H, [4, 4], 0x801), Some([2, 4]));
        // Branche haute : (4,2)
        let mut cells = grid(BUSY);
        cells[(4 + W * 2) as usize] = FREE;
        assert_eq!(search(&cells, W, H, [4, 4], 0x801), Some([4, 2]));
    }

    #[test]
    fn spiral_stops_at_the_grid_edge_and_refuses_bad_origins() {
        let cells = grid(BUSY);
        assert_eq!(search(&cells, W, H, [4, 4], 0x801), None);
        assert_eq!(search(&cells, W, H, [-1, 4], 0x801), None);
        assert_eq!(search(&cells, W, H, [W, 4], 0x801), None);
        assert_eq!(search(&cells, W, H, [4, H], 0x801), None);
        // La spirale sort de la grille au douzième pas : une case plus
        // éloignée n'est jamais atteinte.
        let mut cells = grid(BUSY);
        cells[0] = FREE;
        assert_eq!(search(&cells, W, H, [4, 4], 0x801), None);
        let mut cells = grid(BUSY);
        cells[(1 + W) as usize] = FREE;
        assert_eq!(search(&cells, W, H, [4, 4], 0x801), Some([1, 1]));
        // Une grille incohérente est refusée.
        assert_eq!(search(&cells[..4], W, H, [4, 4], 0x801), None);
    }

    #[test]
    fn walk_and_stop_offsets_follow_the_direction_table() {
        assert_eq!(animation(1, 0, 0), Some(3));
        assert_eq!(animation(2, 0, 0), Some(0));
        assert_eq!(animation(3, 0, 0), Some(1));
        assert_eq!(animation(4, 0, 0), Some(2));
        assert_eq!(animation(0, 1, 0), Some(8));
        assert_eq!(animation(0, 2, 0), Some(5));
        assert_eq!(animation(0, 3, 0), Some(6));
        assert_eq!(animation(0, 0, 0), Some(7));
        assert_eq!(animation(0, 4, 0), Some(7));
        assert_eq!(animation(1, 0, 2), Some(21));
        assert_eq!(animation(0, 2, 1), Some(14));
        assert_eq!(animation(5, 0, 0), None);
    }

    #[test]
    fn drawn_size_is_zoom_times_three_quarters() {
        // 0071c050 : DAT_019ac320 × UI+0x11e50 (1,0) × 0,75. Le 2,0 de
        // 006e21f8 reste dans +0x254 et n'entre pas dans l'échelle.
        assert_eq!(SCALE, 0.75);
        assert_eq!(SHEET_FACTOR, 1.);
        assert_eq!(SCALE * SHEET_FACTOR, 0.75);
    }

    #[test]
    fn placed_actors_keep_the_stop_animation_of_their_direction() {
        // 006cc798 : direction 3 pour l'acteur 0, 2 pour les suivants, puis
        // 0071ed8c remet la direction à zéro.
        let first = animation(3, 0, 0).and_then(|_| animation(0, 3, 0));
        let second = animation(2, 0, 0).and_then(|_| animation(0, 2, 0));
        assert_eq!((first, second), (Some(6), Some(5)));
    }
}
