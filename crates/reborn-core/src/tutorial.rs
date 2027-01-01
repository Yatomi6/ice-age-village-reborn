//! File de première ouverture 006f9fc8. Sources dans research/80.
//! Les événements sont ceux du gestionnaire après contrôles métier.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stage {
    Tools,
    Shop,
    Market,
    Placement,
    HabitatDelay(u64),
    Animal,
    AnimalPanel,
    AnimalUpdate,
    AnimalDelay(u64),
    OutsideCases,
    Exhausted,
}

impl Stage {
    // 006faf2c et 006fb418, tables 01673320 et 016733bc.
    pub fn expected(self) -> Option<i32> {
        Some(match self {
            Self::Tools => 0,
            Self::Shop => 1,
            Self::Market => 2,
            Self::Placement => 3,
            Self::HabitatDelay(_) | Self::AnimalDelay(_) => 22,
            Self::Animal => 4,
            Self::AnimalPanel => 5,
            Self::AnimalUpdate => 7,
            Self::OutsideCases | Self::Exhausted => return None,
        })
    }

    /// 006f7164 puis 006faf54 ou 006fb440. Le code 22 est comparé
    /// après le dernier cas. Il n'exécute aucun cas supplémentaire.
    pub fn notify(self, event: i32, now: u64) -> Option<Self> {
        if self.expected()? != event {
            return None;
        }
        Some(match self {
            Self::Tools => Self::Shop,
            Self::Shop => Self::Market,
            Self::Market => Self::Placement,
            Self::Placement => Self::HabitatDelay(now),
            Self::Animal => Self::AnimalPanel,
            Self::AnimalPanel => Self::AnimalUpdate,
            Self::AnimalUpdate => Self::AnimalDelay(now),
            Self::HabitatDelay(_) | Self::AnimalDelay(_) => Self::OutsideCases,
            _ => return None,
        })
    }

    /// 006faed4, 006fb360. Le second objet lance son dernier cas
    /// dès sa mise à jour au compteur 3.
    pub fn update(self, now: u64) -> Self {
        match self {
            Self::HabitatDelay(t) if now.wrapping_sub(t) > 1000 => Self::Animal,
            Self::AnimalUpdate => Self::AnimalDelay(now),
            Self::AnimalDelay(t) if now.wrapping_sub(t) > 1000 => Self::Exhausted,
            _ => self,
        }
    }

