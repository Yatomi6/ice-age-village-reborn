//! Marcheurs du village, circuit QuestNPC. Sources : research/106-v1-marcheurs.md
//! et research/108-v1-marche.md.
//!
//! Décodés ici : création des acteurs (006cc45c), affectation des sprites
//! (005328a4), recherche de case (0065d37c, masque 0x801), index
//! d'animation (0071b45c) et la marche elle-même : la mise à jour 0071ee64
//! (slot +0x10 de la table 01934c40) choisit une direction par 0071bbb4,
//! l'écrit en +0x2b8 par 0071b45c, puis 0071c0fc et 0071b508 font le pas.

use reborn_core::village::{villager_key, Grid, Rect};
use reborn_formats::tables::ElementDef;
use reborn_formats::village::Village;

/// 006cc45c : trois acteurs quand g_preferSDFolder est nul.
pub(super) const ACTORS: usize = super::quest::STANDARD_ACTORS;
/// 0071ee64 : 0xfa1 ms d'arrêt avant de repartir.
const IDLE_MS: u64 = 0xfa1;
/// 0071ee64 : 0x1389 ms entre deux tests de voisin en marche.
const CHECK_MS: u64 = 0x1389;
/// 0071b7fc : tirage de la durée du trajet, `rand % 4000 + 8000`.
const WALK_MS: u64 = 8000;
const WALK_JITTER: u32 = 4000;
/// 0065bfd0, 0065c000, 0065c030 et 0065c044 : une case vaut (24·(x−y),
/// 12·(x+y)) dans le monde, et (24·(x−y), 12·(x+y) + 12) pour une cible,
/// c'est-à-dire projetée par GRID (DAT_01986850 = 24 et DAT_01986854 = 12,
/// relus dans `libiceage.so` à 0x1986850 et 0x1986854 ; 0065c044 ajoute le
/// demi-pas de DAT_01986854).
const HALF: [f32; 2] = [24., 12.];
/// 0071e58c, table à UI+0x728 indexée par le numéro d'acteur (+0x340).
const SPEEDS: [Option<f32>; 12] = [
    Some(0.6),
    Some(0.56),
    Some(0.7),
    Some(0.55),
    Some(0.36),
    Some(0.55),
    Some(0.44),
    Some(0.21),
    None,
    Some(0.7),
    None,
    Some(0.5),
];
/// 006cc798 : masque littéral transmis à 0065d37c.
pub(super) const SEARCH_MASK: u32 = 0x801;
/// 0073b304 : champ +0x284 de l'acteur.
const PRIORITY: i32 = 3;
/// 0073b304 : empreinte d'un acteur (`+0x288`, `+0x28c`) ; 0073d0ec ne la
/// remplace pas, le nom d'un acteur est vide (00458174) donc 0073b5fc rend 0.
const ACTOR_SIZE: [i32; 2] = [1, 1];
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

impl Walker {
    pub(super) fn visible(&self) -> bool {
        self.active || load_active(self.actor as usize)
    }
}

/// 006cc45c puis 006cc798 : `+0x310` (`param[0x62]`) au chargement.
///
/// 006cc45c pose `+0x354 = 1` sur l'acteur dont le numéro (`+0x340`) vaut le
/// `+0x104` d'une définition de quête (`iVar7`, puis le cas particulier
/// `00533c8c(…, 5)`). La table 21_003 du cache cite les acteurs 0 et 1 (192 et
/// 177 quêtes) : les deux marcheurs visibles portent donc `+0x354`. Le test
/// d'entrée de 006cc798 saute l'acteur seulement quand
/// `+0x344 == -1 && +0x354 == 0` ; les deux acteurs passent, et 006cd254 écrit
/// `+0x310 = 1` (avec `0071e350`, `0073cdfc`, `0071b24c`, `0073d254`,
/// `0071ed8c`). Sans ce passage, 0071ee64 saute la machine d'état : l'acteur
/// reste figé jusqu'à ce qu'une quête ouverte le désigne comme porteur.
fn load_active(acteur: usize) -> bool {
    SLOTS
        .get(acteur)
        .is_some_and(|&(_, quest_actor)| quest_actor)
}

/// 0071f2d8 (slot `+0xf8`), relue à l'assembleur (`0x71f2d8`–`0x71f360`) :
/// les quatre appels à `0065ca88` relisent la même case. Le bit 0x01 (case
/// libre), le bit **0x800** (`tbnz w0,#0xb`) ou la valeur 2 ouvrent la case ;
/// le bit 0x400 (`tst w0,#0x400`) la ferme. Le bit 0x800 est donc bien un bit
/// « franchissable » : `0073b570` le pose sur le type `0x5e`, c'est-à-dire les
/// routes `(2, 2)` (research/113).
pub(super) fn passable(cell: u32) -> bool {
    (cell & 1 != 0 || cell & 0x800 != 0 || cell == 2) && cell & 0x400 == 0
}

/// 0052ff98 : distance au carré, sur les parties entières.
fn distance_squared(a: [f32; 2], b: [f32; 2]) -> f32 {
    let dx = (a[0] as i32 - b[0] as i32) as f32;
    let dy = (a[1] as i32 - b[1] as i32) as f32;
    dx * dx + dy * dy
}

/// 007297f4 et 0072ac14 : état LCG et tirage modulo 0x7fffffff.
fn draw(state: &mut u32) -> u32 {
    *state = state.wrapping_mul(1664525).wrapping_add(1013904223);
    *state % 0x7fff_ffff
}

/// 0065c030 et 0065c044 : la cible d'une case porte le demi-pas de y.
fn cell_target(cell: [i32; 2]) -> [f32; 2] {
    let [x, y] = cell;
    [HALF[0] * (x - y) as f32, HALF[1] * (x + y) as f32 + HALF[1]]
}

/// Tirages consommés au chargement avant le premier 0071bbb4 :
/// 006cc45c crée trois acteurs, chacun un tirage dans 0071e1f8 ; puis
/// 006cc798 est appelé deux fois (fin de 006cc45c, puis 006c57b8) et chaque
/// passage active les deux acteurs visibles : 006cd254 appelle 0071ed8c
/// (tirage) puis 0071ed54, et 0071ed8c est rappelé en sortie de boucle
/// (tirage). Le dernier tirage de chaque acteur est la durée +0x330.
fn load_walks(state: &mut u32) -> [u64; ACTORS] {
    for _ in 0..ACTORS {
        draw(state);
    }
    let mut walks = [0_u64; ACTORS];
    for pass in 0..2 {
        for (acteur, &(_, enabled)) in SLOTS.iter().enumerate() {
            if !enabled {
                continue;
            }
            draw(state);
            let last = draw(state);
            if pass == 1 {
                walks[acteur] = WALK_MS + u64::from(last % WALK_JITTER);
            }
        }
    }
    walks
}

pub(super) struct Walker {
    /// Indice /46, qui est aussi l'identifiant de sprite du chargeur.
    pub(super) slot: u16,
    /// `+0x340` : numéro d'acteur, 0 à 11 (`006cc45c` et 0071e1f8).
    /// `0071eae8` le compare au champ `+0x104` de la définition de quête.
    pub(super) actor: u32,
    pub(super) world: [f32; 2],
    pub(super) animation: usize,
    pub(super) key: i32,
    /// +0xe0 et +0xe2, la case courante.
    cell: [i32; 2],
    /// +0x2f8 et +0x2fc, la case visée.
    target: [f32; 2],
    /// +0x2b8 : 0 à l'arrêt, 1 à 4 en marche.
    direction: u32,
    /// +0x2f0.
    variant: i32,
    /// +0x314.
    speed: f32,
    /// +0x320.
    idle_since: u64,
    /// +0x328.
    check_since: u64,
    /// +0x2c8, horodatage du dernier test social.
    social_since: u64,
    /// +0x330.
    walk_ms: u64,
    /// +0x30c, pas accomplis depuis le dernier changement de direction.
    steps: i32,
    /// +0x310 : un acteur dont cet octet est nul ne bouge pas. Première
    /// ligne de `0071ee64` : `if ((char)param_1[0x62] == '\0') goto
    /// LAB_0071f0bc` — la machine d'état est sautée, il ne reste que le
    /// contrôle de case franchissable (`0071f2d8`, `0065d4f0`, `0073c23c`).
    /// `006cc45c` l'écrit à zéro pour chacun des acteurs qu'il crée, puis
    /// encore pour les acteurs 0 et 1 après `006cc798` ; seul `006cd254`
    /// (appelé par `006cc798` quand un porteur de quête est replacé) le
    /// remet à 1.
    pub(super) active: bool,
}

/// Table 01934c40 : les acteurs et la grille de collision qu'ils parcourent.
pub(super) struct Herd {
    cells: Vec<u32>,
    width: i32,
    height: i32,
    /// 21_000 réglage 0xc1, rayon du test de voisinage.
    radius: i32,
    /// 21_000 réglage 0xc0, intervalle du test social.
    social_ms: u64,
    /// DAT_019b4ad0, état du tirage 007297f4.
    rand: u32,
    last: Option<u64>,
    pub(super) list: Vec<Walker>,
}