    /// Fiches directement acceptées hors exception de type et hors monde.
    /// 006fb1b0 et 006fb760. Un clic autorisé ne valide pas un achat.
    pub fn accepts_widget(self, panel: i32, widget: i32, drawer_open: bool) -> bool {
        match self {
            Self::Tools | Self::Shop if (panel, widget) == (0, 79) => !drawer_open,
            Self::Shop => (panel, widget) == (0, 87),
            Self::Market => (panel, widget) == (19, 32),
            Self::AnimalPanel => (panel, widget) == (6, 3),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::static_map_creates;
    use super::Stage::*;

    /// 004bba68, 004bc028–004bc144 : filtre de création de la carte statique.
    /// Le bit 0 de `param_3` ouvre le filtre ; `param_6` choisit le seuil.
    #[test]
    fn static_map_creation_filter_uses_the_four_thresholds() {
        // 004c4278 sans carte sauvegardée : param_3 nul, aucun test.
        assert!(static_map_creates(0, -1, false, 0x63, 4, 3));
        assert!(static_map_creates(0, 41, false, 0x63, 0, 0));
        // 004bc028–004bc144 : hors grille (0073da58) ou modèle 0x10063.
        assert!(static_map_creates(1, 41, true, 0x63, 4, 3));
        assert!(static_map_creates(1, 41, false, 0x10063, 4, 3));
        // Seuils : 41, 55, 69 puis 97, x > seuil ou y > seuil.
        for (seuil, cote) in [(1, 41), (2, 55), (3, 69), (4, 97)] {
            assert!(!static_map_creates(1, seuil, false, 0x63, cote, cote));
            assert!(static_map_creates(1, seuil, false, 0x63, cote + 1, cote));
            assert!(static_map_creates(1, seuil, false, 0x63, cote, cote + 1));
        }
        // Valeur hors 1..4 : la table 01658be0 ne crée rien.
        for seuil in [-1, 0, 5] {
            assert!(!static_map_creates(1, seuil, false, 0x63, 90, 90));
        }
    }

    #[test]
    fn first_queue_requires_confirmed_actions_and_both_delays() {
        assert_eq!(Tools.notify(1, 0), None);
        let shop = Tools.notify(0, 0).unwrap();
        assert!(!shop.accepts_widget(0, 79, true));
        let market = shop.notify(1, 1).unwrap();
        assert!(market.accepts_widget(19, 32, false));
        assert!(!market.accepts_widget(19, 37, false));
        assert_eq!(market.update(9999), market);
        assert_eq!(market.notify(3, 10), None);
        let wait = market.notify(2, 10).unwrap().notify(3, 12).unwrap();
        assert_eq!(wait.update(1012), wait);
        let animal = wait.update(1013);
        assert_eq!(animal, Animal);
        let panel = animal.notify(4, 1100).unwrap();
        assert!(panel.accepts_widget(6, 3, false));
        let next = panel.notify(5, 1200).unwrap();
        let last = next.update(1250);
        assert_eq!(next.notify(7, 1250), Some(last));
        assert_eq!(last.update(2250), last);
        assert_eq!(last.update(2251), Exhausted);
        assert_eq!(Exhausted.expected(), None);
    }
}

/// 00665054, 0073b304 et 0073b570, option nulle. Table 01665c40.
fn collision(model: &reborn_formats::tables::ElementDef) -> Option<u32> {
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

/// Côté de la grille : `0x487fc4` et `0x48c754` construisent 0065bd30 avec 98
/// deux fois (research/97).
pub const CELLS: i32 = 98;

/// 004bba68, branche `param_4 & 1 == 0` : décide si un objet de la carte
/// statique est créé. `param_3` porte le bit de filtre, `param_6` le seuil
/// (`1` → 41, `2` → 55, `3` → 69, `4` → 97). Hors de ces quatre valeurs,
/// aucun objet n'est créé. `hors_grille` est le retour de 0073da58
/// (0065d268, empreinte de 1 × 1) et `modele` le champ `+0x30` du modèle
/// (00683f84) : `0x10063` force la création, comme l'absence de filtre.
/// Source : 004bba68, 004bc028–004bc144 ; [127](research/127-h1-emplacement.md).
pub fn static_map_creates(
    param_3: u32,
    param_6: i32,
    hors_grille: bool,
    modele: i32,
    x: i32,
    y: i32,
) -> bool {
    if param_3 & 1 == 0 || hors_grille || modele == 0x10063 {
        return true;
    }
    match param_6 {
        1 => x > 41 || y > 41,
        2 => x > 55 || y > 55,
        3 => x > 69 || y > 69,
        4 => x > 97 || y > 97,
        _ => false,
    }
}

/// 004d5868, 004d68c0 et 004bba68. Profil start.data, sans retournement.
/// Ne consomme aucune monnaie et ne modifie pas le village. Le filtre de
/// création est celui du chargement d'un profil neuf (004c4278) sans carte
/// sauvegardée : `param_3` nul, donc aucune exclusion.
pub fn first_habitat_anchor(
    map: &reborn_formats::village::Village,
    models: &[reborn_formats::tables::ElementDef],
    target: &reborn_formats::tables::ElementDef,
    [x, y]: [i32; 2],
) -> Option<(i32, i32)> {
    first_habitat_anchor_filtered(map, models, target, [x, y], 0, -1)
}

/// Même chaîne, avec les deux arguments du filtre de 004bba68 : `param_3`
/// (bit 0 = filtre actif) et `param_6` (seuil de 004c4278 : 41, 55, 69 ou
/// 97). La branche filtrée de 004c4278 n'est prise que si la carte
/// sauvegardée (IceAgeMap) est lue ; `param_6` vaut alors `[UI+0xa14]`,
/// écrit par 00667184 avec 2, 3 ou 4.
pub fn first_habitat_anchor_filtered(
    map: &reborn_formats::village::Village,
    models: &[reborn_formats::tables::ElementDef],
    target: &reborn_formats::tables::ElementDef,
    [x, y]: [i32; 2],
    param_3: u32,
    param_6: i32,
) -> Option<(i32, i32)> {
    use crate::village::{Grid, Mask, Rect};
    if target.type_ != 0 || map.objects.iter().any(|o| o.name == target.name) {
        return None;
    }
    // 0048c754 et 0065bdbc
    let mut grid = Grid::new(CELLS, CELLS, vec![0x401; (CELLS * CELLS) as usize])?;
    // 004bba68, boucle des parcelles : `0065cf68(grille, x, y, 7, 7, 0x400)`.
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
    // 004c743c (appelée par 00536708, 005060c8 et 00537514) reprend chaque
    // marqueur `land_lock` laissé par 004bba68 avec `+0xe4 = 1` et libère le
    // bit 0x400 avec l'empreinte du modèle (99,0) : `0065cf68(grille, x, y,
    // modèle+0x13c = 7, modèle+0x13a = 14, 0x400)` (0068455c, research 126).
    // La parcelle ouverte descend donc jusqu'à `y + 13`, pas `y + 6`.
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
    let footprint = |x, y, m: &reborn_formats::tables::ElementDef| Rect {
        x,
        y,
        width: u32::from(m.height),
        height: u32::from(m.width),
    };
    for object in &map.objects {
        // 00683f84 : un modèle inconnu laisse l'objet de côté.
        let Some(model) = models.iter().find(|m| m.name == object.name) else {
            continue;
        };
        // 004bc028–004bc144 : hors grille (0073da58 sur 1 × 1), type du
        // modèle (+0x30) puis aiguillage du seuil.
        let hors_grille = object.x < 0 || object.y < 0 || object.x >= CELLS || object.y >= CELLS;
        let modele = i32::from(model.type_) | (i32::from(model.subtype) << 16);
        if !static_map_creates(param_3, param_6, hors_grille, modele, object.x, object.y) {
            continue;
        }
        grid.occupy(footprint(object.x, object.y, model), collision(model)?);
    }
    let mut rect = footprint(x, y, target);
    let bits = collision(target)?;
    let (x, y) = grid.market_anchor(rect, Mask::Object(bits))?;
    rect.x = x;
    rect.y = y;
    grid.can_place(rect, bits).then_some((x, y))
}

/// 0070bd80 puis 00709fec, pour +ec ≤ 4 (research/81).
/// L'appelant doit avoir confirmé l'entrée dans 0070bd80.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlacementClock {
    BeforeCamera(i64),
    BeforeEffect(i64),
    Playing,
}

impl PlacementClock {
    pub fn armed() -> Self {
        Self::BeforeCamera(300)
    }

    /// Les deux tests précèdent la soustraction du delta UI+cc0.
    /// La fin de l'effet reste à vérifier séparément par 00856934.
    pub fn advance(self, delta_ms: u32) -> Self {
        let dt = i64::from(delta_ms);
        match self {
            Self::BeforeCamera(n) if n < 0 => Self::BeforeEffect(1000 - dt),
            Self::BeforeCamera(n) => Self::BeforeCamera(n - dt),
            Self::BeforeEffect(n) if n < 0 => Self::Playing,
            Self::BeforeEffect(n) => Self::BeforeEffect(n - dt),
            Self::Playing => self,
        }
    }
}

/// 004d5a1c (LAB_004d68c0) → 006f0a28 : la croix est le bouton 2 du panneau
/// de pose (24_004). L'option 2, qui remplace ses frames normales 61/323 par
/// la frame grisée 399, est ajoutée quand le pas courant n'est pas un
/// LiveOpsTutorialStep (vtable 01933520) et UI+0xa30 == 0. UI+a30 passe à 1
/// à la sortie de la file initiale (006f6aac, research/82) : la pose libre
/// garde la croix active (frame 61). `ui_a30` vrai = tutoriel terminé.
pub const PLACEMENT_CROSS_FRAME: usize = 61;
pub const PLACEMENT_CROSS_DISABLED_FRAME: usize = 399;

pub fn placement_cancel_frame(ui_a30: bool, liveops_step: bool) -> usize {
    if liveops_step || ui_a30 {
        PLACEMENT_CROSS_FRAME
    } else {
        PLACEMENT_CROSS_DISABLED_FRAME
    }
}

/// 006f0d04 / 006642c0 : zone d'appui d'un bouton du panneau de pose,
/// centrée sur son origine avec une marge de 2 px. Les frames 61 (active) et
/// 399 (grisée) ont les mêmes bornes (-32, -34, 67, 68) : la géométrie de la
/// zone ne dépend pas de la disponibilité, seul le clic actif la consulte.
pub fn placement_button_hit(origin: [f32; 2], size: [f32; 2], point: [f32; 2]) -> bool {
    let half = [(size[0] as i32 >> 1) as f32, (size[1] as i32 >> 1) as f32];
    let delta = [
        point[0] - origin[0] + half[0],
        point[1] - origin[1] + half[1],
    ];
    (-2.0..=size[0] + 2.0).contains(&delta[0]) && (-2.0..=size[1] + 2.0).contains(&delta[1])
}

#[test]
fn placement_cross_is_disabled_in_guided_tutorial_and_available_free() {
    // Pose guidée : tutoriel initial en cours (UI+a30 == 0), pas LiveOps.
    assert_eq!(placement_cancel_frame(false, false), 399);
    // Pose libre hors tutoriel (UI+a30 == 1).
    assert_eq!(placement_cancel_frame(true, false), 61);
    // Pas LiveOps : la croix reste active même avec UI+a30 == 0.
    assert_eq!(placement_cancel_frame(false, true), 61);
    // Zone identique pour les deux frames : centre et marge de 2 px.
    let size = [67., 68.];
    assert!(placement_button_hit([100., 200.], size, [100., 200.]));
    assert!(placement_button_hit([100., 200.], size, [65., 164.]));
    assert!(placement_button_hit([100., 200.], size, [136., 236.]));
    assert!(!placement_button_hit([100., 200.], size, [64., 200.]));
    assert!(!placement_button_hit([100., 200.], size, [100., 237.]));
}

#[test]
fn placement_checks_previous_value_and_charges_transition_tick_once() {
    use PlacementClock::*;
    let state = PlacementClock::armed().advance(300);
    assert_eq!(state, BeforeCamera(0));
    let state = state.advance(1);
    assert_eq!(state, BeforeCamera(-1));
    let state = state.advance(20).advance(980);
    assert_eq!(state, BeforeEffect(0));
    assert_eq!(state.advance(1), BeforeEffect(-1));
    assert_eq!(state.advance(1).advance(0), Playing);
}

/// 0048cf6c → 00834d80 → 0080834c, profil hors ligne de research/82.
/// Prix lus dans 21_002 et 21_000. Aucune écriture de sauvegarde.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FirstFamily {
    pub stage: Stage,
    coins: i64,
    marker_threshold: u16,
    marker_override: u32,
    offer: i64,
    habitat: i64,
    companion: i64,
    effects: [u64; 2],
    pending: Option<(PlacementClock, u64)>,
}

impl FirstFamily {
    pub fn from_market(
        offer: &reborn_formats::tables::ShopEntry,
        settings: &[reborn_formats::tables::IndexedFloat],
        effects: [u64; 2],
    ) -> Option<Self> {
        use reborn_formats::shop::{effective_shop_price, family_member_price};
        if offer.flags != 0 || offer.name != "ani_sloth" || effects.contains(&0) {
            return None;
        }
        let setting = |key| {
            settings
                .iter()
                .find(|r| r.index == key)
                .map(|r| r.value)
                .filter(|v| v.is_finite())
        };
        let discounts = [setting(798)?, setting(799)?, setting(800)?];
        let base = effective_shop_price(offer.price, offer.price2, 100.);
        let companion = family_member_price(base, 1, &discounts, 0);
        if companion < 0 {
            return None;
        }
        Some(Self {
            stage: Stage::Market,
            // 0080834c, profil neuf : premier solde lu par 00808484 = 5000
            // (research/82, exécution isolée du binaire local).
            coins: 5000,
            marker_threshold: offer.category,
            marker_override: offer.field_44,
            offer: base,
            habitat: i64::from(offer.price),
            companion,
            effects,
            pending: None,
        })
    }
    /// Modèle `21_001` de la famille du tutoriel : `from_market` n'accepte que
    /// l'offre `ani_sloth` de `21_002`.
    pub fn species(&self) -> &'static str {
        "ani_sloth"
    }
    /// 006022d4 and 005bea58, the prices used by this first-family profile.
    pub fn prices(&self) -> [i64; 2] {
        [self.habitat, self.companion]
    }
    /// P19, fiches 150–152 du profil neuf (research/98-soldes).
    /// Seules les pièces changent pendant les deux achats guidés.
    pub fn market_balances(&self) -> [i64; 3] {
        [self.coins, 20, 0]
    }
    /// 00606104–58, offre normale du profil neuf (research/98-marqueur).
    pub fn market_marker(&self, level: u16, unseen: bool) -> bool {
        unseen
            && ((self.marker_threshold != 0 && level >= self.marker_threshold)
                || self.marker_override != 0)
    }
    pub fn coins(&self) -> i64 {
        self.coins
    }
    pub fn busy(&self) -> bool {
        self.pending.is_some()
    }
    pub fn choose(&mut self, now: u64) -> bool {
        if self.stage != Stage::Market || self.coins < self.offer {
            return false;
        }
        let Some(next) = self.stage.notify(2, now) else {
            return false;
        };
        self.stage = next;
        true
    }
    pub fn confirm(&mut self, now: u64) -> bool {
        if self.busy() {
            return false;
        }
        match self.stage {
            Stage::Placement if self.coins >= self.offer && self.coins >= self.habitat => {}
            Stage::AnimalPanel if self.coins >= self.companion => self.coins -= self.companion,
            _ => return false,
        }
        self.pending = Some((PlacementClock::armed(), now));
        true
    }
    pub fn select_habitat(&mut self, now: u64) -> bool {
        if self.stage != Stage::Animal {
            return false;
        }
        let Some(next) = self.stage.notify(4, now) else {
            return false;
        };
        self.stage = next;
        true
    }
    pub fn update(&mut self, now: u64) {
        let Some((clock, start)) = self.pending else {
            self.stage = self.stage.update(now);
            return;
        };
        let Some(age) = now.checked_sub(start) else {
            return;
        };
        if clock == PlacementClock::Playing {
            let second = self.stage == Stage::AnimalPanel;
            if age >= self.effects[usize::from(second)] {
                if let Some(next) = self.stage.notify(if second { 5 } else { 3 }, now) {
                    self.stage = next;
                    self.pending = None;
                }
            }
        } else if let Ok(delta) = u32::try_from(age) {
            let next = clock.advance(delta);
            if next == PlacementClock::Playing && self.stage == Stage::Placement {
                self.coins -= self.habitat;
            }
            self.pending = Some((next, now));
        }
    }
    /// 0070a4ec, après le premier compteur et avant le début de l'effet.
    pub fn framing_purchase(&self) -> bool {
        matches!(self.pending, Some((PlacementClock::BeforeEffect(_), _)))
    }