impl Herd {
    pub(super) fn empty() -> Self {
        Self {
            cells: Vec::new(),
            width: 0,
            height: 0,
            radius: 0,
            social_ms: 0,
            rand: 0,
            last: None,
            list: Vec::new(),
        }
    }

    /// Grille seule, sans acteur : support des essais déterministes du
    /// rangement d'un objet (`004de6e0`).
    #[cfg(test)]
    pub(super) fn with_cells(width: i32, height: i32, cells: Vec<u32>) -> Self {
        Self {
            cells,
            width,
            height,
            ..Self::empty()
        }
    }

    /// 007297f4 puis 0072ac14 : tirage modulo 0x7fffffff.
    fn draw(&mut self) -> u32 {
        draw(&mut self.rand)
    }

    /// 0065ca88 : la valeur de la case, 0 hors grille.
    fn cell_value(&self, cell: [i32; 2]) -> u32 {
        if cell[0] < 0 || cell[1] < 0 || cell[0] >= self.width || cell[1] >= self.height {
            return 0;
        }
        self.cells[(cell[0] + self.width * cell[1]) as usize]
    }

    fn passable_at(&self, cell: [i32; 2]) -> bool {
        passable(self.cell_value(cell))
    }

    /// 0065c030 et 0065c044, avec le demi-pas de 0065c044 sur y.
    fn world_of(&self, cell: [i32; 2]) -> [f32; 2] {
        cell_target(cell)
    }

    /// 0071b508 et 0071c0fc : rayon d'arrivée `DAT_0198684c >> 2`, soit 6.
    fn reach(&self) -> f32 {
        (super::GRID.full[1] >> 2) as f32
    }

    /// 0071b70c : la case voisine désignée par la direction courante.
    fn next_cell(&self, index: usize) -> Option<[i32; 2]> {
        let walker = &self.list[index];
        let [x, y] = walker.cell;
        Some(match walker.direction {
            1 => [x - 1, y],
            2 => [x + 1, y],
            3 => [x, y + 1],
            4 => [x, y - 1],
            _ => return None,
        })
    }

    /// 0071b70c(param_1, 1) : réécrit la cible si la case voisine est ouverte.
    fn set_target(&mut self, index: usize) {
        if let Some(cell) = self.next_cell(index) {
            if self.passable_at(cell) {
                self.list[index].target = self.world_of(cell);
            }
        }
    }

    /// 0071b45c : index d'animation de la direction, puis +0x2b8.
    fn set_direction(&mut self, index: usize, direction: u32) {
        if direction > 4 {
            return;
        }
        if let Some(frame) = animation(
            direction,
            self.list[index].direction,
            self.list[index].variant,
        ) {
            self.list[index].animation = frame as usize;
        }
        self.list[index].direction = direction;
    }

    /// 0071bbb4 : direction choisie. `walking` est le bit 0 du second argument.
    fn choose(&mut self, index: usize, walking: bool) -> u32 {
        let [x, y] = self.list[index].cell;
        let current = self.list[index].direction;
        let rank = self.draw() % 5;
        let span = if walking { 1 } else { 2 };
        if current == 1 || current == 2 {
            let mut direction = current;
            if self.passable_at([x, y - 1]) {
                direction = if rank < span * 2 && self.passable_at([x, y - 2]) {
                    4
                } else {
                    current
                };
            }
            let side = direction;
            if self.passable_at([x, y + 1]) {
                direction = if rank < span && self.passable_at([x, y + 2]) {
                    3
                } else {
                    side
                };
            }
            if walking || direction != current {
                return direction;
            }
            if direction == 1 {
                if self.passable_at([x + 1, y]) && self.passable_at([x + 2, y]) {
                    return 2;
                }
            } else if self.passable_at([x - 1, y]) && self.passable_at([x - 2, y]) {
                return 1;
            }
            return 0;
        }
        if current == 3 || current == 4 {
            let mut direction = current;
            if self.passable_at([x + 1, y]) {
                direction = if rank < span * 2 && self.passable_at([x + 2, y]) {
                    2
                } else {
                    current
                };
            }
            let side = direction;
            if self.passable_at([x - 1, y]) {
                direction = if rank < span && self.passable_at([x - 2, y]) {
                    1
                } else {
                    side
                };
            }
            if walking || direction != current {
                return direction;
            }
            if direction == 3 {
                if self.passable_at([x, y - 1]) && self.passable_at([x, y - 2]) {
                    return 4;
                }
            } else if self.passable_at([x, y + 1]) && self.passable_at([x, y + 2]) {
                return 3;
            }
            return 0;
        }
        if current != 0 {
            return current;
        }
        // 0071bbb4 : dix tirages, deux cases libres dans l'axe testé. Le
        // binaire rend la direction qui suit celle qu'il vient de vérifier.
        for _ in 0..10 {
            let draw = self.draw() % 4;
            let (near, far) = match draw {
                0 => ([x, y - 1], [x, y - 2]),
                1 => ([x, y + 1], [x, y + 2]),
                2 => ([x - 1, y], [x - 2, y]),
                _ => ([x + 1, y], [x + 2, y]),
            };
            if self.passable_at(near) && self.passable_at(far) {
                return draw + 1;
            }
        }
        // 0065d6cc et 0073c23c : repli sur une case libre, non reproduit.
        0
    }

    /// 0071b970 : `règle 0xc0 < maintenant − (+0x2c8)` de l'autre acteur.
    fn social_expired(&self, other: usize, now: u64) -> bool {
        now.saturating_sub(self.list[other].social_since) > self.social_ms
    }

    /// 0071b910 : l'emprise de l'acteur (`+0x288`, `+0x28c` = 1 × 1 par
    /// 0073b304, aucun modèle : 0073b5fc rend nul sur le nom vide posé par
    /// 00458174) recouvre celle de l'autre, élargie du rayon `0xc1`.
    fn overlaps(&self, index: usize, other: usize) -> bool {
        let (a, b) = (&self.list[index], &self.list[other]);
        let r = self.radius;
        a.cell[0] < b.cell[0] + ACTOR_SIZE[0] + r
            && b.cell[0] - r < a.cell[0] + ACTOR_SIZE[0]
            && a.cell[1] < b.cell[1] + ACTOR_SIZE[1] + r
            && b.cell[1] - r < a.cell[1] + ACTOR_SIZE[1]
    }

    /// 0071b84c (tous les acteurs, horloge sociale de l'autre expirée) et
    /// 0071b9b8 (0071b9b8(param_1, 1) ne compte que les marcheurs). Le binaire
    /// compte aussi les éléments de couche `+0x2b0` 0 et 1 (0071b84c), dont la
    /// couche n'est pas connue ici : le test reste limité aux acteurs.
    fn neighbour(&self, index: usize, now: u64, walking: bool) -> Option<usize> {
        (0..self.list.len()).find(|&other| {
            other != index
                && self.list[other].visible()
                && self.social_expired(other, now)
                && (!walking || self.list[other].direction != 0)
                && self.overlaps(index, other)
        })
    }

    /// 0071b508 : un pas. Rend (déplacé, case changée).
    fn advance(&mut self, index: usize, dt: u64) -> (bool, bool) {
        let direction = self.list[index].direction;
        if direction == 0 || direction > 4 {
            return (false, false);
        }
        let mut position = self.list[index].world;
        let cell = self.list[index].cell;
        let reach = self.reach();
        if distance_squared(self.list[index].target, position) < reach * reach
            && !self.next_cell(index).is_some_and(|c| self.passable_at(c))
        {
            self.snap(index);
            return (false, false);
        }
        let step = dt as f32 / 1000.;
        let speed = self.list[index].speed;
        // +0x318 = vitesse × DAT_01986848 (48), +0x31c = vitesse × 24.
        let (dx, dy) = (
            speed * super::GRID.full[0] as f32,
            speed * super::GRID.full[1] as f32,
        );
        match direction {
            1 => {
                position[0] -= step * dx;
                position[1] -= step * dy;
            }
            2 => {
                position[0] += step * dx;
                position[1] += step * dy;
            }
            3 => {
                position[0] -= step * dx;
                position[1] += step * dy;
            }
            _ => {
                position[0] += step * dx;
                position[1] -= step * dy;
            }
        }
        // 0065bf68 et 0065bf9c, même projection que GRID.cell.
        let Some(next) = super::GRID.cell([position[0] as i32, position[1] as i32]) else {
            self.snap(index);
            return (false, false);
        };
        if !self.passable_at(next) {
            self.snap(index);
            return (false, false);
        }
        self.list[index].world = position;
        self.list[index].cell = next;
        self.list[index].target = self.world_of(next);
        self.list[index].key = villager_key(PRIORITY, position[0], position[1]);
        (true, next != cell)
    }

    pub(super) fn grid(&self) -> Option<Grid> {
        Grid::new(self.width, self.height, self.cells.clone())
    }

    /// 0073cff8 → 0065cf68, avant le déplacement de la copie.
    pub(super) fn release(&mut self, rect: Rect, mask: u32) {
        if let Some(mut grid) = self.grid() {
            grid.release(rect, mask);
            self.cells = grid.cells().to_vec();
        }
    }

    /// 0073bdf4 puis 0065ced4 : empreinte d'un élément posé, cases hors
    /// grille ignorées et aucun compteur par occupant (`0065ce10` fait un OU
    /// avec le masque puis retire le bit vide 0x01 si le résultat dépasse 1).
    /// Appelé par 0070f130 depuis 0070bdd0, au début de l'effet d'arrivée de
    /// l'habitat : l'aperçu seul (00714304) ne touche pas la grille.
    pub(super) fn occupy(&mut self, rect: Rect, mask: u32) {
        if let Some(mut grid) = self.grid() {
            grid.occupy(rect, mask);
            self.cells = grid.cells().to_vec();
        }
    }

    /// 0065d4f0 : première case libre autour de l'acteur, masque 0x6f0 et
    /// surcharge 0x6f4, limite 100.
    fn first_free(&self, cell: [i32; 2]) -> Option<[i32; 2]> {
        let grid = Grid::new(self.width, self.height, self.cells.clone())?;
        let (x, y) = grid.first_free(
            Rect {
                x: cell[0],
                y: cell[1],
                width: 1,
                height: 1,
            },
            reborn_core::village::Mask::Override(0x6f4),
            100,
        )?;
        Some([x, y])
    }

    /// 0073c23c : +0xe0/+0xe2 = case, et le monde projette la case augmentée
    /// de l'emprise +0x288/+0x28c (1 × 1 pour un acteur, 0073b304 et 0073d0ec
    /// sans modèle) : `project(x + 1, y + 1)`, soit le coin bas de la case.
    fn teleport(&mut self, index: usize, cell: [i32; 2]) {
        self.list[index].cell = cell;
        self.list[index].world = super::GRID
            .project([
                (cell[0] + ACTOR_SIZE[0]) as f32,
                (cell[1] + ACTOR_SIZE[1]) as f32,
            ])
            .map(|v| v as f32);
        self.list[index].key = villager_key(
            PRIORITY,
            self.list[index].world[0],
            self.list[index].world[1],
        );
    }

    /// 0073cdfc puis 0071b24c : `+0xe0`/`+0xe2` (la case) et `+0x240`/`+0x244`
    /// (le monde) reçoivent la projection de la case `cell`, puis la cible
    /// `+0x2f8`/`+0x2fc` est relue depuis `+0xe0` (0065c030 et 0065c044, avec
    /// le demi-pas sur y). Écritures **directes** : le binaire ne fait aucun
    /// pas, et `+0x2f4` (l'index d'animation) n'est pas touché ici.
    fn place(&mut self, index: usize, cell: [i32; 2]) {
        let world = super::GRID
            .project([cell[0] as f32, cell[1] as f32])
            .map(|v| v as f32);
        // 0073cdfc : 0065bf68 / 0065bf9c relisent la case des coordonnées.
        if let Some(cell) = super::GRID.cell([world[0] as i32, world[1] as i32]) {
            self.list[index].cell = cell;
        }
        let target = self.world_of(self.list[index].cell);
        self.list[index].world = world;
        self.list[index].target = target;
        self.list[index].key = villager_key(PRIORITY, world[0], world[1]);
    }

    /// 0071ed54 : `0071b45c(acteur, direction)` — `+0x2b8` prend la direction
    /// et `+0x2f4` l'index de **marche** de cette direction — puis
    /// `0071b7f4(1)` → `0071b70c`, qui réécrit la cible si la case voisine est
    /// ouverte. `at` porte le 0073cdfc que `004e77c0` fait pour l'acteur 0.
    pub(super) fn story_walk(&mut self, actor: u32, direction: u32, at: Option<[i32; 2]>) {
        for index in 0..self.list.len() {
            if self.list[index].actor != actor {
                continue;
            }
            if let Some(cell) = at {
                self.place(index, cell);
            }
            self.set_direction(index, direction);
            self.set_target(index);
        }
    }

    /// 0071ed8c : `0071b45c(acteur, 0)` remet `+0x2b8` à zéro et l'index sur
    /// l'**arrêt** de la direction quittée, `+0x320 = 007298d4()` repose
    /// l'horloge d'arrêt (`0xfa1` ms) et `0071b7fc` tire `+0x330`. Sans ce
    /// passage, l'acteur garde sa direction de marche et `0071b508` le fait
    /// glisser image après image sur une frame d'arrêt.
    pub(super) fn story_stop(&mut self, actor: u32, now: u64) {
        for index in 0..self.list.len() {
            if self.list[index].actor != actor {
                continue;
            }
            self.set_direction(index, 0);
            self.list[index].idle_since = now;
            self.list[index].walk_ms = WALK_MS + u64::from(self.draw() % WALK_JITTER);
        }
    }

    /// 0073cdfc : position collée sur la cible.
    fn snap(&mut self, index: usize) {
        let target = self.list[index].target;
        self.list[index].world = target;
        if let Some(cell) = super::GRID.cell([target[0] as i32, target[1] as i32]) {
            self.list[index].cell = cell;
        }
        self.list[index].key = villager_key(PRIORITY, target[0], target[1]);
    }

    /// 0071c0fc : le pas, puis le changement de direction ou d'arrêt.
    fn step(&mut self, index: usize, dt: u64) {
        if self.list[index].direction == 0 {
            return;
        }
        let (moved, changed) = self.advance(index, dt);
        if moved && changed {
            self.list[index].steps += 1;
        }
        if !moved {
            let direction = self.choose(index, false);
            self.set_direction(index, direction);
            self.set_target(index);
            return;
        }
        let reach = self.reach();
        if self.list[index].steps > 1
            && distance_squared(self.list[index].target, self.list[index].world) < reach * reach
        {
            let direction = self.choose(index, true);
            if direction != self.list[index].direction {
                self.set_direction(index, direction);
                self.set_target(index);
            }
            self.list[index].steps = 0;
        }
    }

    /// 0071ee64 : la mise à jour d'un acteur pour une image.
    fn tick(&mut self, index: usize, now: u64, dt: u64) {
        // 0071ee64 : `if ((char)param_1[0x62] == '\0') goto LAB_0071f0bc`.
        // Un acteur inactif (+0x310 nul) ne choisit ni direction ni pas ; il
        // ne garde que le contrôle de case (LAB_0071f0bc) ci-dessous.
        if self.list[index].active {
            self.state_machine(index, now, dt);
        }
        // LAB_0071f0bc : hors d'une case franchissable, l'acteur rejoint la
        // première case libre.
        let cell = self.list[index].cell;
        if !self.passable_at(cell) {
            if let Some(cell) = self.first_free(cell) {
                self.teleport(index, cell);
            }
        }
    }

    /// La machine d'état de `0071ee64` : avancée de l'horloge sociale, choix
    /// d'une direction, arrêt au bout du trajet, puis le pas `0071c0fc`.
    fn state_machine(&mut self, index: usize, now: u64, dt: u64) {
        let social = now.saturating_sub(self.list[index].social_since) > self.social_ms
            && self.neighbour(index, now, false).is_some();
        if social {
            // 0071e660 et 00721f44 : +0x2c8 = maintenant, arrêt par 0071b45c,
            // animation d'attente (variante × 9 + 4), +0x320 = maintenant et
            // +0x330 = 0071b7fc. La machine d'état est sautée comme dans le
            // binaire (LAB_0071f080).
            self.list[index].social_since = now;
            self.set_direction(index, 0);
            self.list[index].animation =
                usize::try_from(self.list[index].variant * 9 + 4).unwrap_or(4);
            self.list[index].idle_since = now;
            self.list[index].walk_ms = WALK_MS + u64::from(self.draw() % WALK_JITTER);
        } else {
            if self.list[index].direction == 0 {
                if now.saturating_sub(self.list[index].idle_since) >= IDLE_MS {
                    let direction = self.choose(index, false);
                    self.set_direction(index, direction);
                    self.set_target(index);
                    self.list[index].idle_since = now;
                }
            } else {
                let mut stop = true;
                if now.saturating_sub(self.list[index].idle_since) <= self.list[index].walk_ms {
                    if now.saturating_sub(self.list[index].check_since) < CHECK_MS
                        || self.neighbour(index, now, true).is_none()
                    {
                        stop = false;
                    } else {
                        self.list[index].check_since = now;
                    }
                }
                if stop {
                    self.set_direction(index, 0);
                    self.list[index].idle_since = now;
                    self.list[index].walk_ms = WALK_MS + u64::from(self.draw() % WALK_JITTER);
                }
            }
        }
        self.step(index, dt);
    }

    pub(super) fn retire_guest(&mut self, actor: u32) {
        if !load_active(actor as usize) {
            if let Some(w) = self.list.iter_mut().find(|w| w.actor == actor) {
                w.active = false;
            }
        }
    }