    pub fn effect(&self, now: u64) -> Option<(usize, u64)> {
        let (PlacementClock::Playing, start) = self.pending? else {
            return None;
        };
        Some((
            if self.stage == Stage::Placement { 2 } else { 7 },
            now.checked_sub(start)?,
        ))
    }
}

#[test]
fn first_family_debits_once_at_each_native_gate() {
    use Stage::*;
    let mut f = FirstFamily {
        stage: Market,
        coins: 17,
        marker_threshold: 1,
        marker_override: 0,
        offer: 10,
        habitat: 10,
        companion: 7,
        effects: [31, 59],
        pending: None,
    };
    assert!(f.market_marker(1, true));
    assert!(!f.market_marker(0, true));
    assert!(!f.market_marker(1, false));
    assert!(!f.confirm(0));
    assert!(f.choose(0));
    assert!(f.confirm(0));
    assert!(!f.confirm(0));
    f.update(301);
    assert!(!f.framing_purchase());
    f.update(1302);
    assert!(f.framing_purchase());
    assert_eq!(f.market_balances(), [17, 20, 0]);
    f.update(1303);
    assert!(!f.framing_purchase());
    assert_eq!(f.market_balances(), [7, 20, 0]);
    f.update(1333);
    assert_eq!(f.stage, Placement);
    f.update(1334);
    assert_eq!(f.stage, HabitatDelay(1334));
    f.update(2334);
    assert!(!f.select_habitat(2334));
    f.update(2335);
    assert!(f.select_habitat(2335));
    assert!(f.confirm(2335));
    assert_eq!(f.market_balances(), [0, 20, 0]);
    assert!(!f.confirm(2336));
    f.update(2636);
    f.update(3637);
    f.update(3638);
    f.update(3696);
    assert_eq!(f.stage, AnimalPanel);
    f.update(3697);
    assert_eq!(f.stage, AnimalUpdate);
    f.update(3698);
    f.update(4698);
    assert_eq!(f.stage, AnimalDelay(3698));
    f.update(4699);
    assert_eq!(f.stage, Exhausted);
}

// Sortie du tutoriel et second dialogue (research/99).
// 004cc21c pose UI+11ff6 quand le niveau est < 2 ; 004aca24 accorde
// alors 1 XP a la file de panneaux dont P0 est au sommet.
pub const TUTORIAL_EXIT_XP: u64 = 1;
pub const LEVEL_UP_PANEL: i32 = 0xb;
pub const SECOND_STORY_WAIT_MS: u64 = 1000;
/// Arguments de 0065bfd0(8, 7) et 0065c000(8, 7) pour 0073cdfc.
pub const SECOND_STORY_POSITION_ACTOR0: [i32; 2] = [8, 7];
/// Directions passees a 0071ed54 pour les acteurs 0 puis 1.
pub const SECOND_STORY_DIRECTIONS: [i32; 2] = [3, 2];
/// 006f36cc : type 4, fond 303, cotes alternes 1/0 (research/84, 99).
pub const SECOND_STORY_DIALOGUE_TYPE: i32 = 4;
pub const SECOND_STORY_BACKGROUND: i32 = 303;
pub const SECOND_STORY_LINES: [(&str, usize); 7] = [
    ("Dialog_NewStoryDialog_2_1", 1),
    ("Dialog_NewStoryDialog_2_2", 0),
    ("Dialog_NewStoryDialog_2_3", 1),
    ("Dialog_NewStoryDialog_2_4", 0),
    ("Dialog_NewStoryDialog_2_6", 1),
    ("Dialog_NewStoryDialog_2_7", 0),
    ("Dialog_NewStoryDialog_2_8", 1),
];