    /// 006cc798 → 006cd254 : l'acteur inactif qui porte une quête
    /// (`+0x344 != -1`, posé par `0071eae8`) est replacé et reprend
    /// `+0x310 = 1`. La queue de `006cc798` enchaîne `0071ed54(acteur, 3)`
    /// pour l'acteur 0 et `2` pour les autres, puis `0071ed8c`, qui remet la
    /// direction à zéro (`0071b45c(param, 0)`) : l'acteur réactivé est à
    /// l'arrêt sur sa case.
    pub(super) fn activate(&mut self, actor: u32, now: u64) {
        for index in 0..self.list.len() {
            if self.list[index].actor != actor {
                continue;
            }
            self.list[index].active = true;
            // 0071ed54(acteur, 3) pour l'acteur 0, 2 sinon, puis 0071ed8c
            // qui repasse par 0071b45c(acteur, 0).
            let start = if actor == 0 { 3 } else { 2 };
            self.set_direction(index, start);
            self.set_direction(index, 0);
            self.list[index].idle_since = now;
            self.list[index].walk_ms = WALK_MS + u64::from(self.draw() % WALK_JITTER);
        }
    }

    /// 00499958 : `0071ed54(acteur, 2)`, `0071ed54(acteur, 0)` puis
    /// `0071b7fc` sur l'acteur porteur de la quête offerte. `0071ed54`
    /// (dump, ligne 491588) n'appelle que `0071b45c`, `0071b7f4` et
    /// `0085664c` : la direction repasse à zéro, la cible est reposée et
    /// l'animation d'arrêt jouée. `0071b7fc` écrit `+0x330`. **Aucune** des
    /// deux ne touche `+0x320` : l'horloge d'arrêt garde sa dernière valeur,
    /// donc un acteur déjà arrêté depuis plus de `0xfa1` ms repart au tick
    /// suivant. Remettre `+0x320` ici ajoutait 4001 ms d'immobilité que le
    /// binaire ne connaît pas.
    pub(super) fn stop(&mut self, actor: u32, _now: u64) {
        for index in 0..self.list.len() {
            if self.list[index].actor != actor {
                continue;
            }
            self.set_direction(index, 0);
            self.list[index].walk_ms = WALK_MS + u64::from(self.draw() % WALK_JITTER);
        }
    }

    /// 0071e1f8 et 0071e350 : `+0x320` (arrêt) et `+0x2c8` (horloge sociale)
    /// portent l'instant du **chargement**, `007298d4` en ms. 0071ee64 compare
    /// `now − +0x320` à `0xfa1` : chez le binaire le compte court pendant
    /// l'intro et le panneau de niveau, donc le premier pas tombe dès que le
    /// village est à l'écran. Le client reposait l'horloge au premier dessin,
    /// ce qui ajoutait `0xfa1` ms d'immobilité que le binaire n'a pas.
    pub(super) fn stamp(&mut self, now: u64) {
        for walker in &mut self.list {
            walker.idle_since = now;
            walker.social_since = now;
        }
    }

    /// 00551770 puis 0071ee64 : toutes les images du village vivant.
    pub(super) fn update(&mut self, now: u64) {
        let dt = self.last.map_or(0, |last| now.saturating_sub(last));
        self.last = Some(now);
        for index in 0..self.list.len() {
            self.tick(index, now, dt);
        }
    }