/// 004e7784, branche niveau 2 : attente, puis sept repliques.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SecondDialogue {
    Waiting,
    Lines { shown: u8 },
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SecondStory {
    since: u64,
    skip: bool,
    ui_17f2: bool,
    state: SecondDialogue,
}

impl SecondStory {
    /// 004e7784 ne traite ce bloc que pour le niveau 2.
    /// skip = UI+0xb34 != 0 ; ui_17f2 = UI+0x17f2 != 0 (queue commune).
    pub fn open(now: u64, level: u32, skip: bool, ui_17f2: bool) -> Option<Self> {
        if level != 2 {
            return None;
        }
        Some(Self {
            since: now,
            skip,
            ui_17f2,
            state: SecondDialogue::Waiting,
        })
    }

    /// 006f3dfc + 006f3c24(1000) : l'attente finit apres 1000 ms.
    /// Avec UI+0xb34, on passe directement a la liberation de la file.
    pub fn update(&mut self, now: u64) {
        if self.state == SecondDialogue::Waiting
            && now >= self.since.saturating_add(SECOND_STORY_WAIT_MS)
        {
            self.state = if self.skip {
                SecondDialogue::Done
            } else {
                SecondDialogue::Lines { shown: 0 }
            };
        }
    }

    pub fn state(&self) -> SecondDialogue {
        self.state
    }

    pub fn lines(&self) -> &'static [(&'static str, usize)] {
        &SECOND_STORY_LINES
    }

    /// Active la replique affichee (006f56ac) ; la septieme termine la file.
    pub fn activate_line(&mut self) -> bool {
        let SecondDialogue::Lines { shown } = self.state else {
            return false;
        };
        self.state = if usize::from(shown) + 1 >= SECOND_STORY_LINES.len() {
            SecondDialogue::Done
        } else {
            SecondDialogue::Lines { shown: shown + 1 }
        };
        true
    }

    pub fn done(&self) -> bool {
        self.state == SecondDialogue::Done
    }

    /// Queue commune 003f6a98 : 0050b734(UI, 2, 0) si UI+0x17f2 == 0.
    pub fn calls_level_step_tail(&self) -> bool {
        self.done() && !self.ui_17f2
    }
}

/// Chaine 006f6aac -> 004cc21c -> 004a9328 -> 00510318 -> 00526f88
/// -> 004bcc38(0xb) -> 004d1858 -> 004e7784.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TutorialExit {
    XpArmed,
    LevelUpPanel,
    LevelUpClosing,
    SecondStory(SecondStory),
    Done,
}

impl TutorialExit {
    /// 006f6aac + 004cc21c : UI+11ff6 n'est arme que si le gestionnaire
    /// existe et que le niveau est inferieur a 2.
    pub fn at_queue_exhausted(has_manager: bool, level: u32) -> Self {
        if has_manager && level < 2 {
            Self::XpArmed
        } else {
            Self::Done
        }
    }

    /// 004aca24 : P0 au sommet, UI+11ff6 et bit 1 de UI+0xcd1.
    /// L'appel 00510318(UI, 1, 1) passe le niveau a 2 et ouvre P0xb.
    pub fn award_exit_xp(
        &mut self,
        top_panel: Option<i32>,
        cd1_bit1: bool,
        game: &mut crate::Game,
    ) -> bool {
        if *self != Self::XpArmed || top_panel != Some(0) || !cd1_bit1 {
            return false;
        }
        game.add_xp(TUTORIAL_EXIT_XP);
        if game.level >= 2 {
            *self = Self::LevelUpPanel;
            return true;
        }
        false
    }

    /// 004bcc38(UI, 0xb) pose UI+0xabe = 0x100.
    pub fn close_panel(&mut self, panel: i32) -> bool {
        if *self == Self::LevelUpPanel && panel == LEVEL_UP_PANEL {
            *self = Self::LevelUpClosing;
            return true;
        }
        false
    }

    /// Handler de fermeture UI (004d1708 et equivalents) -> 004d1858.
    pub fn after_level_panel_close(
        &mut self,
        now: u64,
        skip_flag_b34: bool,
        ui_17f2: bool,
    ) -> bool {
        if *self != Self::LevelUpClosing {
            return false;
        }
        let Some(story) = SecondStory::open(now, 2, skip_flag_b34, ui_17f2) else {
            return false;
        };
        *self = Self::SecondStory(story);
        true
    }

    pub fn second_story(&self) -> Option<&SecondStory> {
        match self {
            Self::SecondStory(story) => Some(story),
            _ => None,
        }
    }

    pub fn second_story_mut(&mut self) -> Option<&mut SecondStory> {
        match self {
            Self::SecondStory(story) => Some(story),
            _ => None,
        }
    }
}

#[test]
fn tutorial_exit_level_up_opens_panel_then_second_story() {
    use reborn_formats::village::Village;
    let mut game = crate::Game::new(&Village {
        bounds: [0, 0, 10, 10],
        plots: vec![],
        objects: vec![],
    });
    assert!(game.set_level_steps(vec![1, 3, 5]));
    let mut exit = TutorialExit::at_queue_exhausted(true, 1);
    assert_eq!(exit, TutorialExit::XpArmed);
    // Sans P0 au sommet ou sans bit 1 de UI+0xcd1, pas d'XP.
    assert!(!exit.award_exit_xp(Some(1), true, &mut game));
    assert!(!exit.award_exit_xp(None, true, &mut game));
    assert!(!exit.award_exit_xp(Some(0), false, &mut game));
    assert_eq!((game.level, game.xp), (1, 0));
    assert!(exit.award_exit_xp(Some(0), true, &mut game));
    assert_eq!((game.level, game.xp), (2, 0));
    assert_eq!(exit, TutorialExit::LevelUpPanel);
    assert!(!exit.award_exit_xp(Some(0), true, &mut game));
    // Fermeture d'un autre panneau : aucun effet.
    assert!(!exit.close_panel(0x2b));
    assert!(!exit.after_level_panel_close(10_000, false, false));
    assert!(exit.close_panel(LEVEL_UP_PANEL));
    assert_eq!(exit, TutorialExit::LevelUpClosing);
    assert!(exit.after_level_panel_close(10_000, false, false));
    let story = exit.second_story().copied().unwrap();
    assert_eq!(story.state(), SecondDialogue::Waiting);
    assert!(exit.second_story_mut().is_some());
}