    /// `0071ee64` relance le porteur dès que `now − +0x320` dépasse `0xfa1` ms
    /// (`IDLE_MS`) : c'est cette adresse qui remet Sid en marche sous sa bulle,
    /// même après `00499958`. Tant que la réplique `QuestGiver` est ouverte,
    /// l'acteur qu'elle désigne est gelé : sa position et sa direction rendues
    /// sont celles d'avant l'image, comme si `0071ee64` n'avait pas tourné
    /// pour lui. research/209.
    pub(super) fn update_holding(&mut self, now: u64, held: Option<u32>) {
        // L'image entière de l'acteur désigné est celle d'avant : 0071ee64 ne
        // tourne pas pour lui. Sans cela `state_machine` rechoisit une
        // direction au-delà de `IDLE_MS` (`0xfa1`) et `0071b45c` repose un
        // index de **marche** : l'acteur reste immobile (position rendue) mais
        // garde son animation de marche — retour du 30 décembre 2026.
        let held_index = held.and_then(|actor| self.list.iter().position(|w| w.actor == actor));
        let dt = self.last.map_or(0, |last| now.saturating_sub(last));
        self.last = Some(now);
        for index in 0..self.list.len() {
            if Some(index) == held_index {
                continue;
            }
            self.tick(index, now, dt);
        }
    }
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
// reborn_core::tutorial, non exportable ici. Le masque ne dépend que du
// modèle : (2, 2) vaut `0x5e` dans 00665054, donc 0x802 dans 0073b570. Sur
// le cache du propriétaire, les seuls éléments (2, 2) sont les 11 `env_road`
// 1 × 1 : le 0x802 est le masque des routes, franchissables par 0071f2d8.
// Un habitat (`ani_*`) est de type (0, 0) : masque 0x46, non franchissable.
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

/// 0073b304 et 0073b570 : masque de la grille porté par un modèle (`+0x290`
/// de l'objet). Un habitat (type 0) vaut 0x46, une route (2, 2) 0x802.
pub(super) fn mask(model: &ElementDef) -> Option<u32> {
    collision(model)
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
    // 004c743c : chaque `land_lock` créé par 004bba68 (+0xe4 = 1) rouvre
    // 0x400 avec l'empreinte du modèle (99,0) : 7 × 14 (0068455c via
    // 004bd1a8, largeur +0x13c = 7, hauteur +0x13a = 14). La grille réelle
    // descend donc à y = 13, pas y = 6 (research 142). Les objets déjà posés
    // gardent leur masque (occupy a retiré 0x01, release ne touche pas au
    // reste).
    for &(x, y) in &map.plots {
        grid.release(
            Rect {
                x,
                y,
                width: 7,
                height: 14,
            },
            0x400,
        );
    }
    Some(grid.cells().to_vec())
}

/// 006cc45c, 005328a4 puis 006cc798 : position, direction et animation des
/// acteurs activés. L'acteur 0 reçoit la direction 3, les autres la 2 ; le
/// second passage 0071ed8c remet la direction à zéro et laisse l'animation
/// d'arrêt de la direction précédente.
pub(super) fn load(
    cache: &std::path::Path,
    map: &Village,
    elements: &[ElementDef],
) -> Option<Herd> {
    let cells = village_cells(map, elements)?;
    let settings = reborn_formats::tables::parse_indexed_floats(
        &std::fs::read(cache.join("tables/21_000.bin")).ok()?,
    )?;
    let setting = |index: u32| {
        settings
            .iter()
            .find(|entry| entry.index == index)
            .map(|entry| entry.value)
    };
    // 007297f4 : état du tirage, semé sur l'horloge comme 00729820.
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_millis() as u32;
    let mut rand = seed;
    let walks = load_walks(&mut rand);
    let cell_value = |cell: [i32; 2]| -> u32 {
        if cell[0] < 0 || cell[1] < 0 || cell[0] >= SIDE || cell[1] >= SIDE {
            return 0;
        }
        cells[(cell[0] + SIDE * cell[1]) as usize]
    };
    let mut list = Vec::new();
    for (acteur, &(slot, _)) in SLOTS.iter().enumerate() {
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
        // 0071b24c pose la cible sur la case trouvée ; 0071ed54 appelle
        // 0071b7f4 (0071b70c, 1), qui la remplace par la voisine si elle est
        // franchissable. 0071ed8c ne retouche pas la cible.
        let mut target = cell_target([x, y]);
        let neighbour = match direction {
            3 => [x, y + 1],
            2 => [x + 1, y],
            1 => [x - 1, y],
            _ => [x, y - 1],
        };
        if passable(cell_value(neighbour)) {
            target = cell_target(neighbour);
        }
        list.push(Walker {
            slot,
            actor: acteur as u32,
            world,
            animation: usize::try_from(animation).ok()?,
            key: villager_key(PRIORITY, world[0], world[1]),
            cell: [x, y],
            // 0071b24c puis 0071b7fc : cible et durée du premier trajet.
            target,
            direction: 0,
            variant: 0,
            speed: SPEEDS.get(acteur).copied().flatten()?,
            idle_since: 0,
            check_since: 0,
            social_since: 0,
            walk_ms: walks[acteur],
            steps: 0,
            // 006cc45c écrit `+0x310` à zéro, puis 006cc798 → 006cd254 le
            // repasse à 1 pour un acteur qui porte `+0x354` (voir
            // `load_active`).
            active: load_active(acteur),
        });
    }
    Some(Herd {
        cells,
        width: SIDE,
        height: SIDE,
        radius: setting(0xc1)? as i32,
        social_ms: setting(0xc0)? as u64,
        rand,
        last: None,
        list,
    })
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
    fn move_releases_then_restores_or_commits_the_whole_footprint() {
        use reborn_core::village::{Mask, Rect};
        let mut herd = super::Herd::empty();
        herd.width = 14;
        herd.height = 14;
        herd.cells = vec![1; 14 * 14];
        let old = Rect {
            x: 8,
            y: 3,
            width: 4,
            height: 4,
        };
        let mask = 0x46;
        herd.occupy(old, mask);
        let before = herd.cells.clone();
        herd.release(old, mask);
        let grid = herd.grid().unwrap();
        assert!(grid.can_place(old, mask));
        herd.occupy(old, mask);
        assert_eq!(herd.cells, before);

        herd.release(old, mask);
        let next = grid
            .placement_anchor(Rect { x: 3, y: 7, ..old }, Mask::Object(mask))
            .unwrap();
        assert_eq!((next.x, next.y), (3, 7));
        herd.occupy(next, mask);
        let grid = herd.grid().unwrap();
        assert!(grid.can_place(old, mask));
        assert!(!grid.can_place(next, mask));
        assert!(!grid.can_place(Rect { x: 6, y: 10, ..old }, mask));
        assert!(!grid.can_place(Rect { x: -1, ..old }, mask));
        assert!(!grid.can_place(Rect { y: 11, ..old }, mask));
        for obstacle in [0x400, 0x802, 2, 0x10] {
            let mut blocked = grid.clone();
            blocked.occupy(
                Rect {
                    x: 11,
                    y: 6,
                    width: 1,
                    height: 1,
                },
                obstacle,
            );
            assert!(!blocked.can_place(old, mask));
        }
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

    /// 0071f2d8 : bit libre 0x01, bit 0x800, valeur 2 ; le bit 0x400 ferme.
    #[test]
    fn passable_cells_follow_0071f2d8() {
        assert!(passable(0x001)); // parcelle libérée
        assert!(!passable(0x401)); // hors parcelle
        assert!(!passable(0x46)); // objet
        assert!(passable(0x801));
        assert!(!passable(0x801 | 0x400));
        assert!(passable(2));
        assert!(!passable(0));
    }

    /// 00665054 et 0073b570 : un habitat (type 0) porte 0x46, une route
    /// (2, 2) porte 0x802, l'eau (2, 5) v144 = 2 porte 2. Seule la route est
    /// franchissable par 0071f2d8 ; un habitat posé sur une parcelle libérée
    /// reste 0x46 et ferme le pas.
    #[test]
    fn a_habitat_blocks_the_step_and_a_road_does_not() {
        let model = |type_, subtype, v144| ElementDef {
            name: String::new(),
            type_,
            subtype,
            loc_key: String::new(),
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
            width: 4,
            height: 4,
            v144,
            v110: 0,
            flags_a: [0; 4],
            b64: 0,
            list_a: Vec::new(),
            flag142: 0,
            list_strings: Vec::new(),
            v108: 0,
            v10c: 0,
            b60: 0,
            holiday: String::new(),
            v138: 0,
            flag143: 0,
            v114: 0,
            v118: 0,
            extra: [0; 2],
            v128: 0,
        };
        // Habitat ani_* : (0, 0) → 0x46, puis même empreinte que le reste.
        let habitat = collision(&model(0, 0, 0));
        assert_eq!(habitat, Some(0x46));
        assert!(!passable(0x46), "un habitat n'est pas franchissable");
        // Route env_road : (2, 2) → 0x5e → 0x802.
        let road = collision(&model(2, 2, 2));
        assert_eq!(road, Some(0x802));
        assert!(passable(0x802), "une route reste franchissable");
        // Eau : (2, 5) v144 = 2 → table 01665c40 → 2.
        assert_eq!(collision(&model(2, 5, 2)), Some(2));
        // Posé sur une parcelle libérée (0x001) : l'habitat laisse 0x46.
        let mut grid = super::Grid::new(4, 4, vec![0x001; 16]).unwrap();
        grid.occupy(
            Rect {
                x: 1,
                y: 1,
                width: 2,
                height: 2,
            },
            habitat.unwrap(),
        );
        assert_eq!(grid.cells()[5], 0x46);
        assert!(passable(grid.cells()[0]), "la case libre le reste");
    }

    /// 0071b508 sur une empreinte d'habitat : le pas est refusé et la
    /// position revient sur la cible, sans jamais tenir la case 0x46.
    #[test]
    fn a_habitat_on_the_way_stops_the_step() {
        let mut herd = herd(0x001, [4, 4], 2);
        // Habitat de 2 × 2 sur (5, 3) et (5, 4) : la direction 2 bute.
        for (x, y) in [(5, 3), (5, 4), (6, 3), (6, 4)] {
            herd.cells[(x + W * y) as usize] = 0x46;
        }
        herd.update(0);
        herd.set_direction(0, 2);
        herd.set_target(0);
        let target = herd.list[0].target;
        assert_eq!(herd.list[0].cell, [4, 4]);
        let (moved, _) = herd.advance(0, 1000);
        assert!(!moved, "0071f2d8 refuse la case de l'habitat");
        assert_eq!(herd.list[0].target, target);
        assert_ne!(herd.cell_value(herd.list[0].cell), 0x46);
        // Une case libre dans le même axe reste franchissable.
        herd.cells[(5 + W * 4) as usize] = 0x001;
        herd.cells[(6 + W * 4) as usize] = 0x001;
        herd.set_target(0);
        let (moved, _) = herd.advance(0, 1000);
        assert!(moved, "une case libre reste franchissable");
    }

    /// 0070bdd0, 0070f130 puis 0073bdf4 : dès le début de l'effet d'arrivée,
    /// l'habitat occupe son empreinte (masque 0x46 de 0073b304) ; le pas qui
    /// y entre est refusé, une route posée à côté reste franchissable.
    #[test]
    fn a_placed_habitat_occupies_the_grid_and_stops_the_step() {
        let mut herd = herd(0x001, [4, 4], 2);
        // Empreinte 2 × 2 de l'habitat, case (5, 4) dans l'axe de marche.
        herd.occupy(
            Rect {
                x: 5,
                y: 3,
                width: 2,
                height: 2,
            },
            0x46,
        );
        for (x, y) in [(5, 3), (6, 3), (5, 4), (6, 4)] {
            assert_eq!(herd.cell_value([x, y]), 0x46, "0065ce10 pose le masque");
            assert!(!passable(herd.cell_value([x, y])));
        }
        // Le bit vide disparaît, les cases voisines gardent leur valeur.
        assert_eq!(herd.cell_value([4, 4]), 0x001);
        assert_eq!(herd.cell_value([4, 3]), 0x001);
        herd.update(0);
        herd.set_direction(0, 2);
        herd.set_target(0);
        let (moved, _) = herd.advance(0, 1000);
        assert!(!moved, "0071f2d8 refuse l'empreinte de l'habitat");
        assert_eq!(herd.list[0].cell, [4, 4]);
        assert_eq!(herd.cell_value(herd.list[0].cell), 0x001);
        // Une route (2, 2) → 0x802 reste franchissable sur la même grille.
        herd.occupy(
            Rect {
                x: 5,
                y: 3,
                width: 1,
                height: 1,
            },
            0x802,
        );
        assert!(passable(herd.cell_value([5, 3])));
        assert!(
            !passable(herd.cell_value([5, 4])),
            "le reste de l'habitat tient"
        );
    }

    /// Un acteur posé sur `cell`, sur une grille de `W × H` cases.
    fn walker(cell: [i32; 2]) -> Walker {
        let world = super::super::GRID
            .project([cell[0] as f32, cell[1] as f32])
            .map(|v| v as f32);
        Walker {
            slot: 5,
            actor: 0,
            world,
            animation: 6,
            key: 0,
            cell,
            target: world,
            direction: 0,
            variant: 0,
            speed: 0.6,
            idle_since: 0,
            check_since: 0,
            social_since: 0,
            walk_ms: 8000,
            steps: 0,
            active: true,
        }
    }

    /// 006cc45c → 006cc798 : l'acteur créé au chargement porte `+0x354` (la
    /// table 21_003 cite les acteurs 0 et 1 comme porteurs de quête), donc
    /// 006cd254 lui donne `+0x310 = 1`. Depuis son origine, sans qu'aucune
    /// quête soit ouverte, 0071ee64 doit le faire partir après `0xfa1` ms :
    /// c'est l'écart du retour propriétaire (acteurs figés après P55).
    #[test]
    fn an_actor_created_at_load_walks_after_4001_ms() {
        // 005328a4 : les cas 0 et 1 des trois acteurs sont créés, le cas 2
        // sort sans poser `+0x354` (006cc45c ne le retient pas non plus).
        assert!(!load_active(2), "l'acteur 2 n'est pas créé au chargement");
        for acteur in 0..2 {
            // Grille de test : la case de départ réelle (10,7)/(4,13) est
            // couverte par `actors_stay_on_their_free_origins_…`.
            let mut herd = herd(0x001, [4, 4], 2);
            herd.list[0].actor = acteur as u32;
            herd.list[0].active = load_active(acteur);
            assert!(
                herd.list[0].active,
                "+0x310 vaut 1 à la création pour l'acteur {acteur}"
            );
            herd.update(0);
            let before = herd.list[0].world;
            assert_eq!(herd.list[0].direction, 0, "l'acteur est à l'arrêt");
            assert_eq!(herd.list[0].world, before);
            herd.update(4002);
            assert_ne!(herd.list[0].direction, 0, "0071ed0c pose +0x2b8");
            assert_ne!(herd.list[0].world, before, "0071b508 fait un pas");
        }
    }

    /// 0071e1f8 et 0071e350 : `+0x320` part du chargement. Le premier dessin
    /// du village tombe plus tard (intro, panneau de niveau) : l'acteur a déjà
    /// dépassé `0xfa1` ms et 0071ee64 choisit une direction tout de suite,
    /// sans les 4 s que le client ajoutait.
    #[test]
    fn the_stop_clock_starts_at_load() {
        let mut herd = herd(0x001, [4, 4], 2);
        herd.stamp(0);
        // Premier dessin 9 s après le chargement : aucun délai de plus.
        herd.update(9000);
        assert_ne!(
            herd.list[0].direction, 0,
            "0071ed0c choisit dès que now − +0x320 dépasse 0xfa1"
        );
    }

    /// 006cc45c : l'acteur créé porte +0x310 nul, la machine d'état
    /// `0071ee64` est sautée — il reste immobile où qu'il soit.
    #[test]
    fn an_inactive_actor_never_walks() {
        let mut herd = herd(0x001, [3, 3], 7);
        // 006cc45c : `*(undefined1 *)(plVar2 + 0x62) = 0` à la création.
        herd.list[0].active = false;
        let before = herd.list[0].world;
        for step in 0..400 {
            herd.update(1_000 + step * 50);
        }
        assert_eq!(herd.list[0].direction, 0);
        assert_eq!(herd.list[0].world, before);
        // 006cc798 → 006cd254 : le porteur replacé reprend +0x310 = 1, puis
        // la queue de 006cc798 (0071ed54 puis 0071ed8c) le remet à l'arrêt.
        herd.activate(0, 30_000);
        assert!(herd.list[0].active);
        assert_eq!(herd.list[0].direction, 0);
        for step in 0..200 {
            herd.update(30_050 + step * 50);
        }
        assert_ne!(herd.list[0].world, before, "l'acteur actif repart");
    }

    #[test]
    fn only_a_guest_disappears_after_the_quest() {
        let mut herd = herd(1, [3, 3], 7);
        for id in 0..ACTORS as u32 {
            herd.list[0].actor = id;
            herd.activate(id, 1000);
            assert!(herd.list[0].visible());
            herd.retire_guest(id);
            assert_eq!(herd.list[0].visible(), id < 2);
        }
    }

    /// Grille de `W × H` cases et un acteur posé sur `cell`.
    fn herd(fill: u32, cell: [i32; 2], seed: u32) -> Herd {
        let mut cells = vec![fill; (W * H) as usize];
        cells[(cell[0] + W * cell[1]) as usize] = 0x001;
        Herd {
            cells,
            width: W,
            height: H,
            radius: 2,
            social_ms: 60000,
            rand: seed,
            last: None,
            list: vec![walker(cell)],
        }
    }

    /// 004e7784 cas 2 (research/187) : la position de Sid est écrite en clair
    /// par 0073cdfc, la marche de la direction 3 n'est posée que le temps de
    /// 0071ed54, puis 0071ed8c laisse l'arrêt avec `+0x320 = now`. Aucun pas
    /// n'est fait ensuite : le glissement venait de la direction restée en
    /// marche, que le client ne remettait pas à zéro.
    #[test]
    fn the_second_story_places_sid_without_sliding() {
        let size = 16;
        let mut herd = Herd {
            cells: vec![0x001_u32; (size * size) as usize],
            width: size,
            height: size,
            radius: 2,
            social_ms: 60_000,
            rand: 2,
            last: None,
            list: vec![walker([4, 4])],
        };
        // Sid marche avant le dialogue : 0071ed0c lui a posé une direction.
        herd.update(0);
        herd.update(4002);
        assert_ne!(herd.list[0].direction, 0, "Sid arrive en marchant");

        // 0071ed54(acteur 0, 3) après le 0073cdfc de (8, 7).
        herd.story_walk(0, 3, Some([8, 7]));
        assert_eq!(herd.list[0].cell, [8, 7]);
        assert_eq!(herd.list[0].direction, 3);
        assert_eq!(
            herd.list[0].animation, 1,
            "0071b45c : frame de marche de la direction 3"
        );

        // 0071ed8c(acteur 0, 1) : arrêt et horloge d'arrêt reposée.
        herd.story_stop(0, 5000);
        assert_eq!(herd.list[0].direction, 0);
        assert_eq!(
            herd.list[0].animation, 6,
            "frame d'arrêt de la direction quittée"
        );
        assert_eq!(herd.list[0].world, [24., 180.], "projection de (8, 7)");
        assert_eq!(herd.list[0].target, [0., 204.], "cible de la case (8, 8)");
        for step in 1..80 {
            herd.update(5000 + step * 50);
        }
        assert_eq!(
            herd.list[0].world,
            [24., 180.],
            "0071ee64 garde l'acteur sur place : plus de slide"
        );
        assert_eq!(herd.list[0].animation, 6);
    }

    /// 0071ee64 : sans direction (+0x2b8 nul), rien ne bouge avant 4001 ms.
    #[test]
    fn idle_walker_only_leaves_after_4001_ms() {
        let mut herd = herd(0x001, [4, 4], 2);
        herd.update(0);
        herd.update(4000);
        assert_eq!(herd.list[0].direction, 0);
        herd.update(4001);
        assert_ne!(herd.list[0].direction, 0, "0071ed0c doit poser +0x2b8");
        assert!((0..=4).contains(&herd.list[0].animation));
    }

    /// 00499958 : `0071ed54` (deux fois) puis `0071b7fc` ne touchent pas
    /// `+0x320` ; l'acteur arrêté repart au tick suivant dès que
    /// `now − +0x320` dépasse déjà `0xfa1`, sans attendre 4001 ms de plus.
    #[test]
    fn a_stop_keeps_the_idle_clock() {
        let mut herd = herd(0x001, [4, 4], 2);
        herd.update(0);
        herd.update(4001);
        assert_ne!(herd.list[0].direction, 0, "0071ed0c a choisi une direction");
        let started = herd.list[0].idle_since;
        assert_eq!(started, 4001, "0071ed0c pose +0x320 = maintenant");
        herd.stop(0, 9000);
        assert_eq!(herd.list[0].direction, 0, "0071ed54 remet +0x2b8 à zéro");
        assert_eq!(herd.list[0].idle_since, started, "+0x320 n'est pas touché");
        herd.update(9001);
        assert_ne!(herd.list[0].direction, 0);
    }

    /// research/209 : pendant la réplique de Sid, `update_holding` rend la
    /// position et la direction de l'acteur désigné inchangées, image après
    /// image.
    #[test]
    fn a_held_walker_keeps_its_stop_frame_beyond_idle_ms() {
        let mut herd = herd(0x001, [4, 4], 2);
        herd.update(0);
        herd.set_direction(0, 3);
        herd.story_stop(0, 0);
        let stop = animation(0, 3, herd.list[0].variant).unwrap() as usize;
        assert_eq!(herd.list[0].animation, stop);
        // 6 images depassent largement `IDLE_MS` (4001 ms) : la machine d'etat
        // ne doit pas rechoisir de direction pour l'acteur gele.
        for step in 0..6u64 {
            herd.update_holding(1000 + step * 1000, Some(0));
            assert_eq!(herd.list[0].animation, stop);
            assert_eq!(herd.list[0].direction, 0);
        }
    }

    #[test]
    fn a_held_walker_keeps_its_position_and_direction() {
        let mut herd = herd(0x001, [4, 4], 2);
        herd.update(0);
        herd.update(4001);
        let world = herd.list[0].world;
        let direction = herd.list[0].direction;
        for step in 0..5u64 {
            herd.update_holding(4002 + step * 1000, Some(0));
            assert_eq!(herd.list[0].world, world);
            assert_eq!(herd.list[0].direction, direction);
        }
    }

    /// 0071b508 : une seconde de marche, vitesse 0.6 pour l'acteur 0.
    #[test]
    fn a_step_follows_the_speed_table() {
        let mut herd = herd(0x001, [4, 4], 2);
        herd.update(0);
        herd.set_direction(0, 2);
        herd.set_target(0);
        let before = herd.list[0].world;
        let (moved, changed) = herd.advance(0, 1000);
        assert!(moved && changed);
        // +0x318 = 0,6 × 48 (DAT_01986848) et +0x31c = 0,6 × 24 par seconde.
        assert!((herd.list[0].world[0] - before[0] - 0.6 * 48.).abs() < 0.01);
        assert!((herd.list[0].world[1] - before[1] - 0.6 * 24.).abs() < 0.01);
    }

    /// 0071b508 : une case fermée colle la position sur la cible et rend 0.
    #[test]
    fn a_closed_cell_snaps_the_walker_on_its_target() {
        let mut herd = herd(BUSY, [4, 4], 2);
        herd.update(0);
        // Seule la case (5,4) est libre : direction 2.
        herd.cells[(5 + W * 4) as usize] = 0x001;
        herd.set_direction(0, 2);
        herd.set_target(0);
        let target = herd.list[0].target;
        // (6,4) reste fermée : le pas suivant est refusé.
        let (moved, _) = herd.advance(0, 1000);
        assert!(moved, "la case (5,4) est franchissable");
        herd.advance(0, 1000);
        assert_eq!(herd.list[0].world, target);
        assert_eq!(herd.list[0].cell, [5, 4]);
    }

    /// 0071ee64 : au-delà de +0x330 la marche s'arrête sur l'animation
    /// d'arrêt de la direction quittée.
    #[test]
    fn a_walk_ends_on_the_stop_animation() {
        let mut herd = herd(0x001, [4, 4], 2);
        herd.update(0);
        herd.set_direction(0, 2);
        herd.set_target(0);
        herd.list[0].idle_since = 0;
        herd.list[0].walk_ms = 8000;
        herd.update(8001);
        assert_eq!(herd.list[0].direction, 0);
        // 0071b45c : arrêt sur l'animation de la direction 2 quittée.
        assert_eq!(herd.list[0].animation, 5);
        // 0071b7fc : le tirage suivant retombe entre 8000 et 11999 ms.
        assert!((8000..12000).contains(&herd.list[0].walk_ms));
    }

    /// 0071bbb4 : à l'arrêt, jusqu'à dix tirages, deux cases libres dans
    /// l'axe testé ; la direction rendue suit celle qui vient d'être vue.
    #[test]
    fn a_direction_pick_walks_the_free_axis_and_returns_the_next_one() {
        // Grille ouverte, graine 2 : premier tirage de boucle modulo 4 = 0,
        // donc l'axe (x, y−1) est vérifié et la direction rendue vaut 1.
        let mut open = herd(0x001, [4, 4], 2);
        assert_eq!(open.choose(0, false), 1);
        // Seul l'axe (x, y+1) est libre : tirage 0 refusé, tirage 3 accepté
        // (direction 4, l'axe (x+1, y)).
        let mut right = herd(BUSY, [4, 4], 2);
        right.cells[(5 + W * 4) as usize] = 0x001;
        right.cells[(6 + W * 4) as usize] = 0x001;
        assert_eq!(right.choose(0, false), 4);
        // Aucun axe libre : le repli 0065d6cc n'est pas reproduit, 0 = arrêt.
        let mut closed = herd(BUSY, [4, 4], 2);
        assert_eq!(closed.choose(0, false), 0);
    }

    /// 0071ee64 et 0071c0fc : les deux acteurs activés (cas 0 et 1 de
    /// 005328a4) marchent, chacun depuis sa propre case, et chacun reste sur
    /// sa case : 0073c23c et 0071b508 n'écrivent pas la grille de collision.
    #[test]
    fn both_actors_walk_from_distinct_cells() {
        let mut herd = herd(0x001, [4, 4], 2);
        let mut second = walker([6, 4]);
        second.speed = 0.56;
        herd.list.push(second);
        herd.update(0);
        assert_eq!([herd.list[0].cell, herd.list[1].cell], [[4, 4], [6, 4]]);
        let mut now = 0;
        for _ in 0..60 {
            now += 100;
            herd.update(now);
        }
        assert_ne!(herd.list[0].cell, [4, 4], "l'acteur 0 a quitté sa case");
        assert_ne!(herd.list[1].cell, [6, 4], "l'acteur 1 a quitté sa case");
        assert_ne!(herd.list[0].cell, herd.list[1].cell);
        assert_ne!(herd.list[0].world, herd.list[1].world);
    }

    /// 00551f60 : chaque placement affiche le marcheur qu'il porte.
    #[test]
    fn a_placement_shows_the_walker_it_carries() {
        let mut herd = herd(0x001, [4, 4], 2);
        let mut second = walker([6, 4]);
        second.world = [-216., 204.];
        second.animation = 5;
        herd.list.push(second);
        assert_eq!(
            super::super::shown(&herd, Some(1), ([0., 0.], 0)),
            (herd.list[1].world, 5)
        );
        assert_eq!(
            super::super::shown(&herd, Some(0), ([9., 9.], 3)),
            (herd.list[0].world, 6)
        );
        // Un objet fixe n'a pas de marcheur : il garde sa pose.
        assert_eq!(
            super::super::shown(&herd, None, ([9., 9.], 3)),
            ([9., 9.], 3)
        );
    }

    /// 0071b84c, 0071b9b8 et 0071b910 : un autre acteur compte quand son
    /// horloge sociale (+0x2c8, 0071b970) a expiré et que son emprise 1 × 1
    /// recouvre la nôtre élargie du rayon 0xc1 = 2 (|dx| ≤ 2, |dy| ≤ 2).
    #[test]
    fn a_neighbour_is_counted_within_the_radius_and_its_social_clock() {
        let mut herd = herd(0x001, [4, 4], 2);
        let mut second = walker([6, 4]);
        second.direction = 2;
        herd.list.push(second);
        herd.update(0);
        // 0071b970 : à moins de 60 000 ms, l'autre n'est pas compté.
        assert_eq!(herd.neighbour(0, 1000, false), None);
        assert_eq!(herd.neighbour(0, 60_000, false), None);
        let now = 60_001;
        assert_eq!(herd.neighbour(0, now, false), Some(1));
        assert_eq!(herd.neighbour(0, now, true), Some(1));
        // 0071b9b8(param_1, 1) ne compte que les marcheurs.
        herd.list[1].direction = 0;
        assert_eq!(herd.neighbour(0, now, true), None);
        assert_eq!(herd.neighbour(0, now, false), Some(1));
        // 0071b910 : |dx| = 3 sort du rayon 2 + l'emprise 1.
        herd.list[1].cell = [7, 4];
        assert_eq!(herd.neighbour(0, now, false), None);
        // |dy| = 2 tient encore, |dy| = 3 non.
        herd.list[1].cell = [4, 6];
        assert_eq!(herd.neighbour(0, now, false), Some(1));
        herd.list[1].cell = [4, 7];
        assert_eq!(herd.neighbour(0, now, false), None);
        herd.list[1].cell = [5, 5];
        assert_eq!(herd.neighbour(0, now, false), Some(1));
    }

    /// 0071bbb4 et 0071b70c ne consultent que la grille (slot +0xf8 =
    /// 0071f2d8) : un acteur posé sur la case testée ne change ni la
    /// direction rendue ni la cible.
    #[test]
    fn direction_and_target_tests_ignore_the_other_actors() {
        let mut herd = herd(0x001, [4, 4], 2);
        // L'autre acteur occupe la case que 0071bbb4 vérifie en premier
        // (tirage 0 : (x, y−1) puis (x, y−2)) et celle de la cible.
        herd.list.push(walker([4, 3]));
        herd.list.push(walker([5, 4]));
        herd.update(0);
        assert_eq!(herd.choose(0, false), 1);
        herd.set_direction(0, 2);
        herd.set_target(0);
        assert_eq!(herd.list[0].target, herd.world_of([5, 4]));
    }

    /// 0071ee64 : un marcheur s'arrête quand la case voisine porte un autre
    /// marcheur (0071b9b8(param_1, 1)) dont l'horloge sociale a expiré
    /// (0071b970). Celle de l'acteur testé, fraîche, écarte la branche
    /// sociale : c'est bien le test de distance qui arrête le pas.
    #[test]
    fn a_walking_neighbour_stops_the_step() {
        let mut herd = herd(0x001, [4, 4], 2);
        let mut other = walker([5, 4]);
        other.direction = 2;
        herd.list.push(other);
        herd.update(0);
        herd.set_direction(0, 2);
        herd.list[0].idle_since = 0;
        herd.list[0].walk_ms = 100_000;
        herd.list[0].check_since = 0;
        herd.list[0].social_since = 60_000;
        herd.update(60_001);
        assert_eq!(herd.list[0].direction, 0, "0071b9b8 arrête le marcheur");
        assert_eq!(herd.list[0].check_since, 60_001);
        // Horloge de l'autre rafraîchie : 0071b970 le retire du compte.
        herd.list[1].social_since = 60_000;
        herd.list[0].direction = 2;
        herd.list[0].idle_since = 60_001;
        herd.list[0].check_since = 0;
        herd.list[0].walk_ms = 100_000;
        herd.update(70_000);
        assert_ne!(herd.list[0].direction, 0, "plus de voisin compté");
    }

    /// 0071e660 et 00721f44 : la branche sociale (0071ee64) arrête l'acteur
    /// sur l'animation d'attente `variante × 9 + 4`, remet +0x2c8 à
    /// maintenant et +0x330 par 0071b7fc.
    #[test]
    fn the_social_branch_greets_and_resets_the_social_clock() {
        let mut herd = herd(0x001, [4, 4], 2);
        let mut second = walker([5, 4]);
        second.direction = 2;
        herd.list.push(second);
        herd.update(0);
        herd.set_direction(0, 2);
        herd.list[0].variant = 1;
        herd.list[0].social_since = 0;
        // 60 000 ms écoulés et un voisin : la machine d'état est sautée.
        herd.list[0].idle_since = 59_000;
        herd.list[0].walk_ms = 60_000;
        herd.update(60_001);
        assert_eq!(herd.list[0].direction, 0, "0071b45c(param_1, 0)");
        assert_eq!(herd.list[0].animation, 13, "variante 1 × 9 + 4");
        assert_eq!(herd.list[0].social_since, 60_001);
        assert!((8000..12_000).contains(&herd.list[0].walk_ms));
        // Le tic suivant ne reprend pas la branche sociale : 0x2c8 est frais.
        let before = herd.list[0].social_since;
        herd.update(60_017);
        assert_eq!(herd.list[0].social_since, before);
    }

    /// 0071b910 : l'emprise de l'acteur (1 × 1, 0073b304) décalée d'une case
    /// sort du recouvrement, quelle que soit la direction.
    #[test]
    fn an_actor_keeps_its_one_cell_footprint() {
        assert_eq!(ACTOR_SIZE, [1, 1]);
        let mut herd = herd(0x001, [4, 4], 2);
        herd.list.push(walker([4, 5]));
        let now = 60_001;
        herd.update(0);
        assert!(herd.overlaps(0, 1));
        herd.list[1].cell = [4, 6];
        assert!(herd.overlaps(0, 1), "|dy| = 2 est encore dans le rayon");
        herd.list[1].cell = [4, 7];
        assert!(!herd.overlaps(0, 1));
        let _ = now;
    }

    /// Grille réelle du cache : 004bba68 ouvre 7 × 7, pose les objets, puis
    /// 004c743c rouvre chaque parcelle sur 7 × 14 (modèle (99,0), +0xe4 = 1).
    /// Les origines 006cc798 de Sid (acteur 0, slot 5, 46_005) en (10,7) et de
    /// Manny (acteur 1, slot 3, 46_003) en (4,13) sont alors libres (0x001) et
    /// 0071f2d8 les déclare franchissables : le premier 0071ee64 ne lance ni
    /// 0065d4f0 ni 0073c23c. 006cc798 → 006cd254 → 0073cdfc pose le monde à
    /// `project(case)` pour les deux ; les deux gardent leur arrêt d'origine
    /// (anim 6 dir 3 pour Sid, anim 5 dir 2 pour Manny) et 0071b7f4 remplace
    /// la cible par la voisine franchissable.
    #[test]
    fn actors_stay_on_their_free_origins_once_parcels_expand_to_y13() {
        const S: i32 = 14;
        let mut cells = vec![0x401_u32; (S * S) as usize];
        for x in 0..=7 {
            cells[(x + S * 6) as usize] = 0x802;
        }
        for x in 8..=13 {
            cells[(x + S * 6) as usize] = 0x001;
        }
        for y in 3..=5 {
            cells[(4 + S * y) as usize] = 0x46;
        }
        // 004bba68 : 7 × 7 par parcelle (les objets ci-dessus sont posés
        // après cette passe).
        let release = |cells: &mut Vec<u32>, width: i32, height: i32| {
            for (px, py) in [(0, 0), (7, 0)] {
                for y in py..py + height {
                    for x in px..px + width {
                        let i = (x + S * y) as usize;
                        cells[i] = (cells[i] & !0x400).max(1);
                    }
                }
            }
        };
        let mut closed = cells.clone();
        release(&mut closed, 7, 7);
        // État d'avant 004c743c : (10,7) et (4,13) sont hors parcelle, donc
        // 0065d4f0 y rendait (10,6) et (4,6).
        let grid = Grid::new(S, S, closed).unwrap();
        let probe = Rect {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        };
        assert_eq!(
            grid.first_free(
                Rect {
                    x: 10,
                    y: 7,
                    ..probe
                },
                reborn_core::village::Mask::Override(0x6f4),
                100
            ),
            Some((10, 6))
        );
        assert_eq!(
            grid.first_free(
                Rect {
                    x: 4,
                    y: 13,
                    ..probe
                },
                reborn_core::village::Mask::Override(0x6f4),
                100
            ),
            Some((4, 6))
        );
        // 004c743c : 7 × 14, après les objets.
        release(&mut cells, 7, 14);
        assert_eq!(cells[(10 + S * 7) as usize], 0x001);
        assert_eq!(cells[(4 + S * 13) as usize], 0x001);
        let origins = [[10, 7], [4, 13]];
        let slots = [5_u16, 3];
        let dirs = [3_u32, 2];
        let mut list = Vec::new();
        for (index, &origin) in origins.iter().enumerate() {
            let found = search(&cells, S, S, origin, SEARCH_MASK).unwrap();
            assert_eq!(found, origin, "0065d37c rend l'origine libre");
            let mut w = walker(found);
            w.slot = slots[index];
            w.world = super::super::GRID
                .project([found[0] as f32, found[1] as f32])
                .map(|v| v as f32);
            w.target = cell_target(found);
            let neighbour = match dirs[index] {
                3 => [found[0], found[1] + 1],
                _ => [found[0] + 1, found[1]],
            };
            if passable(cells[(neighbour[0] + S * neighbour[1]) as usize]) {
                w.target = cell_target(neighbour);
            }
            w.animation = usize::try_from(animation(0, dirs[index], 0).unwrap()).unwrap();
            w.speed = SPEEDS[index].unwrap();
            list.push(w);
        }
        let mut herd = Herd {
            cells,
            width: S,
            height: S,
            radius: 2,
            social_ms: 60_000,
            rand: 0,
            last: None,
            list,
        };
        herd.update(0);
        // Sid : (10,7) reste, monde project(10,7) = (72,204), arrêt dir 3 →
        // anim 6, cible (10,8) = (48,228).
        assert_eq!(herd.list[0].cell, [10, 7]);
        assert_eq!(herd.list[0].world, [72., 204.]);
        assert_eq!(herd.list[0].animation, 6);
        assert_eq!(herd.list[0].direction, 0);
        assert_eq!(herd.list[0].target, [48., 228.]);
        // Manny : (4,13) reste, monde project(4,13) = (-216,204), arrêt
        // dir 2 → anim 5, cible (5,13) = (-192,228).
        assert_eq!(herd.list[1].cell, [4, 13]);
        assert_eq!(herd.list[1].world, [-216., 204.]);
        assert_eq!(herd.list[1].animation, 5);
        assert_eq!(herd.list[1].direction, 0);
        assert_eq!(herd.list[1].target, [-192., 228.]);
        // La route et le mur gardent leur masque après 004c743c.
        assert_eq!(herd.cell_value([4, 6]), 0x802);
        assert_eq!(herd.cell_value([4, 4]), 0x46);
        assert_eq!(herd.cell_value([10, 6]), 0x001);
    }

    /// 0071b508 et 0071b70c : la table direction → (dx,dy) de la case et son
    /// équivalent écran (`screen` garde y vers le bas, 00869bcc).
    /// Haut-droite est la direction 4 = (x+1, y−1), pas y+1.
    #[test]
    fn screen_frame_directions_follow_the_projection() {
        let expected = [
            (1_u32, [-1, 0], [-1.0_f32, -1.0_f32]),
            (2, [1, 0], [1.0, 1.0]),
            (3, [0, 1], [-1.0, 1.0]),
            (4, [0, -1], [1.0, -1.0]),
        ];
        for (dir, next_delta, screen_sign) in expected {
            let mut herd = herd(0x001, [4, 4], 2);
            herd.list[0].world = cell_target([4, 4]);
            herd.list[0].target = cell_target([4, 4]);
            herd.update(0);
            herd.set_direction(0, dir);
            herd.set_target(0);
            assert_eq!(
                herd.next_cell(0),
                Some([4 + next_delta[0], 4 + next_delta[1]]),
                "direction {dir}"
            );
            let before = herd.list[0].world;
            let (moved, _) = herd.advance(0, 1000);
            assert!(moved, "direction {dir}");
            let delta = [
                herd.list[0].world[0] - before[0],
                herd.list[0].world[1] - before[1],
            ];
            assert!(delta[0] * screen_sign[0] > 0., "direction {dir} x");
            assert!(delta[1] * screen_sign[1] > 0., "direction {dir} y");
        }
        // L'axe y+1 est bas-gauche (direction 3), pas haut-droite.
        assert_eq!(animation(4, 0, 0), Some(2));
        assert_eq!(animation(3, 0, 0), Some(1));
    }

    /// 0071e1f8 (3 constructeurs) puis deux passages de 006cc798 (deux
    /// 0071ed8c par acteur actif) : onze tirages avant le premier 0071bbb4.
    #[test]
    fn load_consumes_eleven_draws_before_the_first_direction() {
        let mut manual = 2_u32;
        let mut all = Vec::new();
        for _ in 0..11 {
            all.push(draw(&mut manual));
        }
        let mut state = 2_u32;
        let walks = load_walks(&mut state);
        assert_eq!(state, manual);
        assert_eq!(walks[0], WALK_MS + u64::from(all[8] % WALK_JITTER));
        assert_eq!(walks[1], WALK_MS + u64::from(all[10] % WALK_JITTER));
        assert_eq!(walks[2], 0);
    }
}