#[test]
fn second_story_waits_1000_ms_and_has_seven_lines() {
    let mut story = SecondStory::open(500, 2, false, false).unwrap();
    assert_eq!(story.lines(), &SECOND_STORY_LINES);
    assert_eq!(SECOND_STORY_DIRECTIONS, [3, 2]);
    assert_eq!(SECOND_STORY_POSITION_ACTOR0, [8, 7]);
    assert_eq!(
        (SECOND_STORY_DIALOGUE_TYPE, SECOND_STORY_BACKGROUND),
        (4, 303)
    );
    story.update(1499);
    assert_eq!(story.state(), SecondDialogue::Waiting);
    assert!(!story.activate_line());
    story.update(1500);
    assert_eq!(story.state(), SecondDialogue::Lines { shown: 0 });
    for shown in 1..SECOND_STORY_LINES.len() {
        assert!(story.activate_line());
        assert_eq!(story.state(), SecondDialogue::Lines { shown: shown as u8 });
        assert!(!story.done());
    }
    assert!(story.activate_line());
    assert!(story.done());
    assert!(!story.activate_line());
    assert!(story.calls_level_step_tail());
}

#[test]
fn second_story_skip_and_no_tail_cases() {
    // UI+b34 non nul : apres l'attente, aucune replique.
    let mut story = SecondStory::open(0, 2, true, false).unwrap();
    story.update(999);
    assert_eq!(story.state(), SecondDialogue::Waiting);
    story.update(1000);
    assert!(story.done());
    assert!(story.calls_level_step_tail());
    // UI+17f2 non nul : pas d'appel 0050b734.
    let mut story = SecondStory::open(0, 2, false, true).unwrap();
    story.update(1000);
    assert!(story.activate_line());
    for _ in 0..SECOND_STORY_LINES.len() {
        let _ = story.activate_line();
    }
    assert!(story.done());
    assert!(!story.calls_level_step_tail());
    // Un autre niveau n'ouvre pas ce bloc.
    assert_eq!(SecondStory::open(0, 1, false, false), None);
    assert_eq!(SecondStory::open(0, 3, false, false), None);
}

/// 0050b734 : relance « notez le jeu ». Chaînes du corps : `IOS_RateGame_Rate_MSG`,
/// `MessageCashConfirmCancel`, `MessageCashConfirmYes` ; elle empile un
/// `006f36cc` dans la file globale de `&DAT_019ac3a8`. Les deux compteurs
/// `player+0x2e4` / `player+0x2e8` ne sont lus que par cette fonction, et le
/// bit 0 de `UI+0x8e0` qu'elle pose est l'action différée « sauver le profil »
/// (`004b4ba0` bit 0 → `0048d4fc`, `IceAgePlayerVO`).
///
/// Elle n'enchaîne **aucune** étape du tutoriel : c'est la fin commune de
/// `004e7784` (ELF `0x3f6a98`), appelée aussi bien par le second dialogue que
/// par l'ouverture d'une quête.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RatePrompt {
    /// Réglage `0x142` (`0067cd78`, `21_000`) : premier palier de niveau.
    pub first_level: u32,
    /// Réglage `0x143` : pas entre deux paliers.
    pub step: u32,
}

impl RatePrompt {
    /// `0050b734(UI, niveau, 0)`. Branche `param_3 == 0` :
    /// `if (iVar2 != param_2) { if (param_2 <= iVar2) return; ... }`.
    /// La relance part quand le niveau vaut le premier palier ou un palier
    /// suivant ; en dessous, la fonction sort sans rien écrire.
    pub fn fires(&self, level: u32) -> bool {
        if level == self.first_level {
            return true;
        }
        if level <= self.first_level {
            return false;
        }
        self.step != 0 && (level - self.first_level) % self.step == 0
    }
}

#[test]
fn rate_prompt_stays_silent_below_the_first_level() {
    // Réglages livrés : 0x142 = 6, 0x143 = 1 (21_000).
    let rated = RatePrompt {
        first_level: 6,
        step: 1,
    };
    assert!(!rated.fires(1));
    assert!(!rated.fires(2));
    assert!(!rated.fires(5));
    assert!(rated.fires(6));
    let spaced = RatePrompt {
        first_level: 6,
        step: 5,
    };
    assert!(spaced.fires(6));
    assert!(!spaced.fires(7));
    assert!(spaced.fires(11));
    // Pas nul : `iVar5 != 0` faux, la différence non nulle sort avant.
    let flat = RatePrompt {
        first_level: 6,
        step: 0,
    };
    assert!(!flat.fires(7));
    assert!(flat.fires(6));
}

/// `006ca0c0` : conditions d'ouverture d'une quête (`21_003`). Chaque
/// emplacement `(mode, value, extra, quest)` des prérequis est combiné en ET.
///
/// - `mode` 0 et 3 : ignorés ;
/// - `mode` 1 : la quête nommée doit être terminée ;
/// - `mode` 2 : `level` (`player+0x280`, `case 2`) doit atteindre `value` ;
/// - tout autre mode retombe sur la branche par défaut de `006ca168` : la
///   quête est refusée (aucun `mode` 4 dans la table livrée).
pub fn quest_prereqs_met(
    def: &reborn_formats::quests::QuestDef,
    level: u32,
    completed: &[&str],
) -> bool {
    def.prereqs.iter().all(|p| match p.mode {
        0 | 3 => true,
        1 => p
            .required_quest()
            .is_some_and(|quest| completed.contains(&quest)),
        2 => p.min_level().is_some_and(|min| level >= min),
        _ => false,
    })
}

/// `006c9af0` puis `006ca48c` : quêtes dont les conditions sont réunies, dans
/// l'ordre de la table. `006ca48c` les inscrit dans la liste active
/// (`+0x1f8`), pose `+0x50 = 1` et le message `Quest_NewQuest`.
///
/// Les autres gardes de `006ca0c0` (blocage `+0x52`, drapeau `+0x11d`,
/// exclusivité entre quêtes de même `quest_id`) ne sont pas modélisés ici.
pub fn unlocked_quests<'a>(
    defs: &'a [reborn_formats::quests::QuestDef],
    level: u32,
    completed: &[&str],
) -> Vec<&'a reborn_formats::quests::QuestDef> {
    defs.iter()
        .filter(|def| !completed.contains(&def.name.as_str()))
        .filter(|def| quest_prereqs_met(def, level, completed))
        .collect()
}

#[cfg(test)]
fn quest_def(name: &str, prereqs: &[(u16, &str, &str)]) -> reborn_formats::quests::QuestDef {
    use reborn_formats::quests::{Prereq, QuestDef};
    QuestDef {
        name: name.to_owned(),
        a: 0,
        b: 0,
        prereqs: prereqs
            .iter()
            .map(|&(mode, value, quest)| Prereq {
                mode,
                value: value.to_owned(),
                extra: 0,
                quest: quest.to_owned(),
            })
            .collect(),
        tasks: Vec::new(),
        reward_a: 0,
        reward_b: 0,
        reward_c: 0,
        entity: String::new(),
        loc_intro: String::new(),
        intro_flag: 0,
        loc_title: String::new(),
        loc_hint: String::new(),
        loc_end: String::new(),
        quest_id: 0,
        condition: String::new(),
        flags: [0; 4],
        extra_u16: Vec::new(),
        tail: [0; 2],
    }
}

#[test]
fn quest_gate_matches_the_native_mode_table() {
    use reborn_formats::quests::QuestDef;
    // Formes livrées de Breeding1 et Placement1 (21_003).
    let breeding: QuestDef = quest_def("Breeding1", &[(2, "2", ""), (0, "", "")]);
    let placement: QuestDef = quest_def("Placement1", &[(2, "2", ""), (1, "", "Breeding1")]);
    let fleet = [breeding, placement];
    assert!(!quest_prereqs_met(&fleet[0], 1, &[]));
    let level2 = unlocked_quests(&fleet, 2, &[]);
    assert_eq!(level2.len(), 1);
    assert_eq!(level2[0].name, "Breeding1");
    assert!(!quest_prereqs_met(&fleet[1], 2, &[]));
    let after = unlocked_quests(&fleet, 2, &["Breeding1"]);
    assert_eq!(after.len(), 1);
    assert_eq!(after[0].name, "Placement1");
    // Mode 1 sans nom de quête : refus. Mode inconnu : refus.
    assert!(!quest_prereqs_met(&quest_def("X", &[(1, "", "")]), 9, &[]));
    assert!(!quest_prereqs_met(&quest_def("X", &[(4, "", "")]), 9, &[]));
    // Mode 2 non numérique : refus.
    assert!(!quest_prereqs_met(&quest_def("X", &[(2, "", "")]), 9, &[]));
}

#[test]
fn tutorial_exit_requires_manager_and_level_below_two() {
    assert_eq!(
        TutorialExit::at_queue_exhausted(false, 1),
        TutorialExit::Done
    );
    assert_eq!(
        TutorialExit::at_queue_exhausted(true, 2),
        TutorialExit::Done
    );
    assert_eq!(
        TutorialExit::at_queue_exhausted(true, 1),
        TutorialExit::XpArmed
    );
    let mut done = TutorialExit::Done;
    assert!(!done.close_panel(LEVEL_UP_PANEL));
    assert!(!done.after_level_panel_close(0, false, false));
}
