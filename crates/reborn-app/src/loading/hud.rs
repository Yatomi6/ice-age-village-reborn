//! Couche P0 Habitat, voir research/79 et 80.
//! Tiroir standard hors événement, branche de 004954b4.
//! Barre supérieure de P0 sans VIP, voir research/249.
use super::*;
#[path = "book.rs"]
mod book;
#[derive(Clone, Copy)]
pub(in crate::loading) enum Production {
    Attraction,
    Collect,
    Feed,
}
enum DrawerPage {
    Market,
    Nursery,
    Book(Box<book::Book>),
}
#[path = "companion.rs"]
mod companion;
pub(in crate::loading) use companion::ObjectAction;

/// Résultat d'un clic sur la confirmation d'extension de territoire.
pub(in crate::loading) enum LandClick {
    None,
    Close,
    Accept {
        parcel: (i32, i32),
        price: i64,
        acorns: bool,
    },
}
/// Résultat d'un clic dans le panneau d'achat P14 (`19_014`, `00516210`).
pub(in crate::loading) enum LandPanelClick {
    None,
    Close,
    Acorns { parcel: (i32, i32), price: i64 },
    Coins { parcel: (i32, i32), price: i64 },
}
#[path = "free_nursery.rs"]
mod free_nursery;
#[path = "harvest.rs"]
mod harvest;
#[path = "land_dialog.rs"]
mod land_dialog;
#[path = "level_up.rs"]
mod level_up;
#[path = "market.rs"]
mod market;
#[path = "menu.rs"]
mod menu;
#[path = "quest.rs"]
pub(in crate::loading) mod quest;
#[path = "village_levels.rs"]
mod village_levels;
use reborn_core::anim::{Timeline, DEFAULT_TICK_MS};
use reborn_core::tutorial::{FirstFamily, RatePrompt, Stage, TutorialExit, LEVEL_UP_PANEL};
use reborn_formats::quests::QuestDef;

use std::cell::Cell;

// 01673110 = [49, 52, 51, 50] ; le pas 0 dirigé vers 0x4f utilise 1 → 52,
// le pas 1 dirigé vers 0x57 utilise 3 → 50 (006f6d24, research 79).
// 004954b4 lignes 266-275 : ouverture, FUN_00675070()==3 (les 3 emplacements
// < 2), UI+1200c et UI+12002 nuls, UI+11fe8 nul → animation 0x8e (142, nid
// vide) ; la fiche 85 reçoit la frame 0x146 (326) et la variante 0x147 (327).
const DRAWER: usize = 0x8e;
// Fiche 102 (Amis, y=406) : frame 280 = module 263 (cadenas 70x80 @1133:439).
const PADLOCK_FRAME: usize = 280;
const SOCIAL_LOCK_ROW: usize = 102;
// Profil neuf : niveau 1, aucun emplacement de nurserie occupé (FUN_00675070).
// Sert aussi de niveau par défaut au catalogue `market::Market`.
const FRESH_LEVEL: u16 = 1;
// Étape 4 de la file du tiroir : entrée `i = 99`, légende
// `MessageHUD_Tools_Social` (`FRIENDS`). `00493de0` la filtre par le
// tutoriel puis passe la main à `004e590c`. research/64 et 279.
const SOCIAL_ROW: usize = 99;
const ACTIONS: [(usize, &str); 5] = [
    (90, "MessageHUD_Tools_Shop"),
    (86, "MessageHUD_Tools_Breeding"),
    (84, "MessageHUD_Tools_Collection"),
    (100, "MessageHUD_Tools_Social"),
    (98, "MessageHUD_Tools_Menu"),
];
const POINTERS: [usize; 3] = [52, 50, 52];
const MESSAGES: [&str; 5] = [
    "TutorialsTutorial_1_Habitat_Tools",
    "TutorialsTutorial_1_Habitat_Shop",
    "TutorialsTutorial_2_Animal_Habitat", // 006fb6c8, 01673377
    "TutorialsUP23_Currency_Popup1",      // 006fa984
    "TutorialsUP23_Currency_Popup2",      // 006fab60
];
// 6642c0/663d7c : [a−2,a+w+2] × [b−2,b+h+2], élargi de 10 en X pour 79 et 87
// quand *1982e88 est nul. Boîtes logiques dérivées des fiches (research 68 §4).
const STUFF_BOX: (i32, i32, i32, i32) = (850, 532, 100, 100);
const SHOP_BOX: (i32, i32, i32, i32) = (850, 93, 99, 91);
// FUN_00492a4c : UI+0xcd0 cumule les deltas UI+0xcc0, chacun borné à 200 ms.
const CD0_MAX_DELTA_MS: u64 = 200;
// 004aca24 lit le bit 1 de l'octet UI+0xcd1, soit le bit 9 du compteur
// UI+0xcd0 (seul écrivain : FUN_00492a4c ; seule lecture de l'octet :
// FUN_0054313c). C'est un battement, pas un drapeau de profil.
const CD1_BIT1: u32 = 1 << 9;
// UI+0xb34 : seul écrivain non nul FUN_005269b8 (XP massive forcée) ; remis
// à 0 par FUN_004878e8. Aucun de ces chemins n'existe dans le client.
const EXIT_SKIP_B34: bool = false;
// UI+0x17f2 : aucune écriture dans le dump, une seule lecture (FUN_004878e8).
const EXIT_UI_17F2: bool = false;

// 004e590c : le cadenas de l'entrée Amis tombe dès que le palier `SOCIAL`
// de `21_018` est atteint (`FUN_00526f88` pose le drapeau).
fn social_padlock(level: u32, unlock: u16) -> bool {
    level < u32::from(unlock)
}

// FUN_00492a4c.
fn exit_clock_add(clock_ms: u32, delta_ms: u64) -> u32 {
    clock_ms.wrapping_add(delta_ms.min(CD0_MAX_DELTA_MS) as u32)
}

// 004aca24.
fn cd1_bit1(clock_ms: u32) -> bool {
    clock_ms & CD1_BIT1 != 0
}

/// 0055e500 peint les fiches de la couche P0 de l'écran courant dès que cet
/// écran est celui du sommet de la pile (`*(int *)(UI+0x240) - 4 == écran`,
/// `UI+0x8f8 >= 0`) : la routine **ne consulte aucune étape du tutoriel**.
/// La file vidée (`Stage::Exhausted`) est le village libre : P0 reste donc
/// peinte, et ce sont les éléments du HUD qui sont retirés un par un
/// (`FUN_004b4e48` → `FUN_004b4ba0`, bits `UI+0x8e0`), ce que le client
/// modélise par `bar_visible`. Le panneau 0xb (`00497640`) vit dans la même
/// pile `UI+0x240`, au-dessus de P0 : la couche reste peinte sous lui.
fn draws_p0_layer(stage: Stage, level_up: bool) -> bool {
    matches!(stage, Stage::Animal | Stage::Exhausted) || level_up
}

/// La barre supérieure ne dépend **pas** du niveau : le lot `hud-barre-haut-3`
/// a réfuté `FUN_004b4e48`/`FUN_004b4ba0` comme prédicat du HUD (ils vident
/// `UI+0x8e0` et annulent des travaux asynchrones, ils ne retirent aucune
/// fiche de P0), et `FUN_0055e500` ne consulte aucun niveau. Ce que la boucle
/// de peinture consulte, c'est la **pile `UI+0x240`** : `*(int *)(UI+0x240) - 4
/// == écran` et `UI+0x8f8 >= 0`. Tant que l'étape du tutoriel recouvre P0
/// (avant l'ouverture de la boutique, puis pendant « cliquer l'habitat »),
/// P0 n'est pas le sommet : la visibilité suit l'**étape** (`Stage`), pas le
/// niveau (retour du propriétaire du 30 décembre).
// P0 sans VIP (004e6914, research/249). La fiche 68 raccorde les deux
// plaques avec leur ombre. 005e0850 masque 13/15 et 004c92c4 active
// l'anneau 95 au-dessus de 93/94, racine du groupe 103.
const BAR_ROOT: usize = 95;
const BAR_ROWS: [usize; 9] = [5, 6, 7, 11, 12, 68, 93, 94, BAR_ROOT];
const BAR_AVATAR_ROW: usize = 94;
// Fiches 59 et 60 de 19_000 (éléments 15 et 16, type 7, 122×20 en
// `(558, 18)` et 110×20 en `(745, 18)`), dont le centre tombe sur celui des
// deux champs 1 et 3. `FUN_004c92c4` pose leur mot 7 à 1 (armement texte et
// appui) et `FUN_0055e820` les peint au centre `x+w/2, y+h/2`. Elles portent
// les deux montants du portefeuille : `00808580(0)` et `00808580(1)`
// (`UI+0x4d8 → +0x18 → +0 / +4`, research/98).
const BAR_AMOUNT_ROWS: [usize; 2] = [59, 60];
// Zones de texte type 7 activées par 004c92c4. Les fiches 7 et 12
// portent uniquement les images de la plaque et de l'étoile (research/249).
const BAR_TITLE_ROW: usize = 10;
const BAR_LEVEL_ROW: usize = 16;
const BAR_TITLE_KEY: &str = "MessageHUD_Name";
/// Aligne le module image sur ses bounds (0078bdb4). Le fond 464 est
/// déjà un rectangle aux bonnes dimensions. L'anneau est indépendant.
fn bar_bounds_paint(pos: Vec2, bounds: [f32; 4], module: Vec2, fm: Vec2) -> (Vec2, Vec2) {
    let scale = vec2(bounds[2] / module.x, bounds[3] / module.y);
    (pos + vec2(bounds[0], bounds[1]) - scale * fm, scale)
}

/// Géométrie de peinture d'une fiche d'avatar, lue dans l'en-tête de sa
/// planche (bounds de la frame, module et translation du fmodule).
fn bar_avatar_geometry(cache: &Path, rows: &[Vec<i16>], i: usize) -> Option<(Vec2, Vec2)> {
    let id = *rows.get(i)?.get(5)?;
    let name = format!("{}_{:03}", 24 + 2 * (id / 100), id % 100);
    let header = load_header(cache, &name)?;
    let frame = header
        .frames
        .get(usize::try_from(*rows.get(i)?.get(6)?).ok()?)?;
    let b = frame.bounds?;
    let fm = header.fmodules.get(frame.first_fmodule as usize)?;
    let reborn_formats::bsprite::Module::Image { w, h, .. } = header
        .modules
        .get(reborn_formats::bsprite::fmodule_index(fm))?
    else {
        return None;
    };
    let module = vec2(f32::from(*w), f32::from(*h));
    if module.x == 0. || module.y == 0. {
        return None;
    }
    Some(bar_bounds_paint(
        vec2(0., 0.),
        [
            f32::from(b.x),
            f32::from(b.y),
            f32::from(b.w),
            f32::from(b.h),
        ],
        module,
        vec2(f32::from(fm.x), f32::from(fm.y)),
    ))
}

/// Étapes où la barre (et la couche P0) est masquée par l'écran du tutoriel :
/// `Tools` et `Shop` avant l'ouverture de la boutique (`Stage::Market`), puis
/// `Animal` (Sid demande d'appuyer sur l'habitat) et `AnimalPanel` (achat de
/// l'ami du paresseux en cours). Après l'achat (`AnimalUpdate`), en fin de
/// file (`Exhausted`) et au niveau 2, la barre est peinte.
fn bar_visible(stage: Stage) -> bool {
    !matches!(
        stage,
        Stage::Tools | Stage::Shop | Stage::Animal | Stage::AnimalPanel
    )
}

// 00808580 : la barre montre les cases 0 et 1 du portefeuille (pièces et
// seconde monnaie), pas la case 2 (research/98).
fn bar_wallet(balances: [i64; 3]) -> [i64; 2] {
    [balances[0], balances[1]]
}

/// Le chiffre de niveau de l'étoile : l'entier décimal du niveau, sans
/// séparateur (niveau 2 → « 2 »).
fn bar_level_text(level: i64) -> String {
    level.to_string()
}

/// Couples (fiche, texte) peints dans la barre : montants du portefeuille,
/// titre `.LANG` et chiffre de niveau. `None` quand une source manque, la
/// fiche n'étant alors pas peinte.
fn bar_texts(
    wallet: Option<[i64; 2]>,
    level: i64,
    lang: &LoadedLang,
    name: Option<&str>,
) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for (i, value) in BAR_AMOUNT_ROWS.into_iter().zip(wallet.unwrap_or([-1; 2])) {
        if let Some(text) = coin_price::amount(lang, value) {
            out.push((i, text));
        }
    }
    if let Some(title) = name
        .filter(|s| !s.is_empty())
        .or_else(|| lang.get(BAR_TITLE_KEY))
    {
        out.push((BAR_TITLE_ROW, title.to_owned()));
    }
    out.push((BAR_LEVEL_ROW, bar_level_text(level)));
    out
}

// 0055e820 peint les fiches type 7 au centre `x + w/2, y + h/2`, dans la
// même translation de groupe que les champs 1 et 3 (racine 95).
fn bar_text_center(rows: &[Vec<i16>], i: usize, width: i32) -> Vec2 {
    let row = &rows[i];
    bar_position(rows, i, width) + vec2(f32::from(row[5] >> 1), f32::from(row[6] >> 1))
}

// Diviseur de résolution de 0052fad0.
fn bar_scale(width: i32) -> f32 {
    if width < 0x141 {
        0.5
    } else if width > 0x7ff {
        2.0
    } else {
        1.0
    }
}

/// Parcelle verrouillée sélectionnée du monde : `P14` ouverte
/// (`00516210`), sinon sa confirmation (`006f36cc`), sinon l'objet
/// sélectionné par le doigt (`UI + 0x1e08`, `00621598`). `005f68d0` (cas
/// `0x4e`) et `005f7218` peignent le contour bleu `0x28adff` pour cette
/// parcelle.
fn land_selection(
    panel_open: bool,
    panel: Option<(i32, i32)>,
    dialog_open: bool,
    dialog: Option<(i32, i32)>,
    pick: Option<(i32, i32)>,
) -> Option<(i32, i32)> {
    if panel_open {
        panel
    } else if dialog_open {
        dialog
    } else {
        pick
    }
}

/// `005f7218` : décrémente le décompte `UI + 0x1778` de `elapsed` ms.
fn land_wait_step(wait: i64, elapsed: i64) -> i64 {
    if wait <= 0 {
        0
    } else {
        (wait - elapsed.max(0)).max(0)
    }
}

fn bar_position(rows: &[Vec<i16>], i: usize, width: i32) -> Vec2 {
    let row = &rows[i];
    // 0055332c → 00553678 → 005536bc. L'anneau (identifiant 103)
    // ancre tout le groupe, y compris les textes et les cibles du guide.
    let x = i32::from(rows[BAR_ROOT][2]);
    let dx = width * x / 960 - x;
    vec2(f32::from(row[2]) + dx as f32, f32::from(row[3]))
}

// 0054313c : le peintre d'une fiche type 1 ne met à l'échelle la frame que
// sous drapeau. Il lit deux bits de `word[28]` (u16 à `+0x38` du même enregis-
// tre que `005536bc`) : bit 0 → largeur × `(UI+0x824) / DAT_019860d0`,
// bit 1 → hauteur × `(UI+0x828) / DAT_019860d0`. `UI+0x824` vaut
// `DAT_01986960 / 960.0` et `UI+0x828` vaut `DAT_0198695c / 640.0`
// (écritures all.txt 248789-248790), soit exactement `unit.x` et `unit.y`
// du client ; `DAT_019860d0` est le facteur de résolution de `0052fad0`
// (`bar_scale`). Sans drapeau : `fVar10 = fVar11 = 1.0`, la frame est peinte
// à sa taille native. Les fiches de `BAR_ROWS` et 59/60 ont `word[28]`
// à 0 : échelle 1,0 pour toute la barre. Le ≈ 0,85 de la référence est le
// corps clair de la frame (195 × 31 dans une frame 232 × 57 avec marges et
// ombre), pas une mise à l'échelle (research/215, U051 fermé).
fn bar_paint_scale(row: &[i16], unit: Vec2, width: i32) -> Vec2 {
    let flags = if row.first() == Some(&1) {
        row.get(28).copied().unwrap_or(0)
    } else {
        0
    };
    let d = bar_scale(width);
    vec2(
        if flags & 1 != 0 { unit.x / d } else { 1. },
        if flags & 2 != 0 { unit.y / d } else { 1. },
    )
}

// Capturer le bouton dès l’appui, même si la levée arrive dans la même image.
// Sortir du bouton ne transforme jamais cet appui en glissement du terrain.
fn placement_input(
    previous: Option<(usize, bool)>,
    pressed: bool,
    hit: Option<usize>,
) -> Option<(usize, bool)> {
    let start = if pressed { hit? } else { previous?.0 };
    Some((start, hit == Some(start)))
}

pub(in crate::loading) struct Habitat {
    rows: Vec<Vec<i16>>,
    buttons: Sprite,
    portrait: Sprite,
    bubble: Sprite,
    labels: Labels,
    actions: Labels,
    messages: Vec<(String, usize)>,
    market: Option<market::Market>,
    panel: Option<companion::Panel>,
    kung_fu_panel: Option<companion::MinigamePanel>,
    family: Cell<Option<FirstFamily>>,
    confirm_press: Cell<Option<Vec2>>,
    placement_press: Cell<Option<(usize, bool)>>,
    /// Sortie du tutoriel : profil local niveau 1, XP 0, seuils de 21_000.
    game: std::cell::RefCell<reborn_core::Game>,
    /// 006f6aac → 004cc21c → 004aca24 → 00526f88 → 004bcc38(0xb).
    exit: std::cell::RefCell<Option<TutorialExit>>,
    /// 004e7784 cas 2, ouvert par 004d1858 sur P55 (19_055).
    second: std::cell::RefCell<Option<super::SecondScreen>>,
    /// P55 chargé avec la file du second dialogue, pris à son ouverture.
    second_dialogue: std::cell::RefCell<Option<super::Dialogue>>,
    /// Réplique de Sid au retour au village : widget P55 d'une seule ligne
    /// sur le village, fermée par le clic (research/193).
    quest_dialogue: std::cell::RefCell<Option<super::Dialogue>>,
    /// La réplique a déjà été montrée : elle ne revient pas après sa fermeture.
    quest_greeting: Cell<bool>,
    /// Le glissement `00869bcc` vers Sid a été armé : `004e8604` →
    /// `006f3dfc(0)` → `006f611c` (research/206). C'est le signal qui rend la
    /// réplique de Sid due **pendant** le mouvement de caméra.
    sid_glide: Cell<bool>,
    /// Panneau 0xb (P=11, 19_011), montée de niveau (research/114).
    level_up: Option<level_up::LevelUp>,
    /// P30 (`0x1e`), table `19_030` : nurserie ouverte par `004cc148`
    /// depuis P6 fiche 3 (research/212).
    nursery_panel: Option<companion::NurseryPanel>,
    hatch: Option<companion::Hatch>,
    /// Trois emplacements de nurserie (`00670858`), profil neuf :
    /// emplacement 0 libre (`state == 1`, recherche 22).
    nursery: std::cell::RefCell<reborn_core::breeding::Nursery>,
    /// Débit de l'adoption (`008087d0`), retiré du solde affiché.
    nursery_spent: Cell<i64>,
    selected_family: Option<free_nursery::Selection>,
    other_members: std::cell::RefCell<std::collections::BTreeMap<String, u16>>,
    nest_index: Cell<usize>,
    birth_camera: Cell<bool>,
    // UI+a48, 00672b88. Indépendant du dernier changement de panneau.
    accelerated_at: Cell<Option<u64>>,
    arriving_species: std::cell::RefCell<Option<String>>,
    acorns_spent: Cell<i64>,
    hearts_spent: Cell<i64>,
    level_prize: [i64; 2],
    levels: village_levels::Levels,
    collected: Cell<i64>,
    drops: harvest::Drops,
    order: Option<market::Order>,
    pending_pair: Option<market::Order>,
    stored_animals: std::collections::BTreeSet<String>,
    /// L'ordre en cours vient d'une carte de l'inventaire (`498d84`), pas de
    /// la boutique : la pose débite l'inventaire au lieu du porte-monnaie.
    from_inventory: bool,
    purchases: [i64; 3],
    /// Jetons gagnés (récolte `spe_kungfuscrat`, jeton quotidien) et dépensés
    /// (parties payées). Slot 2 du porte-monnaie (`research/281`).
    tokens_gained: Cell<i64>,
    tokens_spent: Cell<i64>,
    daily_token_day: Cell<Option<u32>>,
    kung_fu_record: Cell<u64>,
    kung_fu_request: Cell<bool>,
    hatch_coins: Cell<i64>,
    reunion: Option<companion::Reunion>,
    members: Cell<u16>,
    breeding_reward: Option<companion::QuestReward>,
    reward_earned: Cell<bool>,
    pending_rewards: std::cell::RefCell<std::collections::VecDeque<usize>>,
    quest_reward: std::cell::RefCell<Option<companion::QuestReward>>,
    quest_gains: Cell<[i64; 2]>,
    /// Glands ramassés après nettoyage (00712240).
    clutter_acorns: Cell<i64>,
    // 00720e04 → 008085cc, solde natif 2 distinct des cœurs (3).
    snow_balance: Cell<i64>,
    arrival: Cell<Option<(reborn_core::tutorial::PlacementClock, u64)>>,
    nest_times: Option<[i64; 2]>,
    instant_cap: Option<i64>,
    nest_dialog: Option<free_nursery::Dialog>,
    /// Confirmation d'achat d'une extension de territoire (`00517a30`).
    land: Option<land_dialog::Dialog>,
    /// Panneau d'achat P14 (`00516210`, table `19_014`).
    land_panel: Option<land_dialog::Panel>,
    /// Vrai quand la confirmation occupe l'écran (le panneau reste chargé).
    land_active: bool,
    /// Vrai quand le panneau P14 occupe l'écran.
    land_panel_active: bool,
    /// Parcelle verrouillée sélectionnée par le doigt (`UI + 0x1e08`,
    /// `005f68d0` cas `0x4e` → `0065c36c`) : elle porte le contour bleu dès
    /// le tap, avant l'ouverture de P14 comme pendant.
    land_pick: Option<(i32, i32)>,
    /// Décompte `00621598` (`UI + 0x1778 = 300` ms) avant l'ouverture de P14,
    /// décompté par `005f7218` (`- *(int *)(UI + 0xcc0)`).
    land_wait: i64,
    /// Glands débités par les extensions achetées.
    land_spent: Cell<i64>,
    /// Pièces débitées par les extensions achetées (`00517870`).
    land_coins_spent: Cell<i64>,
    family_discounts: Option<[f32; 3]>,
    unlock_costs: [Option<i64>; 2],
    /// Barre supérieure du HUD : fiches visibles de 19_000 (groupe 103).
    bar_plate: Option<Sprite>,
    bar_avatar: Option<Sprite>,
    bar_avatar_paint: Option<(Vec2, Vec2)>,
    /// Police des deux montants de la barre : slot `0x51b` = `1_001`
    /// (research/98), palette 0, alignement 3, opacité 255. Optionnelle : son
    /// absence laisse les cadres sans texte plutôt que de priver le HUD.
    bar_balance_font: Option<Labels>,
    /// `21_003`, pour `006c9af0` (quêtes offertes après la montée de niveau).
    quests: std::cell::RefCell<reborn_core::quests::QuestLog>,
    habitat_entity: Option<String>,
    quest_entries: std::cell::RefCell<Vec<quest::Entry>>,
    goals_open: Cell<Option<u64>>,
    goal_icons: Vec<Option<quest::Picture>>,
    /// 006c89b0 : le rang est conservé dans UI+11f2c pour 004e5064.
    quest_def: Cell<Option<usize>>,
    quest_panel: std::cell::RefCell<Option<quest::Panel>>,
    /// 006cd734 / 004e5fac : la fermeture de P8 en phase `Tasks` demande le
    /// recentrage sur le premier habitat (006faa3c).
    guide_habitat: Cell<bool>,
    /// Tutoriel 6, vtable 01932dd0 (recherche 190) : 0 inactif, 1 attend le
    /// clic sur l'habitat cible (+0x68, 006fad2c), 2 attend P6 fiche 3
    /// (006fad40, écran 6).
    guide6: Cell<u8>,
    /// Empreinte écran de l'habitat cible, relevée au dessin (0073c548).
    guide_polygon: Cell<Option<[[f32; 2]; 4]>>,
    /// Cible de `UI+0x1750`, posée par `004d1404` et retirée à la fin de la tâche.
    go_pointer_task: std::cell::RefCell<Option<(String, reborn_formats::quests::TaskDef)>>,
    quest_cache: std::path::PathBuf,
    quest_lang: LoadedLang,
    /// `0050b734` : paliers de la relance « notez le jeu » (`21_000`).
    rate: Option<RatePrompt>,
    exit_clock: Cell<u32>,
    exit_last: Cell<u64>,
    /// Panneau `0x33` (nom du village) ouvert : `004aca24` lit le panneau du
    /// sommet (`UI+0x240`), donc l'XP de sortie de tutoriel attend que la
    /// saisie du nom soit refermée (research/243).
    naming_open: Cell<bool>,
    /// Nom du village saisi (`_villagename`), `FUN_0049b4d0` : nom sinon
    /// libellé `MessageHUD_Name`. research/243.
    village_name: RefCell<Option<String>>,
    /// Fin de la chaîne du tutoriel : après la nurserie, la récompense de
    /// `Breeding1` et les deux répliques de Sid qui montrent les pièces puis
    /// les glands (`GUIDE6_COINS` → `GUIDE6_ACORNS` → 0). C'est là que le
    /// jeu original demande le nom du village (research/243).
    tutorial_over: Cell<bool>,
    /// 004e7784 cas 2 déjà appliqué à la scène (acteurs 0 et 1).
    second_placed: Cell<bool>,
    focused_actor: Cell<Option<u32>>,
    step: Stage,
    page: Option<DrawerPage>,
    menu: Option<menu::Menu>,
    drawer_open: bool,
    /// Niveau de déblocage de l'entrée Amis, lu dans `21_018` (`SOCIAL`).
    /// `FUN_00526f88` pose le drapeau social quand le palier est atteint :
    /// le cadenas suit donc le niveau courant, pas un état de chargement.
    social_unlock: u16,
    step_started: Cell<u64>,
    line_height: f32,
    space: f32,
}

struct Labels {
    header: BspriteHeader,
    texture: Texture2D,
    advances: Vec<f32>,
    texts: Vec<String>,
}

fn check_panel(rows: &[Vec<i16>]) -> Option<()> {
    let root = rows.get(BAR_ROOT)?;
    if root.first() != Some(&1) || root.len() != 30 || root[26] != 1 {
        return None;
    }
    for i in BAR_ROWS.into_iter().chain([1, 3]) {
        let r = rows.get(i)?;
        if r.first() != Some(&1) || r.len() != 30 || (i != BAR_ROOT && r[27] != root[1]) {
            return None;
        }
    }
    for i in [
        BAR_TITLE_ROW,
        BAR_LEVEL_ROW,
        BAR_AMOUNT_ROWS[0],
        BAR_AMOUNT_ROWS[1],
    ] {
        let r = rows.get(i)?;
        if r.first() != Some(&7) || r.len() != 16 || r[11] != root[1] || r[5] <= 0 {
            return None;
        }
    }
    for i in [52, 79, 107, 109, 110] {
        let row = rows.get(i)?;
        if row.first() != Some(&1) || row.len() != 30 || row[7] != -1 || row[28] != 0 {
            return None;
        }
    }
    for i in [58, 82, 113, 90, 86, 84, 100, 98] {
        let row = rows.get(i)?;
        if row.first() != Some(&7) || row.len() != 16 || row[5] <= 0 || row[6] <= 0 {
            return None;
        }
    }
    let base = rows.get(78)?;
    if base.len() != 30 || base[0] != 1 || base[5] != 4 || base[27] != rows[79][1] {
        return None;
    }
    (rows[52][26] == 8
        && rows[79][26] == 10
        && rows[107][26] == 1
        && rows[52][5] == 4
        && rows[79][5] == 4
        && rows[110][5] == 4
        && rows[107][5] == 2
        && rows[109][5] == 202
        && rows[58][11] == rows[52][1]
        && rows[82][10] == 10
        && rows[109][27] == rows[107][1]
        && rows[110][27] == rows[107][1]
        && rows[113][11] == rows[107][1])
        .then_some(())
}

// 005536bc, repère paysage standard, panneau au repos.
fn position(rows: &[Vec<i16>], i: usize, width: i32) -> Vec2 {
    let row = &rows[i];
    let x = i32::from(rows[107][2]);
    let dx = match i {
        // 005536bc : drapeau d'ancre nul pour les fiches 39 à 51 (tiroir
        // GOALS de 19_000 : bouton animé, six icônes et leurs libellés).
        39..=52 | 55 | 56 | 58 => 0,
        78 | 79 | 82..=87 | 90 | 91 | 98..=102 => width - 960,
        _ => x * width / 960 - x,
    };
    vec2(f32::from(row[2]) + dx as f32, f32::from(row[3]))
}

pub(in crate::loading) fn metrics(header: &BspriteHeader) -> Option<(f32, f32)> {
    let frame = header.frames.first()?;
    if frame.fmodule_count < 3 {
        return None;
    }
    let start = usize::from(frame.first_fmodule);
    let marks = header.fmodules.get(start..start + 3)?;
    Some((
        f32::from(marks[2].y) - f32::from(marks[0].y),
        f32::from(
            header
                .fmodules
                .get(header.frames.get(2)?.first_fmodule as usize)?
                .x,
        ),
    ))
}

// 0078eb3c, 0079207c et 00791230. Les deux troncatures sont distinctes.
fn baseline(header: &BspriteHeader, scale: f32) -> f32 {
    let i = header.frames[0].first_fmodule as usize;
    let y = i32::from(header.fmodules[i].y);
    let half = (i32::from(header.fmodules[i + 1].y) - y) >> 1;
    (-y as f32 * scale).trunc() - (half as f32 * scale).trunc()
}

/// Montant formaté avec les séparateurs de la langue (`coin_price`).
pub(in crate::loading) fn format_amount(lang: &LoadedLang, value: i64) -> Option<String> {
    coin_price::amount(lang, value)
}

fn validate(text: &str, font: &Font<'_>, header: &BspriteHeader) -> Option<()> {
    for c in text.chars() {
        let f = header.frames.get(font.glyph(c)?)?;
        if f.fmodule_count == 0 || header.fmodules.get(f.first_fmodule as usize)?.module != 0 {
            return None;
        }
    }
    Some(())
}

fn text_layer(
    screen: &LoadingScreen,
    view: Viewport,
    texture: &Texture2D,
    font: &Font<'_>,
    text: &str,
    center: Vec2,
    scale: f32,
) {
    text_layer_fade(screen, view, texture, font, text, center, [scale, 1.])
}

fn text_layer_fade(
    screen: &LoadingScreen,
    view: Viewport,
    texture: &Texture2D,
    font: &Font<'_>,
    text: &str,
    center: Vec2,
    [scale, opacity]: [f32; 2],
) {
    for (delta, tint, alpha) in [(1., [0.; 3], 85. / 255.), (0., [1.; 3], 1.)] {
        let mut item = loading_text(font, text, (center + Vec2::splat(delta)).to_array());
        item.scale = [scale; 2];
        item.effect.alpha = alpha * opacity;
        screen.paint(&compose(view, &[item]), tint, texture);
    }
}

// Les deux rappels P0 transmettent 0 et 1 à 006f7164.
/// Fait avancer la file `006f9fc8` jusqu'à l'étape voulue (outil de debug).
fn advance_family(
    family: &mut reborn_core::tutorial::FirstFamily,
    mut t: u64,
    target: Stage,
) -> u64 {
    for _ in 0..Habitat::MAX_TICKS {
        t += 1;
        family.update(t);
        if family.stage == target {
            break;
        }
    }
    t
}

fn family_stage(family: &reborn_core::tutorial::FirstFamily) -> Stage {
    family.stage
}

/// Nom court d'une étape du tutoriel, pour le panneau de debug seulement :
/// ce ne sont pas des textes du jeu.
fn stage_label(stage: Stage) -> &'static str {
    match stage {
        Stage::Tools => "Outils",
        Stage::Shop => "Boutique",
        Stage::Market => "Marché",
        Stage::Placement => "Placement",
        Stage::HabitatDelay(_) => "Attente habitat",
        Stage::Animal => "Animal",
        Stage::AnimalPanel => "Panneau animal",
        Stage::AnimalUpdate => "Mise à jour animal",
        Stage::AnimalDelay(_) => "Attente animal",
        Stage::OutsideCases => "Hors cas",
        Stage::Exhausted => "Terminé",
    }
}

fn next_step(
    step: Stage,
    drawer_open: bool,
    on_stuff: bool,
    on_shop: bool,
    now: u64,
) -> Option<(Stage, bool)> {
    if on_stuff && step.accepts_widget(0, 79, drawer_open) {
        Some((step.notify(0, now)?, true))
    } else if on_shop && drawer_open && step.accepts_widget(0, 87, drawer_open) {
        Some((step.notify(1, now)?, false))
    } else {
        None
    }
}

#[path = "coin_price.rs"]
mod coin_price;
use coin_price::CoinPrice;

impl Habitat {
    /// Vrai quand la réplique `QuestGiver` de Sid occupe l'unique widget P55
    /// (`panels/19_055.bin`, cas 55 de `005e1844`, ouvert par `006f4ae8` →
    /// `00497640`) : c'est le même panneau que la file du premier dialogue,
    /// un seul contenu peut être peint. research/218.
    pub(crate) fn quest_reply_open(&self) -> bool {
        self.quest_greeting.get()
            && self
                .quest_dialogue
                .borrow()
                .as_ref()
                .is_some_and(|dialogue| !dialogue.closed())
    }

    /// Une réplique P55 occupe l'écran : la réplique `QuestGiver` de Sid ou
    /// la file du second dialogue (`SecondScreen`). Le relâchement du doigt
    /// valide la réplique sur **tout l'écran** (research 78) : ni une
    /// sélection d'objet, ni la pose, ni les boutons du HUD ne doivent le
    /// recevoir avant elle. `005e1844` traite P55 au sommet de la pile.
    pub(in crate::loading) fn quest_modal_open(&self) -> bool {
        self.quest_reward.borrow().is_some() || self.quest_panel.borrow().is_some()
    }

    pub(crate) fn dialogue_p55_open(&self) -> bool {
        self.quest_reply_open()
            || self
                .second
                .borrow()
                .as_ref()
                .is_some_and(|second| second.shows_lines())
    }

    pub(in crate::loading) fn load(
        cache: &Path,
        index: u8,
        lang: &LoadedLang,
        header: &BspriteHeader,
        mapping: &[Option<u32>],
        advances: &[f32],
        initial: Option<FirstFamily>,
    ) -> Option<Self> {
        if index >= 5 {
            return None;
        }
        let rows = records(&std::fs::read(cache.join("blobs/19_000.bin")).ok()?)?;
        check_panel(&rows)?;
        let (line_height, space) = metrics(header)?;
        let font = Font::new(
            Atlas { id: 2, header },
            Some(mapping),
            advances,
            space,
            line_height,
        );
        // Profil neuf : les cinq messages du tutoriel sont chargés (plus de
        // mode de diagnostic).
        let mut messages = Vec::new();
        for &key in MESSAGES.iter() {
            let raw = lang.get(key)?;
            validate(raw, &font, header)?;
            let text = wrap(raw, rows[113][5] as f32, &font)?;
            let frame = if text.lines().count() < 2 { 99 } else { 98 };
            messages.push((text, frame));
        }
        let start = reborn_formats::village::parse_village(
            &std::fs::read_to_string(cache.join("amz/start.data")).ok()?,
        )
        .ok()?;
        let mut game = reborn_core::Game::new(&start);
        // 006c9af0 après la montée de niveau : conditions des quêtes 21_003.
        let quests = reborn_core::quests::QuestLog::load(cache).ok()?;
        // 0050b734 : réglages 0x142 (premier palier) et 0x143 (pas).
        let settings = reborn_formats::tables::parse_indexed_floats(
            &std::fs::read(cache.join("tables/21_000.bin")).ok()?,
        )?;
        let levels = village_levels::Levels::load(settings.clone())?;
        if !game.set_level_steps(levels.thresholds.clone()) {
            return None;
        }
        let setting = |key: u32| {
            settings
                .iter()
                .find(|record| record.index == key)
                .map(|record| record.value)
        };
        let rate = match (setting(0x142), setting(0x143)) {
            (Some(first), Some(step)) if first >= 0. && step >= 0. => Some(RatePrompt {
                first_level: first as u32,
                step: step as u32,
            }),
            _ => None,
        };
        // 004e7784 cas 2 : le second dialogue réutilise P55 avec la file
        // `SECOND_STORY_LINES`. Son absence ne prive pas le client du HUD.
        let second_dialogue = super::Dialogue::load(cache, lang, header, mapping, advances, true);
        // Réplique de Sid au retour au village (capture du 30 décembre,
        // research/193) : le même widget P55, une seule ligne.
        let quest_dialogue = super::Dialogue::quest_giver(cache, lang, header, mapping, advances);
        // Panneau 0xb (P=11, 19_011) : son absence ne prive pas le HUD.
        let level_up = level_up::LevelUp::load(cache, index, lang);
        let portrait = Sprite::load(cache, rows[107][5], &[usize::try_from(rows[107][6]).ok()?])?;
        // Barre supérieure (fiches visibles du groupe 103 de 19_000) : son
        // absence ne prive pas le HUD du reste de P0.
        let bar_frames = BAR_ROWS
            .iter()
            .chain([8].iter())
            .filter(|&&i| i != BAR_AVATAR_ROW)
            .filter_map(|&i| usize::try_from(rows.get(i)?[6]).ok())
            .collect::<Vec<_>>();
        let bar_plate = rows
            .get(BAR_ROWS[0])
            .and_then(|r| Sprite::load(cache, r[5], &bar_frames));
        let bar_avatar = rows
            .get(BAR_AVATAR_ROW)
            .and_then(|r| Sprite::load(cache, r[5], &[usize::try_from(r[6]).ok()?]));
        let bar_avatar_paint = bar_avatar_geometry(cache, &rows, BAR_AVATAR_ROW);
        let bar_balance_font = load_header(cache, "1_001").and_then(|face| {
            let texture = load_font_texture(&cache.join("textures/1_001.png"), &face)?;
            let (advances, _) = font_metrics(&face);
            Some(Labels {
                header: face,
                texture,
                advances,
                texts: Vec::new(),
            })
        });
        let bubble = Sprite::load(cache, rows[109][5], &[98, 99])?;
        let hud = load_header(cache, "24_004")?;
        let mut frames = Vec::new();
        // Profil neuf : panneau d'achat, marché et nurserie toujours chargés.
        let (panel, market, habitat_entity, nest_times, reunion) = {
            let models = reborn_formats::tables::parse_elements(
                &std::fs::read(cache.join("tables/21_001.bin")).ok()?,
            )?;
            let species = initial?.species();
            let model = models.iter().find(|m| m.name == species)?;
            let [_, second] = initial?.prices();
            let panel = companion::Panel::load(
                cache,
                lang,
                model,
                CoinPrice::load(cache, lang, second, 182, true)?,
            )?;
            validate(&panel.price.as_ref()?.number, &font, header)?;
            validate(&panel.title, &font, header)?;
            validate(&panel.buy, &font, header)?;
            validate(&panel.complete, &font, header)?;
            frames.extend(panel.icons());
            frames.extend([58, 59, 60, 61, 321, 322, 323, 398]);
            // Aucune progression de collection n'est encore suivie par le
            // client : aucun bonus d'animal de collection n'est débloqué.
            let market = market::Market::load(
                cache,
                &models,
                lang,
                &font,
                header,
                initial?,
                None,
                &[],
                Default::default(),
            )?;
            for (_, text) in &market.categories {
                validate(text, &font, header)?;
            }
            let reunion = companion::Reunion::load(cache, lang, &panel.title, model);
            (
                Some(panel),
                Some(market),
                Some(model.name.clone()),
                Some([model.ints[1].into(), model.ints[2].into()]),
                reunion,
            )
        };
        let breeding_reward = quests
            .def("Breeding1")
            .and_then(|def| companion::QuestReward::load(cache, lang, def));
        let nursery_panel = companion::NurseryPanel::load(cache, lang);
        let kung_fu_panel = companion::MinigamePanel::load(cache, lang);
        {
            eprintln!(
                "P30 : {}",
                if nursery_panel.is_some() {
                    "19_030 chargé (titre et actions des nids, textes partiels U039)"
                } else {
                    "19_030 ou sprites absents (U039)"
                }
            );
        }
        let mut breeding = reborn_formats::breeding::BreedingFile {
            slots: std::array::from_fn(|_| reborn_formats::breeding::NurserySlot::empty()),
            padding: vec![0, 0, 0],
        };
        breeding.slots[0].state = 1;
        breeding.slots[0].flag = 0;
        let nursery = reborn_core::breeding::Nursery::new(breeding);
        // Palier de déblocage Social : 21_018, FUN_00526f88 (research 28 §5.1).
        let social_unlock = reborn_formats::tables_extra::parse_21_018(
            &std::fs::read(cache.join("tables/21_018.bin")).ok()?,
        )?
        .into_iter()
        .find(|record| record.name == "SOCIAL")?
        .unlock_level();
        // Le cadenas de la fiche 102 suit le niveau atteint (`FUN_00526f88`
        // pose le drapeau social, `004e590c` le relit).
        for pointer in POINTERS
            .into_iter()
            .chain([DRAWER])
            .chain((0..quest::STANDARD_ACTORS).map(|rank| 0x13 - rank))
            .chain(market.as_ref().into_iter().flat_map(|_| [51, 49]))
        {
            let anim = *hud.anims.get(pointer)?;
            Timeline::new(anim, &hud.aframes, hud.frames.len(), DEFAULT_TICK_MS)?;
            let start = anim.first_aframe as usize;
            for af in hud.aframes.get(start..start + anim.aframe_count as usize)? {
                if af.flags & 0x38 != 0 {
                    return None;
                }
                frames.push(aframe_index(af));
            }
        }
        for i in [52, 55, 79, 110] {
            frames.push(usize::try_from(rows[i][6]).ok()?);
        }
        frames.push(PADLOCK_FRAME);
        let buttons = Sprite::load(cache, rows[79][5], &frames)?;
        let header = load_header(cache, "1_005")?;
        let texture = load_font_texture(&cache.join("textures/1_005.png"), &header)?;
        let (advances, _) = font_metrics(&header);
        let texts = vec![
            lang.get("MessageHUD_Quest")?.to_owned(),
            lang.get("MessageHUD_Tools")?.to_owned(),
        ];
        let labels = Labels {
            header,
            texture,
            advances,
            texts,
        };
        if let Some(market) = &market {
            market.validate_cards(&labels, mapping)?;
        }
        if let Some(panel) = &panel {
            if labels.header.frames.len() != mapping.len() {
                return None;
            }
            let font = labels.font_with_map(Some(mapping))?;
            for caption in &panel.captions {
                validate(caption, &font, &labels.header)?;
            }
        }
        let font = labels.font()?;
        for text in &labels.texts {
            if !text.is_ascii() {
                return None;
            }
            validate(text, &font, &labels.header)?;
        }
        let header = load_header(cache, "1_004")?;
        let texture = load_font_texture(&cache.join("textures/1_004.png"), &header)?;
        let (advances, _) = font_metrics(&header);
        let texts = ACTIONS
            .iter()
            .map(|(_, key)| lang.get(key).map(str::to_owned))
            .collect::<Option<Vec<_>>>()?;
        let actions = Labels {
            header,
            texture,
            advances,
            texts,
        };
        let font = actions.font()?;
        for text in &actions.texts {
            validate(text, &font, &actions.header)?;
        }
        let hud = Self {
            actions,
            rows,
            buttons,
            portrait,
            bubble,
            bar_plate,
            bar_avatar,
            bar_avatar_paint,
            bar_balance_font,
            labels,
            messages,
            market,
            panel,
            kung_fu_panel,
            hatch: nursery_panel
                .as_ref()
                .and_then(|_| companion::Hatch::load(cache, lang, setting)),
            nursery_panel,
            nursery: std::cell::RefCell::new(nursery),
            nursery_spent: Cell::new(0),
            selected_family: None,
            other_members: Default::default(),
            nest_index: Cell::new(0),
            birth_camera: Cell::new(false),
            accelerated_at: Cell::new(None),
            arriving_species: Default::default(),
            acorns_spent: Cell::new(0),
            hearts_spent: Cell::new(0),
            level_prize: {
                let [nuts, coins] = level_up::prize(2, setting)?;
                [coins.into(), nuts.into()]
            },
            levels,
            collected: Cell::new(0),
            drops: harvest::Drops::load(cache, setting)?,
            order: None,
            pending_pair: None,
            stored_animals: Default::default(),
            from_inventory: false,
            purchases: [0; 3],
            tokens_gained: Cell::new(0),
            tokens_spent: Cell::new(0),
            daily_token_day: Cell::new(None),
            kung_fu_record: Cell::new(0),
            kung_fu_request: Cell::new(false),
            hatch_coins: Cell::new(0),
            arrival: Cell::new(None),
            reunion,
            members: Cell::new(companion::GUIDE6_SELECTION_STATE),
            breeding_reward,
            reward_earned: Cell::new(false),
            pending_rewards: Default::default(),
            quest_reward: Default::default(),
            quest_gains: Default::default(),
            snow_balance: Default::default(),
            clutter_acorns: Default::default(),
            nest_times,
            nest_dialog: None,
            land: land_dialog::Dialog::load(cache, lang),
            land_panel: land_dialog::Panel::load(cache, lang),
            land_active: false,
            land_panel_active: false,
            land_pick: None,
            land_wait: 0,
            land_spent: Cell::new(0),
            land_coins_spent: Cell::new(0),
            family_discounts: (|| Some([setting(798)?, setting(799)?, setting(800)?]))(),
            unlock_costs: [33, 34]
                .map(|key| setting(key).filter(|v| v.is_finite()).map(|v| v as i64)),
            instant_cap: setting(0x25).map(|v| v as i64),
            family: Cell::new(None),
            confirm_press: Cell::new(None),
            placement_press: Cell::new(None),
            game: std::cell::RefCell::new(game),
            quests: std::cell::RefCell::new(quests),
            habitat_entity,
            quest_entries: Default::default(),
            goals_open: Cell::new(None),
            goal_icons: Vec::new(),
            quest_panel: std::cell::RefCell::new(None),
            quest_def: Cell::new(None),
            guide_habitat: Cell::new(false),
            guide6: Cell::new(0),
            guide_polygon: Cell::new(None),
            go_pointer_task: std::cell::RefCell::new(None),
            quest_cache: cache.to_owned(),
            quest_lang: lang.clone(),
            rate,
            exit: std::cell::RefCell::new(None),
            second: std::cell::RefCell::new(None),
            second_dialogue: std::cell::RefCell::new(second_dialogue),
            quest_dialogue: std::cell::RefCell::new(quest_dialogue),
            quest_greeting: Cell::new(false),
            sid_glide: Cell::new(false),
            level_up,
            exit_clock: Cell::new(0),
            exit_last: Cell::new(0),
            naming_open: Cell::new(false),
            tutorial_over: Cell::new(false),
            village_name: RefCell::new(None),
            second_placed: Cell::new(false),
            focused_actor: Cell::new(None),
            step: Stage::Tools,
            page: None,
            menu: menu::Menu::load(cache, lang, mapping),
            drawer_open: false,
            social_unlock,
            step_started: Cell::new(0),
            line_height,
            space,
        };
        // 004c8b64 : 006cc45c crée les marcheurs, 006c57b8 ouvre la quête du
        // niveau puis 006cc798 active son porteur. Sans cet appel, la bulle
        // n'existe pas au chargement et le porteur reste à +0x310 nul
        // (immobile) jusqu'à la première fermeture du panneau de niveau.
        hud.open_quests();
        Some(hud)
    }

    pub(in crate::loading) fn draw(
        &self,
        screen: &LoadingScreen,
        size: [u32; 2],
        elapsed: u64,
        animal_arrow: Option<Vec2>,
    ) {
        if size[0].min(size[1]) < LOW_PROFILE_EDGE {
            return;
        }
        if self.levels.draw_story(self,screen, size, elapsed) {
            return;
        }
        // 0071eae8 puis 0073cb08 : la scène porte la bulle de quête de
        // l'acteur, et son rectangle sert au test de clic. `draw` de la scène
        // tourne avant celui-ci, la bulle apparaît donc à l'image suivante.
        if let Some(scene) = &screen.projection {
            if self.guide_habitat.replace(false) {
                scene.guide_to_habitat((get_time() * 1000.) as u64);
            }
            let mut entries = self.quest_entries.borrow_mut();
            for entry in entries.iter_mut() {
                if !entry.seen {
                    entry.rect = scene.quest_marker_rect(entry.marker);
                }
            }
            scene.set_quests(entries.iter().map(|e| (e.marker, !e.seen)));
        }
        // 004e7784 cas 2 : le second dialogue occupe l'écran dès la première
        // réplique ; pendant l'attente de 1000 ms, la scène reste visible.
        if let Some(second) = self.second.borrow().as_ref() {
            if !self.second_placed.replace(true) {
                if let Some(scene) = &screen.projection {
                    scene.place_second_story();
                }
            }
            // 006f3fdc démarre chaque 006f3dfc une seule fois.
            if let (Some(actor), Some(scene)) = (second.actor(), &screen.projection) {
                // `00499958` pose l'ancre de caméra à `(y − 160 / échelle)` :
                // l'acteur tombe alors 160 unités sous le milieu, à y = 480
                // sur 640, en bas de l'écran — comme sur la capture de
                // l'original du 31 décembre. `006f611c` l'appelle **sans
                // attendre le zoom** (`00504e98`) : l'ancre est donc posée
                // tout de suite avec le point monde de l'acteur, et
                // `update_camera` (`village.rs`) la re-dérive à chaque image
                // avec l'échelle courante du passage (1 → 2,2). Attendre le
                // `hud` de `sample` (`WAIT + MOVE`) ne tenait la caméra
                // centrée sur Sid pendant toute la réplique.
                if self.focused_actor.replace(Some(actor)) != Some(actor) {
                    scene.focus_story_actor(actor);
                    // 004e8604 → 006f3dfc(0) : la sortie commune de la file P55
                    // ancre la caméra sur Sid (acteur 0) et `00869bcc` la fait
                    // glisser. La réplique de Sid est due pendant ce glissement.
                    if arms_the_sid_glide(actor) {
                        self.sid_glide.set(true);
                    }
                }
            }
            // 006c7be0 : la file P55 finie (`006f56ac`), la caméra ancrée sur
            // Sid (`006f611c` → `00499958`, `008699d4`) et le village revenu,
            // `006c89b0(gestionnaire, +0x344, 0, 0)` est appelée, mais son
            // troisième argument n'est pas lu dans le corps de `006c89b0` :
            // aucune surface P24 n'est ouverte ici. Le panneau n'appartient
            // qu'au clic sur la bulle (`0071f160`). La fenêtre de dialogue qui
            // devrait prendre sa place n'est pas sourçable : research/189 et
            // UNKNOWNS U038.
            if second.shows_lines() {
                // Même horloge que `Habitat::update` (temps de la scène),
                // celle de l'ouverture de la file : `opened_ms` la porte.
                second.draw(screen, size, elapsed);
                return;
            }
        }
        // Réplique de Sid qui dit de cliquer sur la bulle de quête (capture
        // propriétaire du 30 décembre, research/193 et 206) : widget P55 d'une
        // seule ligne, posé sur le village. Le clic sur la bulle ouvre P24.
        // Elle est due **pendant** le glissement de la caméra vers Sid
        // (`00869bcc`), pas au retour au village : elle est donc posée ici,
        // avant les couches du tutoriel (panneau 0xb, marché, barre) qui
        // sortent de `draw` plus bas — c'étaient ces sorties qui la masquaient.
        let returned = self.sid_glide.get();
        let sid = self
            .quest_entries
            .borrow()
            .iter()
            .find(|e| e.marker.actor == 0 && !e.seen)
            .copied();
        let armed = sid.is_some();
        let shown = self.quest_greeting.get();
        if quest_greeting_due(returned, armed, shown) {
            if let Some(dialogue) = self.quest_dialogue.borrow_mut().as_mut() {
                dialogue.reopen(elapsed);
                self.quest_greeting.set(true);
            }
        }
        if self.quest_greeting.get() {
            if let Some(dialogue) = self.quest_dialogue.borrow().as_ref() {
                if !dialogue.closed() {
                    // Bas du panneau de la réplique : au-dessus la flèche
                    // orange qui désigne la bulle de quête. Sur la référence
                    // (1914 × 1048) le sommet de la flèche dépasse le haut de
                    // la bulle de 30 u et 45 u séparent le panneau de ce
                    // sommet : plafond = haut de bulle − 75 u.
                    let bas = quest_reply_bottom_cap(sid.and_then(|e| e.rect));
                    dialogue.draw_quest_reply(screen, size, elapsed, bas);
                    // La flèche orange qui désigne la bulle de quête : c'est
                    // la même que celle du tutoriel qui demande de cliquer sur
                    // l'habitat à pourvoir d'un ami (`POINTERS`, animations
                    // 50/52 de la planche des boutons P0, `01673110`).
                    // research/223 §2.
                    if let Some(rect) = sid.and_then(|e| e.rect) {
                        self.draw_quest_pointer(screen, size, elapsed, rect);
                    }
                }
            }
        }
        // `0071ee64` relance le porteur dès que `now − +0x320` dépasse
        // `0xfa1` ms (`IDLE_MS`) : c'est cette adresse qui remettait Sid en
        // marche sous sa bulle. Tant que la réplique est ouverte, l'acteur
        // qu'elle désigne est gelé. research/209.
        let open = self.quest_reply_open();
        let held = if open {
            sid.map(|e| e.marker.actor)
        } else {
            None
        };
        if let Some(scene) = &screen.projection {
            scene.hold_walker(held);
        }
        let w = (size[0] as f32 * (REFERENCE_HEIGHT / size[1] as f32)) as u32;
        let Some(view) = Viewport::new([w, 640], size) else {
            return;
        };
        let unit = vec2(size[0] as f32 / w as f32, size[1] as f32 / REFERENCE_HEIGHT);
        if let Some(panel) = self.quest_reward.borrow().as_ref() {
            panel.draw(self, screen, view, unit, w as i32);
            return;
        }
        if self.purchase_dialog().is_some() {
            if matches!(self.page, Some(DrawerPage::Market)) {
                if let Some(market) = &self.market {
                    market.draw(
                        screen,
                        self,
                        unit,
                        w as i32,
                        elapsed.saturating_sub(self.step_started.get()),
                        view,
                    );
                }
            } else if let Some(selection) = &self.selected_family {
                selection
                    .panel
                    .draw(self, screen, unit, w as i32, elapsed, view);
            }
            if let Some(panel) = &self.nursery_panel {
                panel.draw_confirmation(self, screen, view, unit, w as i32);
            }
            return;
        }
        // Panneau 0xb (P=11, 19_011), au-dessus de P0 : bras 563060 et 565c88.
        let draw_level = || {
            if let Some(panel) = &self.level_up {
                panel.draw(
                    screen,
                    view,
                    unit,
                    w as i32,
                    REFERENCE_HEIGHT as i32,
                    self.game.borrow().level,
                    self.space,
                    self.line_height,
                    elapsed.saturating_sub(
                        self.levels.opened.get().unwrap_or(self.step_started.get()),
                    ),
                );
            }
        };
        if self.levels.opened.get().is_some() && self.guide6.get() != 0 {
            draw_level();
            return;
        }
        if let Some(page) = &self.page {
            match page {
                DrawerPage::Market => {
                    if let Some(market) = &self.market {
                        market.draw(
                            screen,
                            self,
                            unit,
                            w as i32,
                            elapsed.saturating_sub(self.step_started.get()),
                            view,
                        );
                    }
                }
                DrawerPage::Nursery => {
                    if let Some(panel) = &self.nursery_panel {
                        panel.draw(self, screen, view, unit, w as i32);
                    }
                }
                DrawerPage::Book(book) => book.draw(self, screen, view, w as i32, unit),
            }
            return;
        }
        if let Some(menu) = self.menu.as_ref().filter(|m| m.open()) {
            menu.draw(screen, view, w as i32, unit, elapsed);
            return;
        }
        if let Some(habitat) = screen
            .projection
            .as_ref()
            .and_then(|s| s.selected_habitat())
        {
            let kung_fu = screen
                .projection
                .as_ref()
                .is_some_and(|s| s.selected_kung_fu());
            if kung_fu {
                if let Some(panel) = &self.kung_fu_panel {
                    let production = screen
                        .projection
                        .as_ref()
                        .and_then(|s| s.kung_fu_production(p6_clock::now_ms()));
                    if let Some((remaining, tokens)) = production {
                        panel.draw(self, screen, unit, w as i32, view, remaining, tokens);
                    }
                }
            } else if habitat {
                if let Some(selection) = &self.selected_family {
                    selection
                        .panel
                        .draw(self, screen, unit, w as i32, elapsed, view);
                }
            } else if let Some(panel) = &self.panel {
                panel.draw_other(self, screen, unit, w as i32, view);
            }
            return;
        }
        if self.guide6.get() == GUIDE6_TARGET {
            if let Some(scene) = &screen.projection {
                let now = (get_time() * 1000.) as u64;
                self.guide_polygon.set(scene.guide_target_polygon(w, now));
                // 006faaf8..006fab30 : flèche du pas 1 pointée sur la cible
                // +0x68 par `006f6d24(UI+0x3b8, cible, direction 1, 0, 0, 0,
                // 0)` ; 01673110[1] = 52 (table de libiceage.so).
                let anchor = scene.guide_target_arrow(w, now);
                if let Some(source) = guide_arrow_source(self.guide6.get(), anchor) {
                    self.draw_guide_pointer(unit, elapsed, source);
                }
            }
        } else if let (Some(task), Some(scene)) =
            (self.active_go_pointer_task(), screen.projection.as_ref())
        {
            let now = (get_time() * 1000.) as u64;
            let arrow_height = self.pointer_frame_height(GO_POINTER, elapsed).unwrap_or(0.);
            if let Some(source) = scene.go_target_arrow(w, &task, now, arrow_height) {
                self.draw_pointer(GO_POINTER, source, elapsed, unit);
            }
        }
        {
            let mut guard = self.quest_panel.borrow_mut();
            if let Some(panel) = guard.as_mut() {
                if panel
                    .refresh_counts(&self.quests.borrow(), &self.quest_cache)
                    .is_none()
                {
                    eprintln!("U038 : mise à jour des compteurs P8 impossible.");
                }
                panel.draw(screen, view, unit, w as i32, elapsed);
                return;
            }
        }
        // Tutoriel 6 : P6 ouvert par le clic sur l'habitat cible (006fa8d4
        // n'ouvre rien lui-même ; le clic normal sélectionne l'habitat).
        if self.guide6.get() == GUIDE6_PANEL {
            if let Some(panel) = &self.panel {
                let p = Vec2::from(mouse_position()) / unit;
                if is_mouse_button_pressed(MouseButton::Left) {
                    self.confirm_press.set(panel.hit(p, w as i32).then_some(p));
                }
                panel.draw(
                    self,
                    screen,
                    unit,
                    w as i32,
                    elapsed.saturating_sub(self.step_started.get()),
                    view,
                );
                return;
            }
        }
        if self.guide6.get() == GUIDE6_REWARD {
            if let Some(panel) = &self.breeding_reward {
                panel.draw(self, screen, view, unit, w as i32);
            }
            return;
        }
        if self.guide6.get() == GUIDE6_REUNION {
            if let Some(panel) = &self.reunion {
                panel.draw(self, screen, view, unit, w as i32);
            }
            return;
        }
        if self.guide6.get() == GUIDE6_HATCH {
            if let Some(hatch) = &self.hatch {
                let touch = is_mouse_button_down(MouseButton::Left)
                    .then(|| Vec2::from(mouse_position()) / unit);
                if hatch.advance(elapsed, touch, w as i32) {
                    self.hatch_coins.set(self.hatch_coins.get() + hatch.coins());
                    self.place_egg(elapsed);
                } else {
                    hatch.draw(self, screen, view, unit, w as i32);
                }
            }
            return;
        }
        self.tick_nest(elapsed);
        // P30 (`0x1e`) : nurserie ouverte par `004cc148` (research/212).
        if matches!(
            self.guide6.get(),
            GUIDE6_P30 | GUIDE6_CONFIRM | GUIDE6_READY
        ) {
            if let Some(panel) = &self.nursery_panel {
                panel.draw(self, screen, view, unit, w as i32);
                // 016731e0[4] → 006fa868 → 006f87e0, direction 2.
                let point = if self.guide6.get() == GUIDE6_CONFIRM {
                    panel.draw_confirmation(self, screen, view, unit, w as i32)
                } else {
                    panel.pointer(w as i32)
                };
                self.draw_pointer(51, point, elapsed, unit);
                return;
            }
        }
        if let Some(family) = self.family.get() {
            if family.stage == Stage::AnimalPanel && !family.busy() {
                if let Some(panel) = &self.panel {
                    let p = Vec2::from(mouse_position()) / unit;
                    if is_mouse_button_pressed(MouseButton::Left) {
                        self.confirm_press.set(panel.hit(p, w as i32).then_some(p));
                    }
                    panel.draw(
                        self,
                        screen,
                        unit,
                        w as i32,
                        elapsed.saturating_sub(self.step_started.get()),
                        view,
                    );
                }
                return;
            }
            // 00497640 : le panneau 0xb est un panneau de la pile, posé
            // au-dessus de P0 (bras 563060 et 565c88). En fin de file
            // (`Stage::Exhausted`), la couche P0 reste donc peinte sous lui.
            if !draws_p0_layer(family.stage, self.level_up_open()) {
                return;
            }
        }
        if let Some(market) = &self.market {
            if self.step == Stage::Market {
                return market.draw(
                    screen,
                    self,
                    unit,
                    w as i32,
                    elapsed.saturating_sub(self.step_started.get()),
                    view,
                );
            }
        }
        let pos = |i| position(&self.rows, i, w as i32);
        let center =
            |i: usize| pos(i) + vec2((self.rows[i][5] >> 1) as f32, (self.rows[i][6] >> 1) as f32);
        let frame = |i: usize| self.rows[i][6] as usize;
        // 0055e500 peint les images par indice croissant.
        if bar_visible(self.step) {
            for i in BAR_ROWS {
                let sprite = if i == BAR_AVATAR_ROW {
                    &self.bar_avatar
                } else {
                    &self.bar_plate
                };
                if let Some(sprite) = sprite {
                    let s = bar_paint_scale(&self.rows[i], unit, w as i32);
                    let pos = bar_position(&self.rows, i, w as i32);
                    let (offset, fit) = if i == BAR_AVATAR_ROW {
                        let Some(paint) = self.bar_avatar_paint else {
                            continue;
                        };
                        paint
                    } else {
                        (Vec2::ZERO, Vec2::ONE)
                    };
                    if i == 11 {
                        // 0059abb8 → 005c3d84 et 005c48b8 : fiche 8 sous le masque 9.
                        let game = self.game.borrow();
                        if game.xp > 0 {
                            let ratio = game.xp as f32 / self.levels.threshold(game.level) as f32;
                            let right = bar_position(&self.rows, 9, w as i32).x
                                + (self.rows[9][5] as f32 * ratio).trunc();
                            market::set_clip(Some((0, 0, (right * unit.x) as i32, size[1] as i32)));
                            sprite.draw(
                                frame(8),
                                bar_position(&self.rows, 8, w as i32) * unit,
                                unit * bar_paint_scale(&self.rows[8], unit, w as i32),
                            );
                            market::set_clip(None);
                        }
                    }
                    sprite.draw(
                        self.rows[i][6] as usize,
                        (pos + offset) * unit,
                        unit * s * fit,
                    );
                }
            }
            // 00730534 : les deux montants du portefeuille du profil
            // (`00808580(0)` et `(1)`, 5000 / 20 sur profil neuf, 0080834c),
            // formatés comme les soldes de P19 puis centrés dans les fiches
            // 59 et 60 (police 0x51b = 1_001, palette 0, alignement 3,
            // opacité 255, research/98).
            if let Some(face) = self.bar_balance_font.as_ref() {
                if let Some(font) = face.font() {
                    let wallet = self.family.get().map(|f| bar_wallet(self.wallet(f)));
                    let level = self.game.borrow().level as i64;
                    let name = self.village_name.borrow();
                    let [xp_alpha, title_alpha] = self.levels.intensities(elapsed);
                    let game = self.game.borrow();
                    if xp_alpha > 0. && level > 1 && game.xp > 0 {
                        let percent =
                            game.xp as f32 / self.levels.threshold(game.level) as f32 * 100.;
                        let content = format!("{}%", percent as u32);
                        let pos = bar_text_center(&self.rows, 9, w as i32)
                            + vec2(5., 2. + baseline(&face.header, 1.));
                        let mut item = loading_text(&font, &content, pos.to_array());
                        item.effect.alpha = xp_alpha;
                        screen.paint(&compose(view, &[item]), [1.; 3], &face.texture);
                    }
                    for (i, text) in bar_texts(wallet, level, &self.quest_lang, name.as_deref()) {
                        let scale = if i == BAR_LEVEL_ROW {
                            1.
                        } else {
                            (f32::from(self.rows[i][5]) / font.line_width(&text)).min(1.)
                        };
                        let center = bar_text_center(&self.rows, i, w as i32)
                            + vec2(0., baseline(&face.header, scale));
                        let opacity = if i == BAR_TITLE_ROW { title_alpha } else { 1. };
                        if opacity > 0. {
                            text_layer_fade(
                                screen,
                                view,
                                &face.texture,
                                &font,
                                &text,
                                center,
                                [scale, opacity],
                            );
                        }
                    }
                }
            }
        }
        let Some(labels) = self.labels.font_with_map(screen.mapping.as_deref()) else {
            return;
        };
        if self.drawer_open {
            let h = &self.buttons.header;
            let Some(t) =
                Timeline::new(h.anims[DRAWER], &h.aframes, h.frames.len(), DEFAULT_TICK_MS)
            else {
                return;
            };
            let pose = t.sample(elapsed.saturating_sub(self.step_started.get()), 1);
            let (origin, flags) = pose.placement(pos(78).to_array(), [1.; 2], 1., 0);
            if let Some(frame) = pose.frame {
                self.buttons
                    .draw_flags(frame, Vec2::from_array(origin) * unit, unit, flags);
            }
            if pose.finished && self.social_locked() {
                self.buttons
                    .draw(PADLOCK_FRAME, pos(SOCIAL_LOCK_ROW) * unit, unit);
            }
            // 005a4b90 teste la hauteur logique (640 ici), pas la fenêtre.
            if pose.finished {
                let Some(font) = self.actions.font_with_map(screen.mapping.as_deref()) else {
                    return;
                };
                for ((i, _), text) in ACTIONS.iter().zip(&self.actions.texts) {
                    text_layer(
                        screen,
                        view,
                        &self.actions.texture,
                        &font,
                        text,
                        center(*i) + vec2(0., baseline(&self.actions.header, 1.)),
                        1.,
                    );
                }
            }
        }
        if let Some(pose) = self.goals_pose(elapsed) {
            let (origin, flags) = pose.placement(pos(39).to_array(), [1.; 2], 1., 0);
            if let Some(f) = pose.frame {
                self.buttons
                    .draw_flags(f, Vec2::from_array(origin) * unit, unit, flags);
            }
            for (rank, icon) in self.goal_icons.iter().enumerate() {
                if let Some(at) = self.goal_center(rank, w as i32, elapsed) {
                    let row = 40 + rank * 2;
                    if let Some(icon) = icon {
                        icon.draw_icon(at, &self.rows[row + 1], unit);
                    }
                }
            }
        }
        for ((button, label), text) in [(52, 58), (79, 82)].into_iter().zip(&self.labels.texts) {
            if button != 79 || !self.drawer_open {
                self.buttons.draw(frame(button), pos(button) * unit, unit);
            }
            let scale = (self.rows[label][5] as f32 / labels.line_width(text)).min(1.);
            text_layer(
                screen,
                view,
                &self.labels.texture,
                &labels,
                text,
                center(label) + vec2(0., baseline(&self.labels.header, scale)),
                scale,
            );
        }
        if let (Some(text), Some(face)) = (self.quest_badge(), self.bar_balance_font.as_ref()) {
            self.buttons.draw(frame(55), pos(55) * unit, unit);
            if let Some(font) = face.font() {
                text_layer(
                    screen,
                    view,
                    &face.texture,
                    &font,
                    &text,
                    center(56) + vec2(0., baseline(&face.header, 1.)),
                    1.,
                );
            }
        }
        if self.level_up_open() {
            draw_level();
            return;
        }
        // 006fa984 / 006fab60 : consignes P0, direction 0 (01673110).
        if let Some((index, row)) = currency_hint(self.guide6.get()) {
            let (message, frame) = &self.messages[index];
            self.draw_consigne(
                screen,
                view,
                unit,
                w as i32,
                elapsed,
                message,
                *frame,
                49,
                Some(bar_position(&self.rows, row, w as i32) + vec2(0., 20.)),
            );
            return;
        }
        // Cas 2 (006faf54) : 006f6830(manager, 0) masque la bulle ; le
        // panneau 0x13 ouvert par FUN_00494228 n'est pas encore décodé (U030).
        let step = match self.step() {
            Stage::Tools => Some(0),
            Stage::Shop => Some(1),
            Stage::Animal => Some(2),
            _ => None,
        };
        if let Some(step) = step {
            let Some((message, bubble_frame)) = self.messages.get(step) else {
                return;
            };
            // Pas 0 : (X79, Y79−50) ; pas 1 : (X87−50, Y87) (006f8860/006faf54).
            let source = match step {
                0 => Some(pos(79) - vec2(0., 50.)),
                1 => Some(pos(87) - vec2(50., 0.)),
                _ => animal_arrow,
            };
            self.draw_consigne(
                screen,
                view,
                unit,
                w as i32,
                elapsed,
                message,
                *bubble_frame,
                POINTERS[step],
                source,
            );
        }
    }

    /// Flèche de pointage du guidage : `006f6d24` pose l'animation
    /// `01673110[direction]` de la planche `24_004` sur le point projeté de la
    /// cible (`00869888`). Même échantillonnage que les flèches de P0.
    fn draw_guide_pointer(&self, unit: Vec2, elapsed: u64, source: Vec2) {
        let h = &self.buttons.header;
        let Some(anim) = h.anims.get(GUIDE_POINTER) else {
            return;
        };
        let Some(t) = Timeline::new(*anim, &h.aframes, h.frames.len(), DEFAULT_TICK_MS) else {
            return;
        };
        let pose = t.sample(elapsed.saturating_sub(self.step_started.get()), 0);
        let (origin, flags) = pose.placement(source.to_array(), [1.; 2], 1., 0);
        if let Some(frame) = pose.frame {
            self.buttons
                .draw_flags(frame, Vec2::from_array(origin) * unit, unit, flags);
        }
    }

    /// Point désigné par la flèche orange de la bulle de quête, en unité 640 :
    /// le centre du **bord haut** de la bulle, comme le pointeur du tutoriel
    /// au-dessus de l'habitat. La flèche est donc posée **au-dessus** de la
    /// bulle, pointe sur son bord haut. research/223 §7.
    fn quest_pointer_target(anchor: [f32; 4]) -> Vec2 {
        vec2(anchor[0] + anchor[2] * 0.5, anchor[1])
    }

    /// La flèche orange de la réplique de Sid : **la même** que la flèche de
    /// pointage du tutoriel (`POINTERS[0]`, animation 50 de la planche des
    /// boutons P0, `01673110`), posée par la même mécanique que
    /// `draw_consigne` : `pose.placement` reçoit le point désigné.
    fn draw_quest_pointer(
        &self,
        screen: &LoadingScreen,
        size: [u32; 2],
        now: u64,
        anchor: [f32; 4],
    ) {
        let w = (size[0] as f32 * (REFERENCE_HEIGHT / size[1] as f32)) as u32;
        let Some(viewport) = Viewport::new([w, 640], size) else {
            return;
        };
        let unit = vec2(size[0] as f32 / w as f32, size[1] as f32 / REFERENCE_HEIGHT);
        let h = &self.buttons.header;
        let Some(anim) = h.anims.get(POINTERS[0]).copied() else {
            return;
        };
        let Some(timeline) = Timeline::new(anim, &h.aframes, h.frames.len(), DEFAULT_TICK_MS)
        else {
            return;
        };
        let pose = timeline.sample(now.saturating_sub(self.step_started.get()), 0);
        let Some(frame) = pose.frame else {
            return;
        };
        let target = Self::quest_pointer_target(anchor);
        let (origin, flags) = pose.placement(target.to_array(), [1.; 2], 1., 0);
        self.buttons
            .draw_flags(frame, Vec2::from_array(origin) * unit, unit, flags);
        let _ = viewport;
    }

    /// Fiches 107, 109, 110 et 113 du HUD P0 : portrait, bulle, bouton, texte
    /// (005540c4, 00578600 et 005c4bf0, research/79). La flèche est l'animation
    /// de pointage de `01673110` ; `None` la laisse absente (pas Animal sans
    /// cible, 006faf54).
    #[allow(clippy::too_many_arguments)]
    fn draw_consigne(
        &self,
        screen: &LoadingScreen,
        view: Viewport,
        unit: Vec2,
        w: i32,
        elapsed: u64,
        message: &str,
        bubble_frame: usize,
        pointer: usize,
        source: Option<Vec2>,
    ) {
        let pos = |i| position(&self.rows, i, w);
        let center =
            |i: usize| pos(i) + vec2((self.rows[i][5] >> 1) as f32, (self.rows[i][6] >> 1) as f32);
        let frame = |i: usize| self.rows[i][6] as usize;
        self.portrait.draw(frame(107), pos(107) * unit, unit);
        self.bubble.draw(bubble_frame, pos(109) * unit, unit * HD);
        self.buttons.draw(frame(110), pos(110) * unit, unit);
        let font = Font::new(
            Atlas {
                id: 2,
                header: &screen.font_header,
            },
            screen.mapping.as_deref(),
            &screen.advances,
            self.space,
            self.line_height,
        );
        let origin = center(113) + vec2(0., baseline(&screen.font_header, 1.))
            - vec2(
                0.,
                (message.lines().count() - 1) as f32 * self.line_height / 2.,
            );
        text_layer(screen, view, &screen.font_atlas, &font, message, origin, 1.);
        let Some(source) = source else {
            return;
        };
        self.draw_pointer(pointer, source, elapsed, unit);
    }

    fn draw_pointer(&self, pointer: usize, source: Vec2, elapsed: u64, unit: Vec2) {
        let h = &self.buttons.header;
        if let Some(t) = Timeline::new(
            h.anims[pointer],
            &h.aframes,
            h.frames.len(),
            DEFAULT_TICK_MS,
        ) {
            let pose = t.sample(elapsed.saturating_sub(self.step_started.get()), 0);
            let (origin, flags) = pose.placement(source.to_array(), [1.; 2], 1., 0);
            if let Some(frame) = pose.frame {
                self.buttons
                    .draw_flags(frame, Vec2::from_array(origin) * unit, unit, flags);
            }
        }
    }

    /// `0078baac(sprite, frame, 0, &rect)` lit la hauteur du premier module.
    fn pointer_frame_height(&self, pointer: usize, elapsed: u64) -> Option<f32> {
        use reborn_formats::bsprite::{fmodule_index, Module};
        let header = &self.buttons.header;
        let animation = *header.anims.get(pointer)?;
        let timeline = Timeline::new(
            animation,
            &header.aframes,
            header.frames.len(),
            DEFAULT_TICK_MS,
        )?;
        let frame = header.frames.get(
            timeline
                .sample(elapsed.saturating_sub(self.step_started.get()), 0)
                .frame?,
        )?;
        let fmodule = header.fmodules.get(usize::from(frame.first_fmodule))?;
        match header.modules.get(fmodule_index(fmodule))? {
            Module::Image { h, .. } => Some(f32::from(*h)),
            _ => None,
        }
    }

    fn active_go_pointer_task(&self) -> Option<reborn_formats::quests::TaskDef> {
        let (quest, task) = self.go_pointer_task.borrow().clone()?;
        if self.quests.borrow().is_task_done(&quest, &task.name) {
            self.go_pointer_task.replace(None);
            None
        } else {
            Some(task)
        }
    }

    pub(in crate::loading) fn framing_purchase(&self) -> bool {
        self.family
            .get()
            .is_some_and(|family| family.framing_purchase())
    }

    pub(in crate::loading) fn effect(&self, ms: u64) -> Option<(usize, u64)> {
        self.family.get()?.effect(ms)
    }
    /// Le panneau `0x33` (nom du village) est ouvert dans la coquille.
    pub(in crate::loading) fn set_naming_open(&self, open: bool) {
        self.naming_open.set(open);
    }

    /// Nom affiché par le HUD (`FUN_0049b4d0`).
    pub(in crate::loading) fn set_village_name(&self, name: Option<String>) {
        *self.village_name.borrow_mut() = name;
    }

    /// Chaîne du tutoriel vidée : nurserie faite, récompense de `Breeding1`
    /// versée, répliques des pièces et des glands refermées.
    pub(in crate::loading) fn tutorial_over(&self) -> bool {
        self.tutorial_over.get()
    }

    pub(in crate::loading) fn update(&self, elapsed: u64) {
        self.tick_exit_clock(elapsed);
        if self.levels.blocked() || self.quest_reward.borrow().is_some() {
            return;
        }
        self.advance_arrival(elapsed);
        if self.tutorial_over() {
            self.tick_nest(elapsed);
        }
        if !matches!(self.guide6.get(), GUIDE6_REUNION | GUIDE6_REWARD)
            && currency_hint(self.guide6.get()).is_none()
            && self.quest_panel.borrow().is_none()
            && self.quest_entries.borrow().iter().any(|e| {
                let log = self.quests.borrow();
                log.is_completed(&log.defs[e.index].name)
            })
        {
            self.open_quests();
        }
        if self.can_edit() && self.show_next_reward(elapsed) {
            return;
        }
        let tail = self
            .second
            .borrow_mut()
            .as_mut()
            .and_then(|second| second.update(elapsed));
        if tail.is_some() {
            // 004e7784, queue commune 003f6a98 : 0050b734(UI, 2, 0) est la
            // relance « notez le jeu », pas une étape du tutoriel.
            match self.rate {
                Some(rate) if rate.fires(2) => {
                    eprintln!(
                        "0050b734(UI, 2, 0) : palier {} → relance « notez le jeu » (IOS_RateGame_Rate_MSG).",
                        rate.first_level
                    );
                }
                Some(rate) => eprintln!(
                    "0050b734(UI, 2, 0) : niveau 2 sous le palier {} (21_000 0x142), sortie sans effet.",
                    rate.first_level
                ),
                None => eprintln!("0050b734 : réglages 0x142/0x143 absents (U038)."),
            }
        }
        let Some(mut family) = self.family.get() else {
            return;
        };
        let before = family.stage;
        family.update(elapsed);
        self.family.set(Some(family));
        if before == Stage::Placement && family.stage != before {
            // Notification 3 après l’effet de pose. Le compagnon adulte
            // ne déclenche aucun événement de nurserie (10 ou 11).
            if let Some(entity) = &self.habitat_entity {
                self.quests.borrow_mut().on_village_placed(entity, elapsed);
            }
        }
        if family.stage != before {
            self.step_started.set(elapsed);
            eprintln!(
                "Tutoriel {:?}, solde local {}.",
                family.stage,
                family.coins()
            );
        }
        self.drive_exit(elapsed);
    }

    // FUN_00492a4c : cumul des deltas bornés à 200 ms dans UI+0xcd0.
    fn tick_exit_clock(&self, elapsed: u64) {
        let delta = elapsed.saturating_sub(self.exit_last.get());
        self.exit_last.set(elapsed);
        self.exit_clock
            .set(exit_clock_add(self.exit_clock.get(), delta));
    }

    /// 006f6aac → 004cc21c → 004aca24 : la file vidée arme UI+0x11ff6 ; P0 au
    /// sommet et bit 1 de UI+0xcd1 accordent l'XP de sortie, qui passe le
    /// profil au niveau 2 et ouvre le panneau 0xb (00526f88, 00497640).
    fn drive_exit(&self, elapsed: u64) {
        // Le panneau `0x33` occupe le sommet : `004aca24` n'accorde pas l'XP
        // de sortie tant que le nom du village n'est pas validé.
        if exit_award_blocked(self.step(), self.naming_open.get()) {
            return;
        }
        let level = self.game.borrow().level;
        let mut slot = self.exit.borrow_mut();
        // 004cc21c : UI+0x3b8 (gestionnaire du tutoriel) est présent, niveau < 2.
        let exit = slot.get_or_insert_with(|| TutorialExit::at_queue_exhausted(true, level));
        if *exit != TutorialExit::XpArmed {
            return;
        }
        // P0 (19_000) reste le panneau inférieur de la pile à cette étape :
        // 004aca24 lit l'identifiant du sommet (`UI+0x240`), pas un panneau
        // de tutoriel.
        let mut game = self.game.borrow_mut();
        if exit.award_exit_xp(Some(0), cd1_bit1(self.exit_clock.get()), &mut game) {
            self.step_started.set(elapsed);
            eprintln!(
                "Sortie du tutoriel : niveau {} (00526f88), panneau {:#x} ouvert (00497640).",
                game.level, LEVEL_UP_PANEL
            );
            eprintln!(
                "Panneau 0xb : {} (19_011, P=11).",
                if self.level_up.is_some() {
                    "composition chargée"
                } else {
                    "composition indisponible, U038"
                }
            );
        }
    }

    /// 004bcc38(UI, 0xb) puis 004d1858 → 004e7784 cas 2. La commande native
    /// est la zone cliquable du bouton CONTINUE (fiche 18, 168 × 71 sous le
    /// sprite 17) : 00553e64 → 005540c4 cas 0xb → 004d1858.
    fn release_exit(&mut self, elapsed: u64, point: Vec2, width: i32) -> Option<bool> {
        if let Some(second) = self.second.borrow_mut().as_mut() {
            return Some(second.release());
        }
        let mut slot = self.exit.borrow_mut();
        let exit = slot.as_mut()?;
        if *exit != TutorialExit::LevelUpPanel {
            return None;
        }
        // Hors de la zone du bouton, le panneau reste ouvert.
        if !self
            .level_up
            .as_ref()
            .is_some_and(|panel| panel.hit(point, width, REFERENCE_HEIGHT as i32))
        {
            return Some(false);
        }
        if !exit.close_panel(LEVEL_UP_PANEL) {
            return None;
        }
        // 004d1858 appelle 006c57b8 avant 004e7784 : `004bcc38(UI, 0xb)` a
        // posé `UI+0xabe = 0x100`, dont l'octet bas est nul, donc la garde
        // `*(char *)(UI+0xabe) == 0` passe (`UI+0xac0` est nul ici).
        // 006c9af0 → 006ca0c0 (mode 1/2) → 006ca48c : la quête ouverte à ce
        // niveau devient active avec le message `Quest_NewQuest`.
        self.open_quests();
        if !exit.after_level_panel_close(elapsed, EXIT_SKIP_B34, EXIT_UI_17F2) {
            return None;
        }
        let Some(dialogue) = self.second_dialogue.borrow_mut().take() else {
            eprintln!("Second dialogue indisponible (19_055 ou .LANG) : U038.");
            return Some(true);
        };
        // 004e7784 : l'attente de 1000 ms (006f3c24) court sur l'horloge de
        // la scène, la même que `Habitat::update` ; mélanger `get_time()`
        // décalait la fin d'attente d'un temps arbitraire.
        let now = elapsed;
        match super::SecondScreen::open(*exit, dialogue, now) {
            Some(second) => {
                self.second.borrow_mut().replace(second);
                eprintln!("Second dialogue ouvert (004e7784 cas 2), attente 1000 ms.");
            }
            None => eprintln!("Second dialogue refusé hors niveau 2 : U038."),
        }
        Some(true)
    }

    // 004cfbf8 puis 0055dd84 : les modules de la dernière image de
    // la fiche 39 donnent les pivots des fiches 40, 42, ... de P0.
    fn goals_pose(&self, now: u64) -> Option<reborn_core::anim::Pose> {
        let age = now.saturating_sub(self.goals_open.get()?);
        let last = self.quest_entries.borrow().len().checked_sub(1)?;
        let h = &self.buttons.header;
        Some(
            Timeline::new(
                *h.anims.get(0x13 - last)?,
                &h.aframes,
                h.frames.len(),
                DEFAULT_TICK_MS,
            )?
            .sample(age, 1),
        )
    }

    fn goal_center(&self, rank: usize, width: i32, now: u64) -> Option<Vec2> {
        let pose = self.goals_pose(now)?;
        if !pose.finished {
            return None;
        }
        let h = &self.buttons.header;
        let f = h.frames.get(pose.frame?)?;
        if rank >= usize::from(f.fmodule_count) {
            return None;
        }
        let m = h.fmodules.get(usize::from(f.first_fmodule) + rank)?;
        Some(position(&self.rows, 39, width) + vec2(f32::from(m.x), f32::from(m.y)))
    }

    // 0059a65c : nombre de rangs de 006c7e48(-1), en décimal.
    fn quest_badge(&self) -> Option<String> {
        let count = self.quest_entries.borrow().len();
        (count > 0).then(|| count.to_string())
    }

    // 005e0850 cas 9. Une entrée terminée quitte la liste au même
    // rafraîchissement qui la met en attente, même lors d'un changement de niveau.
    fn open_quests(&self) {
        {
            let log = self.quests.borrow();
            let mut queue = self.pending_rewards.borrow_mut();
            for entry in self.quest_entries.borrow().iter() {
                let name = &log.defs[entry.index].name;
                if log.is_completed(name) && !(name == "Breeding1" && self.reward_earned.get()) {
                    queue.push_back(entry.index);
                }
            }
        }
        quest::refresh(
            &mut self.quest_entries.borrow_mut(),
            &mut self.quests.borrow_mut(),
            self.game.borrow().level,
        );
        self.goals_open.set(None);
    }

    fn show_next_reward(&self, elapsed: u64) -> bool {
        let Some(index) = self.pending_rewards.borrow_mut().pop_front() else {
            return false;
        };
        let log = self.quests.borrow();
        let def = &log.defs[index];
        let Some(panel) = companion::QuestReward::load(&self.quest_cache, &self.quest_lang, def)
        else {
            eprintln!("U038 : P9 indisponible pour {}", def.name);
            return false;
        };
        let [coins, nuts] = self.quest_gains.get();
        self.quest_gains
            .set([coins + panel.coins, nuts + panel.nuts]);
        if panel.xp > 0 {
            self.gain_xp(panel.xp, elapsed);
        }
        self.quest_reward.replace(Some(panel));
        true
    }

    fn bubble_at(&self, p: Vec2) -> Option<quest::Entry> {
        self.quest_entries
            .borrow()
            .iter()
            .find(|e| !e.seen && e.rect.is_some_and(|r| quest::inside(r, p.x, p.y)))
            .copied()
    }

    fn select_quest(
        &self,
        entry: quest::Entry,
        scene: Option<&crate::loading::village::Projection>,
    ) {
        self.goals_open.set(None);
        self.quest_def.set(Some(entry.index));
        if entry.accepted {
            let mut log = self.quests.borrow_mut();
            log.active = Some(log.defs[entry.index].name.clone());
            drop(log);
            self.show_quest(quest::Phase::Tasks, scene);
        } else {
            self.show_quest(quest::CLICK_PHASE, scene);
        }
    }

    /// 0071f160 ouvre P24 sur +52, 004e5064 réentre dans 006c89b0 avec
    /// +52 effacé. La définition vient du même rang aux deux passages.
    fn show_quest(&self, phase: quest::Phase, scene: Option<&crate::loading::village::Projection>) {
        let log = self.quests.borrow();
        let def = match phase {
            quest::Phase::Intro => self
                .quest_def
                .get()
                .and_then(|i| log.defs.get(i).filter(|def| !log.is_completed(&def.name))),
            quest::Phase::Tasks => log.active_def(),
        };
        let Some(def) = def else { return };
        let Some(panel) =
            quest::Panel::load(&self.quest_cache, &self.quest_lang, def, &log, phase, scene)
        else {
            eprintln!(
                "U038 : composition {:?} indisponible pour {}.",
                phase, def.name
            );
            return;
        };

        if phase == quest::Phase::Intro {
            if let Some(entry) = self
                .quest_entries
                .borrow_mut()
                .iter_mut()
                .find(|e| Some(e.index) == self.quest_def.get())
            {
                entry.seen = true;
                entry.rect = None;
            }
        }
        self.quest_panel.replace(Some(panel));
        eprintln!(
            "006c89b0 : {} → {:?}, acteur {}.",
            def.name, phase, def.intro_flag
        );
    }

    pub(in crate::loading) fn press_animal(&self, point: Vec2, inside: bool) {
        self.confirm_press.set(inside.then_some(point));
    }

    // 0049b4d0 et 00526588. Ne publier la nouvelle langue qu'une fois
    // toutes les ressources du menu et du tiroir disponibles.
    pub(in crate::loading) fn apply_menu_language(&mut self) -> Option<String> {
        let menu = self.menu.as_mut()?;
        let index = menu.requested_language()?;
        if !matches!(index,0..=4|8..=10|13) {
            return None;
        }
        let cache = &self.quest_cache;
        let lang = LoadedLang::load(&cache.join(format!("lang/22.pak_{index:03}.bin")))?;
        let name = lang.get("MessageHUD_Name")?.to_owned();
        let labels = vec![
            lang.get("MessageHUD_Quest")?.to_owned(),
            lang.get("MessageHUD_Tools")?.to_owned(),
        ];
        let actions = ACTIONS
            .iter()
            .map(|(_, key)| lang.get(key).map(str::to_owned))
            .collect::<Option<Vec<_>>>()?;
        let translated = menu.translated_resources(cache, &lang)?;
        menu.translated(translated);
        self.labels.texts = labels;
        self.actions.texts = actions;
        self.quest_lang = lang;
        Some(name)
    }

    pub(in crate::loading) fn menu_open(&self) -> bool {
        self.purchase_dialog().is_some()
            || self.page.is_some()
            || self.menu.as_ref().is_some_and(menu::Menu::open)
    }
    pub(in crate::loading) fn menu_drag(&mut self, p: Vec2, w: i32, pressed: bool) {
        if self.purchase_dialog().is_some() {
            return;
        }
        if matches!(self.page, Some(DrawerPage::Market)) {
            if let Some(market) = &mut self.market {
                market.drag(p, w, pressed)
            }
        } else if let Some(DrawerPage::Book(book)) = &mut self.page {
            book.drag(p, w, pressed);
        } else if let Some(menu) = self.menu.as_mut().filter(|m| m.open()) {
            menu.drag(p, w, pressed)
        }
    }
    pub(in crate::loading) fn menu_back(&mut self) -> bool {
        if self.nest_dialog.take().is_some() {
            return true;
        }
        if self.page.take().is_some() {
            return true;
        }
        if let Some(menu) = self.menu.as_mut().filter(|m| m.open()) {
            menu.back();
            return true;
        }
        false
    }
    /// Bascule des captures : ouvre l'onglet Inventaire, comme le tiroir 83
    /// (`004945ec` → `00497640(0x0d)`).
    #[cfg(test)]
    pub(in crate::loading) fn open_book(&mut self) -> bool {
        match book::Book::load(&self.quest_cache) {
            Some(book) => {
                self.page = Some(DrawerPage::Book(Box::new(book)));
                true
            }
            None => false,
        }
    }

    /// Bascule des captures : onglet Collections (fiche 52 de `19_013`).
    #[cfg(test)]
    pub(in crate::loading) fn open_collections(&mut self) -> bool {
        match book::Book::load(&self.quest_cache) {
            Some(mut book) => {
                book.show_collections();
                self.page = Some(DrawerPage::Book(Box::new(book)));
                true
            }
            None => false,
        }
    }

    /// Bascule des captures : installe la famille si le HUD n'en a pas.
    #[cfg(test)]
    pub(in crate::loading) fn ensure_family(&mut self, family: Option<FirstFamily>) {
        if self.family.get().is_none() {
            self.family.set(family);
        }
    }

    /// Bascule des captures : relâchement dans le panneau ouvert.
    #[cfg(test)]
    pub(in crate::loading) fn book_release_at(&mut self, p: Vec2, w: i32) {
        self.release_book(p, w);
    }

    /// Bascule des captures : village libre sans tutoriel, mêmes champs que
    /// l'essai de la barre (`hud_barre_capture`).
    #[cfg(test)]
    pub(in crate::loading) fn free_village(&mut self) {
        if let Some(mut family) = self.family.get() {
            family.stage = Stage::Exhausted;
            self.family.set(Some(family));
        }
        self.step = Stage::Exhausted;
    }

    pub(in crate::loading) fn can_edit(&self) -> bool {
        !self.menu_open()
            && !self.levels.blocked()
            && self.order.is_none()
            && self.tutorial_over()
            && self.arrival.get().is_none()
            && self.step() == Stage::Exhausted
            && !self.level_up_open()
            && self.guide6.get() == 0
            && !self.quest_modal_open()
            && !self.quest_reply_open()
            && self
                .second
                .borrow()
                .as_ref()
                .is_none_or(|s| !s.shows_lines())
    }

    pub(in crate::loading) fn habitat_panel_open(&self) -> bool {
        self.step() == Stage::AnimalPanel || self.guide6.get() == GUIDE6_PANEL
    }

    pub(in crate::loading) fn can_place(&self) -> bool {
        self.family
            .get()
            .is_some_and(|f| f.stage == Stage::Placement && !f.busy())
    }

    pub(in crate::loading) fn has_other_panel(&self) -> bool {
        self.panel
            .as_ref()
            .is_some_and(companion::Panel::other_available)
    }

    pub(in crate::loading) fn has_kung_fu_panel(&self) -> bool {
        self.kung_fu_panel.is_some()
    }

    pub(in crate::loading) fn selection_action(
        &self,
        habitat: bool,
        kung_fu: bool,
        p: Vec2,
        w: i32,
    ) -> Option<ObjectAction> {
        if kung_fu {
            self.kung_fu_panel.as_ref()?.edit_action(p, w)
        } else if habitat {
            self.selected_family.as_ref()?.panel.edit_action(true, p, w)
        } else {
            self.panel.as_ref()?.edit_action(false, p, w)
        }
    }

    pub(in crate::loading) fn placement_button(&self) -> Option<(usize, bool)> {
        self.placement_press.get()
    }

    pub(in crate::loading) fn take_placement_button(&self) -> Option<(usize, bool)> {
        self.placement_press.take()
    }

    // 006f0d04 et 006f0604.
    pub(in crate::loading) fn draw_placement(
        &self,
        size: [u32; 2],
        top: Vec2,
        moving: bool,
        road: bool,
    ) {
        if !moving && !self.can_place() {
            return;
        }
        let width = (size[0] as f32 * (REFERENCE_HEIGHT / size[1] as f32)) as i32;
        let unit = vec2(
            size[0] as f32 / width as f32,
            size[1] as f32 / REFERENCE_HEIGHT,
        );
        let bounds = |i: usize| self.buttons.header.frames[i].bounds;
        let (Some(a), Some(b), Some(c)) = (bounds(59), bounds(60), bounds(61)) else {
            return;
        };
        let mut left = vec2(
            ((top.x - f32::from(a.w)).trunc() - f32::from(b.w) * 0.5).trunc(),
            (top.y - 1.5 * f32::from(a.h)).trunc(),
        );
        // 006f0d04, 006f13d4 : hauteur maximale du groupe au repos.
        let height = f32::from(a.h.max(b.h).max(c.h));
        if (-1000.0..0.0).contains(&left.y) && left.y > -2. * height {
            left.y = 0.;
        }
        let group = f32::from(a.w) + f32::from(b.w) + f32::from(c.w) + 2. * 10.;
        if left.x >= -1000. && left.x + group <= width as f32 + 1000. {
            left.x = left.x.max(0.).min(width as f32 - group);
        }
        let middle = left + vec2(f32::from(a.w) + 10., 0.);
        let right = middle + vec2(f32::from(b.w) + 10., 0.);
        if left.x < 0. || left.y < 0. || right.x + f32::from(c.w) > width as f32 {
            self.confirm_press.set(None);
            return;
        }
        let point = Vec2::from(mouse_position()) / unit;
        let cancel = reborn_core::tutorial::placement_cancel_frame(moving, false);
        let hit = [(left, a), (middle, b), (right, c)]
            .into_iter()
            .position(|(origin, r)| {
                reborn_core::tutorial::placement_button_hit(
                    origin.to_array(),
                    [r.w as f32, r.h as f32],
                    point.to_array(),
                )
            });
        let input = placement_input(
            self.placement_press.get(),
            is_mouse_button_pressed(MouseButton::Left),
            hit,
        );
        self.placement_press.set(input);
        let active = input.and_then(|(i, inside)| inside.then_some(i));
        self.confirm_press
            .set((!moving && active == Some(0)).then_some(point));
        let pressed = |i| {
            active == Some(i)
                && (is_mouse_button_down(MouseButton::Left)
                    || is_mouse_button_pressed(MouseButton::Left))
        };
        let check = if pressed(0) { 321 } else { 59 };
        let cancel = if moving && pressed(2) { 323 } else { cancel };
        let rotate = if road {
            398
        } else if pressed(1) {
            322
        } else {
            60
        };
        for (frame, origin) in [
            (58, middle),
            (cancel, right),
            (check, left),
            (rotate, middle),
        ] {
            self.buttons.draw(frame, origin * unit, unit);
        }
    }

    pub(in crate::loading) fn showing_candidate(&self) -> bool {
        matches!(self.step(), Stage::Placement | Stage::HabitatDelay(_))
    }
    pub(in crate::loading) fn step(&self) -> Stage {
        self.family.get().map_or(self.step, |family| family.stage)
    }

    /// État lu par le panneau de debug (outil de développement).
    pub(in crate::loading) fn debug_view(&self) -> crate::debug_menu::View {
        // Sans famille (tutoriel jamais ouvert), le porte-monnaie n'existe
        // pas encore : le panneau montre alors les seuls ajouts de session.
        let wallet = match self.family.get() {
            Some(family) => self.wallet(family),
            None => crate::debug_menu::grants(),
        };
        let game = self.game.borrow();
        crate::debug_menu::View {
            coins: wallet[0],
            acorns: wallet[1],
            hearts: wallet[2],
            level: game.level,
            xp: game.xp,
            threshold: self.levels.threshold(game.level),
            stage: stage_label(self.step()),
        }
    }

    /// Niveau courant (`player+0x280`), pour le gate des amas de neige.
    pub(in crate::loading) fn level(&self) -> u32 {
        self.game.borrow().level
    }

    /// Réglage de test : force le niveau sans passer par la montée de niveau.
    #[cfg(test)]
    pub(in crate::loading) fn set_level_for_test(&self, level: u32) {
        self.game.borrow_mut().level = level;
    }

    /// Tap sur un amas de neige (`006e44b8` → `00712240`) : la scène décrémente
    /// la taille et incrémente la tâche 20 ; le HUD crédite pièces et glands.
    pub(in crate::loading) fn take_snow_pile(
        &mut self,
        scene: &mut crate::loading::village::Projection,
        p: Vec2,
        width: u32,
        now: u64,
    ) -> bool {
        let game_now = p6_clock::now_ms();
        let level = self.game.borrow().level;
        let mut log = self.quests.borrow_mut();
        let Some((tap, world, elapsed)) = scene.tap_clutter(p, width, now, game_now, level, &mut log) else {
            return false;
        };
        drop(log);
        self.drops.snow_reward(world, tap.coins, tap.acorns, tap.rare, elapsed);
        if let Some(quest) = &tap.quest {
            eprintln!("Amas de neige : quête {quest} terminée (00712240).");
        }
        true
    }

    /// Applique un réglage du panneau de debug. Hors règles du jeu : ni table
    /// ni sauvegarde ne changent, seul l'état de la session est déplacé.
    pub(in crate::loading) fn debug_command(
        &mut self,
        command: crate::debug_menu::Command,
        elapsed: u64,
        scene: Option<&mut crate::loading::village::Projection>,
    ) {
        use crate::debug_menu::Command;
        eprintln!("Menu debug : {command:?}.");
        match command {
            // Les étapes du tutoriel installent la famille, l'habitat, le
            // bébé et `Breeding1` : « Sauter » les rejoue au lieu de poser
            // seulement le libellé de l'étape.
            Command::SkipTutorial => {
                if let Some(scene) = scene {
                    if self.debug_play_tutorial(scene, elapsed) {
                        self.step = Stage::Exhausted;
                    }
                }
            }

            Command::LevelUp => {
                let level = self.game.borrow().level;
                let threshold = self.levels.threshold(level);
                self.game.borrow_mut().xp = threshold;
                // Le vrai chemin de la montée de niveau (`00526f88`).
                self.gain_xp(0, elapsed);
            }
            Command::LevelDown => {
                let mut game = self.game.borrow_mut();
                game.level = game.level.saturating_sub(1).max(1);
                game.xp = 0;
            }
            Command::FillXp => {
                let level = self.game.borrow().level;
                let threshold = self.levels.threshold(level);
                self.game.borrow_mut().xp = threshold.saturating_sub(1);
            }
            // Niveau visé : posé directement, comme `LevelDown`. Passer par
            // `gain_xp` échouerait dès qu'un palier n'a pas de récompense ;
            // le bouton `+1` garde, lui, le vrai chemin.
            Command::SetLevel(target) => {
                let mut game = self.game.borrow_mut();
                game.level = target.max(1);
                game.xp = 0;
                drop(game);
                self.debug_map_level(target, elapsed);
            }
            // Entrée QA 50 « Snow Pile x%d » de l'original : pose des amas
            // sans attendre le niveau 3 ni l'intervalle de spawn.
            Command::SnowPiles(count) => {
                if let Some(scene) = scene {
                    let placed = scene.qa_snow_piles(count);
                    eprintln!(
                        "Menu debug : {placed} amas de neige posés (QA 50 « Snow Pile x%d »)."
                    );
                }
            }
        }
    }

    /// Bornes des boucles d'horloge synthétique : 1 ms par tour, 120 s de marge.
    const MAX_TICKS: usize = 120_000;

    /// Amène le HUD et la scène à l'état d'après tutoriel : famille du profil
    /// neuf au bout de sa file, habitat `ani_sloth` posé avec ses occupants,
    /// bébé adopté, œuf éclos, les trois paresseux, récompense de
    /// `Breeding1`, XP de sortie et niveau 2.
    pub(in crate::loading) fn debug_play_tutorial(
        &mut self,
        scene: &mut crate::loading::village::Projection,
        start: u64,
    ) -> bool {
        if self.family.get().is_some() {
            eprintln!("Menu debug : famille déjà installée, rejeu ignoré.");
            return false;
        }
        let Some(mut family) = scene.family() else {
            eprintln!("Menu debug : aucune famille de tutoriel (projection sans marché).");
            return false;
        };
        let mut t = start;
        // 006f9fc8 : marché → placement → choix de l'habitat → fin de file.
        family.stage = Stage::Market;
        if !family.choose(t) || !family.confirm(t) {
            eprintln!("Menu debug : achat du marché refusé (006f9fc8).");
            return false;
        }
        t = advance_family(&mut family, t, Stage::Animal);
        if family.stage != Stage::Animal || !family.select_habitat(t) || !family.confirm(t) {
            eprintln!("Menu debug : choix de l'habitat refusé (006f9fc8).");
            return false;
        }
        t = advance_family(&mut family, t, Stage::Exhausted);
        if family.stage != Stage::Exhausted {
            eprintln!("Menu debug : file du tutoriel non terminée (006f9fc8).");
            return false;
        }
        self.family.set(Some(family));
        self.step = family_stage(&family);
        // 0070bdd0 : l'habitat du tutoriel est le candidat chargé depuis
        // `start.data` (case (4, 7), 004c51dc) ; son effet d'arrivée occupe la
        // grille, comme au bouton de pose (`begin_arrival`).
        // Effet 7 (`0070b34c`) : la famille entière — deux adultes plus les
        // petits — et non l'effet 2 du seul compagnon de la pose initiale.
        // Le temps t du rejeu est futur pour draw_residents (recherche 277).
        scene.begin_arrival(7, start);
        // 004dcfd0 → 0073d19c : la pose validée note l'origine du temps de
        // l'habitat, que la fiche 15 de P6 lit par `habitat_start` (relevé
        // fait dans `release_at`, que le rejeu ne traverse pas).
        p6_clock::note_placement_start(p6_clock::now_ms());
        t += 1_000;
        // La quête de nurserie est acceptée avant l'adoption
        // (`quest::accept_offer`, 006c89b0) : `QuestLog::adopt` ne compte
        // l'événement 10 que sur la quête active.
        self.quests.borrow_mut().accept("Breeding1", t);
        // 004e2fc8 : adoption du bébé (prix P6, 008087d0).
        self.guide6.set(GUIDE6_PANEL);
        if !self.adopt_at_price(t, family.prices()[1]) {
            eprintln!("Menu debug : adoption du bébé refusée (008087d0).");
            return false;
        }
        t += 1_000;
        // 00672b88 : le nid arrive à échéance, puis la fiche 5 pose l'œuf.
        for _ in 0..Self::MAX_TICKS {
            t += 100;
            self.tick_nest(t);
            if self.guide6.get() == GUIDE6_READY {
                break;
            }
        }
        if self.guide6.get() != GUIDE6_READY {
            eprintln!("Menu debug : nid jamais prêt (00672b88).");
            return false;
        }
        t += 490; // délai de pose après confirmation (place_ready, 0x1c1)
        if let Some(hatch) = &self.hatch {
            hatch.start(t);
            self.guide6.set(GUIDE6_HATCH);
        }
        if self.guide6.get() != GUIDE6_HATCH {
            eprintln!("Menu debug : P54 indisponible (U039).");
            return false;
        }
        // 006f87e0 : le grattage de l'œuf jusqu'à l'éclosion.
        let Some(hatch) = &self.hatch else {
            return false;
        };
        let mut done = false;
        for step in 0..6_000 {
            t += 100;
            let x = if step % 2 == 0 { 350. } else { 550. };
            if hatch.advance(t, Some(vec2(x, 350.)), 960) {
                done = true;
                break;
            }
        }
        if !done {
            eprintln!("Menu debug : l'œuf n'a pas éclos (0070bd80).");
            return false;
        }
        self.hatch_coins.set(self.hatch_coins.get() + hatch.coins());
        self.place_egg(t);
        // 0070bdd0 : la famille revient, l'événement 11 puis 12 de
        // `Breeding1`, la récompense P9 et l'XP.
        for _ in 0..Self::MAX_TICKS {
            t += 100;
            self.advance_arrival(t);
            if self.guide6.get() == GUIDE6_REWARD {
                break;
            }
        }
        if self.guide6.get() != GUIDE6_REWARD || self.members.get() != 3 {
            eprintln!(
                "Menu debug : arrivée incomplète (guide6={:#x}, membres={}, Breeding1={}, arrivée={}, récompense={}).",
                self.guide6.get(),
                self.members.get(),
                self.quests.borrow().is_completed("Breeding1"),
                self.arrival.get().is_some(),
                self.reward_earned.get()
            );
            return false;
        }
        // 004e7784 : la récompense P9, puis les deux répliques des soldes.
        self.guide6.set(GUIDE6_COINS);
        for _ in 0..2 {
            if let Some((next, over)) = currency_hint_next(self.guide6.get()) {
                if over {
                    self.tutorial_over.set(true);
                }
                self.guide6.set(next);
            }
        }
        if self.guide6.get() != 0 || !self.tutorial_over() {
            eprintln!("Menu debug : chaîne du tutoriel non vidée (guide6).");
            return false;
        }
        // 004aca24 : l'XP de sortie passe le profil au niveau 2.
        for _ in 0..Self::MAX_TICKS {
            t += 100;
            self.update(t);
            if self.game.borrow().level >= 2 {
                break;
            }
        }
        if self.game.borrow().level < 2 {
            eprintln!("Menu debug : XP de sortie du tutoriel non accordée (004aca24).");
            return false;
        }
        // Le joueur n'a plus rien à cliquer après « Sauter le tuto » :
        //  1. le panneau 0xb se ferme comme si « Continuer » avait été pressé
        //     (`004bcc38` → `004d1858`) ;
        //  2. la file du second dialogue (les sept répliques du niveau 2) est
        //     déroulée jusqu'à `Done`, sans attente ni clic ;
        //  3. la réplique de Sid « clique sur la bulle » est marquée comme
        //     déjà lue, pour ne pas s'afficher au retour de la caméra.
        self.levels.opened.set(None);
        // Le gain P9 peut déjà avoir ouvert le niveau hors TutorialExit.
        self.open_quests();
        {
            let mut slot = self.exit.borrow_mut();
            if let Some(exit) = slot.as_mut() {
                if exit.close_panel(LEVEL_UP_PANEL) {
                    if exit.after_level_panel_close(t, EXIT_SKIP_B34, EXIT_UI_17F2) {
                        if let Some(dialogue) = self.second_dialogue.borrow_mut().take() {
                            if let Some(mut second) = super::SecondScreen::open(*exit, dialogue, t)
                            {
                                second.update(t + 1_000);
                                for _ in 0..reborn_core::tutorial::SECOND_STORY_LINES.len() {
                                    second.release();
                                }
                                second.update(t + 2_000);
                                self.second.borrow_mut().replace(second);
                            }
                        }
                    }
                }
            }
        }
        if let Some(dialogue) = self.quest_dialogue.borrow_mut().as_mut() {
            dialogue.advance();
        }
        self.quest_greeting.set(true);
        t += 2_000;
        self.update(t);
        self.step_started.set(t);
        eprintln!(
            "Menu debug : tutoriel rejoué — niveau {}, {} pièces, membres {}, guide6={:#x}.",
            self.game.borrow().level,
            self.wallet(self.family.get().unwrap())[0],
            self.members.get(),
            self.guide6.get()
        );
        true
    }

    pub(in crate::loading) fn drawer_open(&self) -> bool {
        self.drawer_open
    }

    pub(in crate::loading) fn bonus_template(&self) -> Option<&str> { self.quest_lang.get("MessageBuilding_Bonus") }

    /// Variante de carte demandée par la dernière cinématique de transition
    /// (`0050b494`, `UI+0xa10`). research/87.
    pub(in crate::loading) fn map_level(&self) -> u8 {
        self.levels.map_level()
    }

    /// `004e590c` : le bit 0 du drapeau social (`*(byte*)(player+0x2b0)`) est
    /// le seule condition d'entrée de la carte des amis. `FUN_00526f88` pose
    /// ce drapeau au palier `SOCIAL` de `21_018` (niveau 6) ; le client suit
    /// donc le niveau courant, comme la source.
    pub(in crate::loading) fn social_locked(&self) -> bool {
        social_padlock(self.game.borrow().level, self.social_unlock)
    }

    /// Panneau 0xb ouvert par `00526f88` (00497640) : il est alors au sommet
    /// de la pile `UI+0x240`, quelle que soit l'étape du tutoriel.
    fn level_up_open(&self) -> bool {
        self.levels.opened.get().is_some()
            || matches!(*self.exit.borrow(), Some(TutorialExit::LevelUpPanel))
    }

    // 0066f1c8 : chaque œuf dispose de son propre départ et de sa durée.
    fn tick_nest(&self, elapsed: u64) {
        if !self.tutorial_over()
            && !matches!(
                self.guide6.get(),
                GUIDE6_P30 | GUIDE6_CONFIRM | GUIDE6_READY
            )
        {
            return;
        }
        let mut nursery = self.nursery.borrow_mut();
        if self.guide6.get() == GUIDE6_HATCH {
            return;
        }
        nursery.refresh_eggs(elapsed);
        if !self.tutorial_over() && nursery.slots()[self.nest_index.get()].state == NEST_READY {
            self.guide6.set(GUIDE6_READY);
        }
    }

    pub(in crate::loading) fn press_egg(&mut self, index: usize, elapsed: u64) {
        self.tick_nest(elapsed);
        if self
            .nursery
            .borrow()
            .slot(index)
            .is_some_and(|slot| slot.state == NEST_EXPIRED)
        {
            self.page = Some(DrawerPage::Nursery);
            self.step_started.set(elapsed);
        } else {
            self.start_hatch(index, elapsed);
        }
    }

    pub(in crate::loading) fn village_egg(&self, species: &str) -> Option<(usize, u32)> {
        self.nursery
            .borrow()
            .slots()
            .iter()
            .enumerate()
            .find(|(_, s)| s.species == species && matches!(s.state, 2..=4))
            .map(|(i, s)| (i, s.state))
    }

    fn instant_price(&self) -> Option<i64> {
        let nursery = self.nursery.borrow();
        Some(instant_cost(
            nest_remaining(nursery.slot(self.nest_index.get())?, nursery.now_ms()),
            self.instant_cap?,
        ))
    }

    pub(in crate::loading) fn land_dialog_open(&self) -> bool {
        self.land_active
    }

    pub(in crate::loading) fn land_panel_open(&self) -> bool {
        self.land_panel_active
    }

    /// Parcelle verrouillée sélectionnée : objet sélectionné du monde
    /// (`UI + 0x1e08`) dès le tap, puis la parcelle de P14 (`00516210`) ou de
    /// sa confirmation (`006f36cc`). `005f68d0` (cas `0x4e`) et `005f7218`
    /// peignent le contour bleu `0x28adff` tant que cette parcelle est
    /// sélectionnée.
    pub(in crate::loading) fn land_selected(&self) -> Option<(i32, i32)> {
        land_selection(
            self.land_panel_active,
            self.land_panel.as_ref().map(land_dialog::Panel::parcel),
            self.land_active,
            self.land.as_ref().map(land_dialog::Dialog::parcel),
            self.land_pick,
        )
    }

    /// Délai `00621598` avant l'ouverture de P14, en millisecondes.
    pub(in crate::loading) const LAND_TAP_DELAY_MS: i64 = 300;

    /// `00621598` : un tap sur une parcelle verrouillée la sélectionne
    /// (`UI + 0x1e08`) et arme le décompte de 300 ms (`UI + 0x1778`). Le
    /// contour bleu est peint dès cette image, P14 n'arrive qu'après.
    pub(in crate::loading) fn begin_land_select(
        &mut self,
        parcel: (i32, i32),
        count: i64,
    ) -> Option<()> {
        let acorns_price = self.land_setting(count, true)?;
        let coins_price = self.land_setting(count, false)?;
        self.land_panel
            .as_mut()?
            .prepare(&self.quest_lang, parcel, acorns_price, coins_price)?;
        self.land_pick = Some(parcel);
        self.land_wait = Self::LAND_TAP_DELAY_MS;
        Some(())
    }

    /// `005f7218` : décompte du délai avant P14. Retourne la parcelle quand
    /// le délai expire et que `00516210` ouvre le panneau.
    pub(in crate::loading) fn step_land_select(&mut self, elapsed_ms: i64) -> Option<(i32, i32)> {
        if self.land_wait <= 0 {
            return None;
        }
        self.land_wait = land_wait_step(self.land_wait, elapsed_ms);
        if self.land_wait > 0 {
            return None;
        }
        let parcel = self.land_pick?;
        let panel = self.land_panel.as_ref()?;
        if panel.parcel() != parcel {
            return None;
        }
        self.land_panel_active = true;
        eprintln!(
            "Extension de territoire : panneau P14, parcelle ({}, {}), {} glands / {} pièces (00516210).",
            parcel.0,
            parcel.1,
            panel.acorns_price(),
            panel.coins_price()
        );
        Some(parcel)
    }

    /// Retire la sélection du monde (fermeture sans achat, ou achat fini).
    fn land_release(&mut self) {
        self.land_pick = None;
        self.land_wait = 0;
    }

    /// Prix affiché par la confirmation en cours (0 pour un refus).
    pub(in crate::loading) fn land_price(&self) -> Option<i64> {
        self.land_active
            .then(|| self.land.as_ref().map(|dialog| dialog.price()))
            .flatten()
    }

    fn land_setting(&self, count: i64, acorns: bool) -> Option<i64> {
        let key = reborn_core::land::price_key_for(count, acorns)?;
        let value = self.levels.setting(key)?;
        (value.is_finite() && value >= 0.).then_some(value as i64)
    }

    fn land_balance(&self, acorns: bool) -> i64 {
        let slot = usize::from(acorns);
        self.family.get().map(|f| self.wallet(f)[slot]).unwrap_or(0)
    }

    /// `005f7218` → `00516210` : tap sur une parcelle verrouillée, ouverture
    /// du panneau P14 avec les deux prix (`0051713c`).
    pub(in crate::loading) fn begin_land_panel(
        &mut self,
        parcel: (i32, i32),
        count: i64,
    ) -> Option<()> {
        let acorns_price = self.land_setting(count, true)?;
        let coins_price = self.land_setting(count, false)?;
        self.land_panel
            .as_mut()?
            .prepare(&self.quest_lang, parcel, acorns_price, coins_price)?;
        self.land_panel_active = true;
        self.land_pick = Some(parcel);
        self.land_wait = 0;
        eprintln!(
            "Extension de territoire : panneau P14, parcelle ({}, {}), {} glands / {} pièces (00516210).",
            parcel.0, parcel.1, acorns_price, coins_price
        );
        Some(())
    }

    pub(in crate::loading) fn land_panel_drag(&mut self, p: Vec2, w: i32, start: bool) {
        if let Some(panel) = self.land_panel.as_mut().filter(|_| self.land_panel_active) {
            panel.drag(p, w, start);
        }
    }

    pub(in crate::loading) fn land_panel_click(&mut self, p: Vec2, w: i32) -> LandPanelClick {
        if !self.land_panel_active {
            return LandPanelClick::None;
        }
        let Some(panel) = &mut self.land_panel else {
            return LandPanelClick::None;
        };
        match panel.click(p, w) {
            land_dialog::PanelClick::None => LandPanelClick::None,
            land_dialog::PanelClick::Close => {
                self.land_panel_active = false;
                self.land_release();
                LandPanelClick::Close
            }
            land_dialog::PanelClick::Acorns => LandPanelClick::Acorns {
                parcel: panel.parcel(),
                price: panel.acorns_price(),
            },
            land_dialog::PanelClick::Coins => LandPanelClick::Coins {
                parcel: panel.parcel(),
                price: panel.coins_price(),
            },
        }
    }

    /// `00517a30` (glands) / `00517870` (pièces) : contrôle du solde
    /// (`008087d0`) puis confirmation (`006f36cc`, `MessageLandExpansionConfirm`)
    /// ou refus avec le montant manquant (`MessageIAP_Popup_ConnectionFailedCash`).
    pub(in crate::loading) fn begin_land_purchase(
        &mut self,
        parcel: (i32, i32),
        price: i64,
        acorns: bool,
    ) -> Option<()> {
        let balance = self.land_balance(acorns);
        let dialog = self.land.as_mut()?;
        let prepared = if balance >= price {
            dialog.prepare(&self.quest_lang, parcel, price, acorns)
        } else {
            dialog.refuse(&self.quest_lang, parcel, price - balance)
        };
        prepared?;
        eprintln!(
            "Extension de territoire : parcelle ({}, {}), prix {} {} (solde {}) (0051713c, 00517a30).",
            parcel.0,
            parcel.1,
            price,
            if acorns { "glands" } else { "pièces" },
            balance
        );
        self.land_panel_active = false;
        self.land_active = true;
        Some(())
    }

    pub(in crate::loading) fn land_click(&mut self, p: Vec2, w: i32) -> LandClick {
        if !self.land_active {
            return LandClick::None;
        }
        let Some(dialog) = &self.land else {
            return LandClick::None;
        };
        match dialog.click(p, w) {
            land_dialog::Click::None => LandClick::None,
            land_dialog::Click::Close => {
                self.land_active = false;
                self.land_release();
                LandClick::Close
            }
            land_dialog::Click::Accept => {
                let parcel = dialog.parcel();
                let price = dialog.price();
                let acorns = dialog.acorns();
                LandClick::Accept {
                    parcel,
                    price,
                    acorns,
                }
            }
        }
    }

    /// Débit confirmé : le prix est retenu sur le solde de la monnaie.
    /// `00517218` : la confirmation se ferme et la parcelle n'est plus
    /// sélectionnée (elle s'ouvre à la fin de `58_004`).
    pub(in crate::loading) fn land_paid(&mut self, price: i64, acorns: bool) {
        if acorns {
            self.land_spent.set(self.land_spent.get() + price);
        } else {
            self.land_coins_spent
                .set(self.land_coins_spent.get() + price);
        }
        self.land_active = false;
        self.land_release();
    }

    pub(in crate::loading) fn draw_land_dialog(&self, screen: &LoadingScreen, size: [u32; 2]) {
        if self.land_panel_active {
            if let Some(panel) = &self.land_panel {
                panel.draw(self, screen, size);
            }
            return;
        }
        if !self.land_active {
            return;
        }
        if let Some(dialog) = &self.land {
            dialog.draw(self, screen, size);
        }
    }

    // Le niveau est déjà incrémenté à l'ouverture de P11. Aucun crédit par image.
    fn affordable(&self, order: &market::Order) -> bool {
        self.family
            .get()
            .is_some_and(|f| self.wallet(f)[order.slot] >= order.cost)
    }
    pub(in crate::loading) fn sync_animals(&mut self, scene: &crate::loading::village::Projection) {
        // Une prévisualisation annulable ne compte pas comme un achat.
        if scene.moving() {
            return;
        }
        self.stored_animals.clear();
        let mut members = self.other_members.borrow_mut();
        for name in scene.animal_names() {
            if Some(name) != self.habitat_entity.as_deref() && !members.contains_key(name) {
                // 0070bdd0 : la pose confirmée apporte un premier occupant.
                members.insert(name.to_owned(), 1);
            }
        }
        for name in scene.inventory().keys() {
            if Some(name.as_str()) == self.habitat_entity.as_deref() || members.contains_key(name) {
                self.stored_animals.insert(name.clone());
            }
        }
    }

    pub(in crate::loading) fn begin_purchase(
        &mut self,
        scene: &mut crate::loading::village::Projection,
        now: u64,
    ) {
        if let Some(order) = self.pending_pair.take() {
            if self.affordable(&order) && scene.join_market_pair(&order.name, now) {
                self.purchases[order.slot] += order.cost;
                if self.habitat_entity.as_deref() == Some(&order.name) {
                    self.members.set(2);
                } else {
                    self.other_members.borrow_mut().insert(order.name, 2);
                }
                self.page = None;
            }
            return;
        }
        if let Some(order) = &self.order {
            if scene
                .preview_order(&self.quest_cache, &order.name)
                .is_some()
            {
                self.page = None
            } else {
                eprintln!(
                    "P19 : aperçu de pose impossible pour {} (aucune case libre ou espèce déjà au village) — commande abandonnée.",
                    order.name
                );
                self.order = None;
                self.from_inventory = false;
            }
        }
    }

    /// `498d84` : une carte de l'inventaire demande la pose de son objet.
    pub(in crate::loading) fn inventory_order(&self) -> bool {
        self.order.is_some() && self.from_inventory
    }
    pub(in crate::loading) fn finish_placement(
        &mut self,
        scene: &mut crate::loading::village::Projection,
        confirm: bool,
        now: u64,
    ) {
        // 004dcfd0 et 004dd20c. Une pose refusée conserve son aperçu.
        if confirm && self.order.as_ref().is_some_and(|o| !self.affordable(o)) {
            return;
        }
        let movement = scene.quest_move().filter(|_| confirm);
        if let Some(index) = scene.finish_move(confirm) {
            if let Some((entity, rotated, moved)) = movement {
                let mut log = self.quests.borrow_mut();
                if rotated {
                    log.on_village_entity_event(29, &entity, 1, now);
                    log.on_village_objective(29, &entity, now);
                }
                if moved {
                    log.on_village_entity_event(4, &entity, 1, now);
                    log.on_village_objective(4, &entity, now);
                }
            }
            if let Some(order) = self.order.take().filter(|_| confirm) {
                if self.from_inventory {
                    // L'objet quitte l'inventaire quand la pose est validée.
                    let count = scene.inventory().get(&order.name).copied();
                    scene.take_inventory(&order.name, now);
                    if let Some(count) = count {
                        self.quests
                            .borrow_mut()
                            .on_village_increment_event(38, 1, now);
                        scene.arrive_family(&self.quest_cache, &order.name, index, now);
                        scene.restore_family(index, count, now);
                    }
                } else {
                    self.purchases[order.slot] += order.cost;
                    let mut log = self.quests.borrow_mut();
                    log.on_village_entity_event(1, &order.name, 1, now);
                    log.on_village_objective(2, &order.name, now);
                    log.on_village_placed(&order.name, now);
                    drop(log);
                    // 0070bdd0 : l'habitat acheté reçoit sa famille.
                    scene.arrive_family(&self.quest_cache, &order.name, index, now);
                }
                self.sync_animals(scene);
            }
            if !confirm && self.from_inventory {
                self.order = None;
            }
            self.from_inventory = false;
        }
    }
    fn wallet(&self, family: FirstFamily) -> [i64; 3] {
        // Ressources ajoutées par le panneau de debug, session seulement.
        let grant = crate::debug_menu::grants();
        let mut wallet = family.market_balances();
        self.levels.add_prizes(&mut wallet);
        if self.game.borrow().level >= 2 {
            wallet[0] += self.level_prize[0];
            wallet[1] += self.level_prize[1];
        }
        if let Some(reward) = self
            .breeding_reward
            .as_ref()
            .filter(|_| self.reward_earned.get())
        {
            wallet[0] += reward.coins;
            wallet[1] += reward.nuts;
        }
        let [coins, nuts] = self.quest_gains.get();
        wallet[0] += coins;
        wallet[1] += nuts;
        wallet[1] += self.clutter_acorns.get();
        wallet[0] += self.hatch_coins.get() - self.nursery_spent.get();
        wallet[0] = (wallet[0] + self.collected.get() - self.purchases[0] + grant[0])
            .min(reborn_core::simulation::WALLET_MAX as i64);
        wallet[0] -= self.land_coins_spent.get();
        wallet[1] -= self.acorns_spent.get() + self.purchases[1] + self.land_spent.get();
        wallet[1] += grant[1];
        wallet[2] -= self.purchases[2] + self.hearts_spent.get();
        wallet[2] += grant[2];
        wallet[2] += self.tokens_gained.get() - self.tokens_spent.get();
        wallet
    }

    /// Accès de test au portefeuille complet (`wallet` est privé au HUD) :
    /// sert aux tests d'intégration d'autres modules (amas de neige).
    #[cfg(test)]
    pub(in crate::loading) fn wallet_for_test(&self, family: FirstFamily) -> [i64; 3] {
        self.wallet(family)
    }

    /// Solde de jetons (slot 2 du porte-monnaie).
    pub(in crate::loading) fn token_balance(&self) -> i64 {
        self.family.get().map_or(
            self.tokens_gained.get() - self.tokens_spent.get(),
            |family| self.wallet(family)[2],
        )
    }

    /// Solde de glands (slot 1, seconde monnaie de `00808580`).
    pub(in crate::loading) fn acorn_balance(&self) -> Option<i64> {
        self.family.get().map(|family| self.wallet(family)[1])
    }

    #[cfg(test)]
    pub(in crate::loading) fn test_exhausted(&mut self, mut family: FirstFamily) {
        family.stage = Stage::Exhausted;
        self.step = Stage::Exhausted;
        self.family.set(Some(family));
        self.tutorial_over.set(true);
        self.members.set(4);
        self.game.borrow_mut().level = 6;
    }

    pub(in crate::loading) fn kung_fu_record(&self) -> u64 {
        self.kung_fu_record.get()
    }

    pub(in crate::loading) fn set_kung_fu_record(&self, score: u64) {
        self.kung_fu_record.set(score);
    }

    /// Demande d'ouverture de l'écran depuis le bâtiment `spe_kungfuscrat`.
    pub(in crate::loading) fn request_kung_fu(&self) {
        self.kung_fu_request.set(true);
    }

    pub(in crate::loading) fn take_kung_fu_request(&self) -> bool {
        self.kung_fu_request.replace(false)
    }

    /// Débite une partie en jetons ; le premier jeu du jour est gratuit.
    pub(in crate::loading) fn charge_kung_fu_token(&self, today: u32) -> bool {
        let before = self.token_balance();
        let mut tokens = before;
        let mut day = self.daily_token_day.get();
        if reborn_core::kung_fu::charge_token_play(
            &mut tokens,
            &mut day,
            today,
            reborn_core::kung_fu::TOKEN_PLAY_COST,
        )
        .is_err()
        {
            return false;
        }
        self.daily_token_day.set(day);
        let earned = (tokens - before).max(0);
        let spent = (before - tokens).max(0);
        self.tokens_gained.set(self.tokens_gained.get() + earned);
        self.tokens_spent.set(self.tokens_spent.get() + spent);
        true
    }

    pub(in crate::loading) fn harvest(
        &self,
        model: &reborn_formats::tables::ElementDef,
        bonus: i32,
        action: Production,
        elapsed: u64,
        world: Vec2,
        scale: f32,
    ) -> Option<()> {
        use reborn_core::simulation::{Stage as FamilyStage, Vip};
        if model.name == reborn_core::kung_fu::KUNG_FU_BUILDING {
            // `spe_kungfuscrat` (21_001 type 3, subtype 1) : `ints[4]` = 1 jeton.
            self.family.get()?;
            let amount = reborn_core::kung_fu::harvest_tokens(&model.ints);
            if amount > 0 {
                self.drops
                    .spawn_tokens(world, scale, amount as u64, elapsed);
            }
            return Some(());
        }
        let stage = match (action, self.family_count(&model.name)) {
            (Production::Attraction, _) | (_, 1) => FamilyStage::Base,
            (_, 2) => FamilyStage::Two,
            (_, 3) => FamilyStage::Three,
            // 007f7ed4, 007f8f88 : aucune amélioration au profil neuf.
            (_, 4) => FamilyStage::Four { bonus: 0 },
            _ => return None,
        };
        let (coins, xp) = Vip::default().harvest_reward(model, bonus, stage);
        self.family.get()?;
        let amount = match action {
            Production::Feed => {
                // 0070df88 : événement 18 et gain de type 2, au moins une unité.
                let mut log = self.quests.borrow_mut();
                log.on_village_entity_event(18, &model.name, 1, elapsed);
                log.on_village_objective(18, &model.name, elapsed);
                xp.max(1)
            }
            Production::Collect | Production::Attraction => {
                self.quests
                    .borrow_mut()
                    .on_village_harvest(&model.name, coins, elapsed);
                // Réglage de test : multiplicateur des pièces de récolte.
                crate::debug_menu::coin_gain(coins)
            }
        };
        self.drops.spawn(world, scale, action, amount, elapsed);
        Some(())
    }

    fn adopt_baby(&self, elapsed: u64) -> bool {
        let Some(family) = self.family.get() else {
            return false;
        };
        self.adopt_at_price(elapsed, family.prices()[1])
    }
    fn adopt_at_price(&self, elapsed: u64, price: i64) -> bool {
        let (Some(species), Some(times)) = (&self.habitat_entity, self.nest_times) else {
            return false;
        };
        self.adopt_species(elapsed, species, times, price, 0)
    }

    fn adopt_species(
        &self,
        elapsed: u64,
        species: &str,
        [incubation, departure]: [i64; 2],
        price: i64,
        currency: u8,
    ) -> bool {
        let (Some(family), Some(balance)) = (
            self.family.get(),
            reborn_core::shop::displayed_balance_index(currency),
        ) else {
            return false;
        };
        let coins = self.wallet(family)[balance];
        let spent = [&self.nursery_spent, &self.acorns_spent, &self.hearts_spent][balance];
        let baby = reborn_core::breeding::Baby {
            species: species.to_owned(),
            baby_id: elapsed as i64,
            template_value_a: incubation,
            template_value_b: departure,
            value_90: (-price) as u32,
            action_code: i32::from(currency),
        };
        let Some((slot, quest)) = pay_and_adopt(
            &mut self.quests.borrow_mut(),
            &mut self.nursery.borrow_mut(),
            baby,
            elapsed,
            price,
            coins,
            spent,
        ) else {
            return false;
        };
        eprintln!(
            "Adoption validée (00670858) : {species} emplacement {slot}, prix {price}, solde {}.",
            coins - price
        );
        if let Some(quest) = quest {
            eprintln!("Quête {quest} terminée (événement 10).");
        }
        self.nursery.borrow_mut().refresh_eggs(elapsed);
        self.step_started.set(elapsed);
        if !self.tutorial_over() {
            self.guide6.set(GUIDE6_P30);
        }
        true
    }

    // 00680cdc état 6 seulement. La récompense P9 reste hors prévisualisation.
    fn place_egg(&self, elapsed: u64) {
        let mut nursery = self.nursery.borrow_mut();
        let Some(mut file) = reborn_formats::breeding::BreedingFile::parse(&nursery.to_plaintext())
        else {
            return;
        };
        let first = &mut file.slots[self.nest_index.get()];
        if first.state != NEST_READY || first.species.is_empty() {
            return;
        }
        // 0067172c réinitialise le nid, 0070bd80 arme les deux compteurs.
        self.arriving_species
            .replace(Some(std::mem::take(&mut first.species)));
        first.baby_id = -1;
        first.parent_a = -1;
        first.parent_b = -1;
        first.timer_or_value = 0;
        first.kind = -1;
        first.state = 1;
        *nursery = reborn_core::breeding::Nursery::new(file);
        nursery.tick(elapsed);
        self.guide6.set(0);
        self.arrival.set(Some((
            reborn_core::tutorial::PlacementClock::armed(),
            elapsed,
        )));
    }

    pub(in crate::loading) fn take_birth_camera(&self) -> Option<String> {
        self.birth_camera
            .replace(false)
            .then(|| self.arriving_species.borrow().clone())
            .flatten()
    }

    pub(in crate::loading) fn birth_playing(&self, species: &str) -> bool {
        matches!(
            self.arrival.get(),
            Some((reborn_core::tutorial::PlacementClock::Playing, _))
        ) && self.arriving_species.borrow().as_deref() == Some(species)
    }

    pub(in crate::loading) fn visible_babies(&self, species: &str) -> usize {
        let entering = self.birth_playing(species);
        usize::from(self.family_count(species).saturating_sub(2)) + usize::from(entering)
    }

    fn advance_arrival(&self, elapsed: u64) {
        use reborn_core::tutorial::PlacementClock;
        let Some((clock, start)) = self.arrival.get() else {
            return;
        };
        let Some(age) = elapsed.checked_sub(start) else {
            return;
        };
        if clock != PlacementClock::Playing {
            if let Ok(delta) = u32::try_from(age) {
                let next = clock.advance(delta);
                if matches!(
                    (clock, next),
                    (
                        PlacementClock::BeforeCamera(_),
                        PlacementClock::BeforeEffect(_)
                    )
                ) {
                    self.birth_camera.set(true);
                }
                self.arrival.set(Some((next, elapsed)));
            }
            return;
        }
        let arriving = self.arriving_species.borrow();
        let (Some(panel), Some(species)) = (&self.reunion, arriving.as_deref()) else {
            return;
        };
        if age < panel.effect_ms {
            return;
        }
        self.arrival.set(None);
        let mut log = self.quests.borrow_mut();
        let Some(count) = arrived_members(self.family_count(species)) else {
            return;
        };
        if self.habitat_entity.as_deref() == Some(species) {
            self.members.set(count);
        } else {
            self.other_members
                .borrow_mut()
                .insert(species.to_owned(), count);
        }
        let done = log.on_village_entity_event(11, species, 1, elapsed);
        if count == 4 {
            log.on_village_objective(12, species, elapsed);
            self.guide6.set(GUIDE6_REUNION);
        } else if done.as_deref() == Some("Breeding1") && !self.reward_earned.get() {
            if let Some(reward) = &self.breeding_reward {
                self.reward_earned.set(true);
                self.gain_xp(reward.xp, elapsed);
                self.guide6.set(GUIDE6_REWARD);
            }
        }
    }

    /// 005e0850 cas 0x0d et 498d84 : relâchement dans P13/P21. Une carte de
    /// l'inventaire ferme le panneau et passe son objet en pose.
    fn release_book(&mut self, p: Vec2, w: i32) {
        let action = match &mut self.page {
            Some(DrawerPage::Book(book)) => book.release_action(p, w),
            _ => return,
        };
        match action {
            book::BookAction::Close => self.page = None,
            book::BookAction::Place(name) => {
                self.page = None;
                self.order = Some(market::Order {
                    name,
                    slot: 0,
                    cost: 0,
                });
                self.from_inventory = true;
            }
            book::BookAction::None => {}
        }
    }

    pub(in crate::loading) fn release_at(
        &mut self,
        size: [u32; 2],
        point: Vec2,
        elapsed: u64,
        initial: Option<FirstFamily>,
    ) -> bool {
        self.release_at_with_scene(size, point, elapsed, initial, None, elapsed)
    }

    pub(in crate::loading) fn release_at_with_scene(
        &mut self,
        size: [u32; 2],
        point: Vec2,
        elapsed: u64,
        initial: Option<FirstFamily>,
        scene: Option<&mut crate::loading::village::Projection>,
        now: u64,
    ) -> bool {
        if size[0].min(size[1]) < LOW_PROFILE_EDGE {
            return false;
        }
        let w = (size[0] as f32 * (REFERENCE_HEIGHT / size[1].max(1) as f32)) as i32;
        if w == 0 {
            return false;
        }
        let unit = vec2(size[0] as f32 / w as f32, size[1] as f32 / REFERENCE_HEIGHT);
        let p = vec2(point.x / unit.x, point.y / unit.y);
        if let Some(panel) = self.quest_reward.get_mut() {
            if panel.hit(p, w) {
                self.quest_reward.take();
            }
            return true;
        }
        if self.dismiss_purchase(p, w) || self.release_level(p, w, elapsed) {
            return true;
        }
        if let Some(menu) = self.menu.as_mut().filter(|m| m.open()) {
            menu.release(p, w, elapsed);
            return true;
        }
        if let Some(page) = &mut self.page {
            match page {
                DrawerPage::Market => {
                    if let Some(market) = &self.market {
                        let result =
                            market.release(p, w, elapsed.saturating_sub(self.step_started.get()));
                        if matches!(result, market::Release::Close) || market.close_hit(p, w) {
                            self.page = None
                        } else if let market::Release::Place(order) = result {
                            if self.check_market_balance(&order) {
                                self.order = Some(order)
                            }
                        } else if let market::Release::Animal(order, currency, times) = result {
                            eprintln!(
                                "P19 : clic carte animal {} (prix {} monnaie {}) — achat demandé.",
                                order.name, order.cost, order.slot
                            );
                            self.buy_animal(order, currency, times, elapsed);
                        } else if let market::Release::Section(section) = result {
                            if self.open_catalog(section, elapsed).is_none() {
                                eprintln!("P19 section {section} indisponible");
                            }
                        } else if matches!(result, market::Release::Purchase) {
                            eprintln!(
                                "P19 : clic sur une carte sans commande (verrouillée ou sans prix) — Release::Purchase ignorée."
                            );
                        }
                    }
                }
                DrawerPage::Nursery => self.release_nest(p, w, elapsed),
                DrawerPage::Book(_) => self.release_book(p, w),
            }
            return true;
        }
        if self.can_edit() {
            let hit = |i: usize| {
                self.buttons
                    .bounds(self.rows[i][6] as usize, position(&self.rows, i, w))
                    .is_some_and(|b| menu::hit(b, p))
            };
            if hit(52) && !self.quest_entries.borrow().is_empty() {
                if self.goals_open.take().is_none() {
                    self.drawer_open = false;
                    self.goal_icons = self
                        .quest_entries
                        .borrow()
                        .iter()
                        .map(|e| {
                            let log = self.quests.borrow();
                            quest::sprite_icon(
                                &self.quest_cache,
                                quest::drawer_icon(&log.defs[e.index], e.seen)?,
                            )
                        })
                        .collect();
                    self.goals_open.set(Some(elapsed));
                }
                return true;
            }
            if self.goals_open.get().is_some() {
                let selected =
                    self.quest_entries
                        .borrow()
                        .iter()
                        .enumerate()
                        .find_map(|(rank, e)| {
                            let at = self.goal_center(rank, w, elapsed)?;
                            let h = &self.buttons.header;
                            let f = self.rows[40 + rank * 2][6] as usize;
                            if h.frames.get(f)?.rect_count == 0 {
                                return None;
                            }
                            let start = h
                                .frames
                                .get(..f)?
                                .iter()
                                .map(|f| usize::from(f.rect_count))
                                .sum::<usize>();
                            let r = h.rects.get(start)?;
                            let bounds = Rect::new(
                                at.x + f32::from(r.x),
                                at.y + f32::from(r.y),
                                f32::from(r.w),
                                f32::from(r.h),
                            );
                            menu::hit(bounds, p).then_some(*e)
                        });
                if let Some(e) = selected {
                    self.select_quest(e, scene.as_deref());
                    return true;
                }
            }
            if hit(79) {
                self.goals_open.set(None);
                self.drawer_open = !self.drawer_open;
                self.step_started.set(elapsed);
                return true;
            }
            // 005e0850, voir research/258. Consommer aussi le clic sur le cadenas.
            if self.drawer_open {
                if let Some(i) = [87, 85, 83, 99, 91].into_iter().find(|&i| hit(i)) {
                    match i {
                        87 => {
                            if self.open_catalog(0, elapsed).is_none() {
                                return true;
                            }
                        }
                        85 if self.nursery_panel.is_some() => self.page = Some(DrawerPage::Nursery),
                        83 => {
                            if let Some(book) = book::Book::load(&self.quest_cache) {
                                self.page = Some(DrawerPage::Book(Box::new(book)));
                            } else {
                                return true;
                            }
                        }
                        91 => {
                            if let Some(menu) = &mut self.menu {
                                menu.enter(elapsed)
                            } else {
                                return true;
                            }
                        }
                        // `004e590c` : sans le drapeau social, la source refuse
                        // (son refusé puis message
                        // `Android_Tutorial_Social_LockedInformation` par
                        // `006f36cc`) ; avec le drapeau elle appelle
                        // `004a5b58(ui, 10)`, soit le mode `0x0a` (Friends Map).
                        // Ni le panneau des messages ni le widget du mode
                        // `0x0a` ne sont décodés (U112, U113) : le clic reste
                        // consommé et aucun panneau n'est inventé.
                        i if i == SOCIAL_ROW => {
                            if self.social_locked() {
                                eprintln!(
                                    "Amis : refus niveau {} < {} (21_018 SOCIAL, U112)",
                                    self.game.borrow().level,
                                    self.social_unlock
                                );
                            } else {
                                eprintln!("Amis : mode 0x0a (Friends Map) non décodé (U112)");
                            }
                            return true;
                        }
                        _ => return true,
                    }
                    self.step_started.set(elapsed);
                    self.drawer_open = false;
                    return true;
                }
            }
        }
        if self.guide6.get() == GUIDE6_REWARD {
            if self.breeding_reward.as_ref().is_some_and(|p9| p9.hit(p, w)) {
                self.guide6.set(GUIDE6_COINS);
                self.step_started.set(elapsed);
            }
            return true;
        }
        if self.guide6.get() == GUIDE6_REUNION {
            if self.reunion.as_ref().is_some_and(|panel| panel.hit(p, w)) {
                self.guide6.set(0);
            }
            return true;
        }
        if self.arrival.get().is_some() {
            return true;
        }
        if self.guide6.get() == GUIDE6_HATCH {
            return true;
        }
        // 00530348 : un relâchement produit un seul événement 0x42.
        if let Some((next, over)) = currency_hint_next(self.guide6.get()) {
            if over {
                // Après la réplique des glands, la chaîne du tutoriel est
                // vide : `FUN_006f7e3c` ne trouve plus d'étape qui bloque et
                // `FUN_004cc6d0` peut ouvrir le panneau du nom.
                self.tutorial_over.set(true);
            }
            self.guide6.set(next);
            self.step_started.set(elapsed);
            return true;
        }
        // 0071f160 : un seul relâchement sur Sid ferme P55 et ouvre P24.
        if self.quest_reply_open() {
            if let Some(entry) = self.bubble_at(p).filter(|e| e.marker.actor == 0) {
                if let Some(dialogue) = self.quest_dialogue.borrow_mut().as_mut() {
                    dialogue.advance();
                }
                self.select_quest(entry, scene.as_deref());
            }
            return true;
        }
        // 005e0850 cas 24 : seule la zone 3 commande 004dbf04.
        // 005e0850 cas 24 : bulle ou panneau ouvert : l'action est décidée
        // sous l'emprunt, puis appliquée après l'avoir relâché.
        enum QuestAction {
            Stay,
            Close,
            GoTo {
                task: reborn_formats::quests::TaskDef,
                guide: bool,
                close_only: bool,
            },
            AcceptIntro,
        }
        let action = {
            let mut guard = self.quest_panel.borrow_mut();
            match guard.as_mut() {
                None => None,
                Some(panel) => {
                    // GO (006cd734) et croix (004e5fac) -> 004e6018 -> 004e5130.
                    if panel.phase() == quest::Phase::Tasks {
                        if panel.hit(p, w) {
                            Some(QuestAction::Close)
                        } else {
                            let task = panel.go_to_task_at(p, w, self.quests.get_mut());
                            task.map(|task| QuestAction::GoTo {
                                guide: panel.guides_first_family(&task),
                                close_only: panel.go_closes_without_route(&task),
                                task,
                            })
                            .or(Some(QuestAction::Stay))
                        }
                    } else if panel.hit(p, w) {
                        Some(QuestAction::AcceptIntro)
                    } else {
                        Some(QuestAction::Stay)
                    }
                }
            }
        };
        match action {
            Some(QuestAction::Stay) => return true,
            Some(QuestAction::Close) => {
                *self.quest_panel.borrow_mut() = None;
                self.guide_habitat.set(false);
                self.step_started.set(elapsed);
                return true;
            }
            Some(QuestAction::GoTo {
                task,
                guide,
                close_only,
            }) => {
                let routed = if guide {
                    true
                } else if close_only {
                    true
                } else {
                    match task.kind {
                        1 | 2 | 7 => {
                            let target_type = scene
                                .as_deref()
                                .and_then(|scene| scene.go_context(&task).target_type);
                            quest::market_section(&task, target_type)
                                .and_then(|section| self.open_catalog(section, elapsed))
                                .is_some()
                        }
                        10 => {
                            if self.nursery_panel.is_some() {
                                self.page = Some(DrawerPage::Nursery);
                                true
                            } else {
                                false
                            }
                        }
                        4 | 11 | 12 | 29 | 30 | 48 => scene
                            .as_deref()
                            .is_some_and(|scene| scene.focus_task(&task, now).is_some()),
                        _ => false,
                    }
                };
                if routed {
                    if matches!(task.kind, 4 | 11 | 12 | 29 | 30 | 48) {
                        if let Some(quest) = self.quests.borrow().active.clone() {
                            self.go_pointer_task.replace(Some((quest, task.clone())));
                        }
                    }
                    *self.quest_panel.borrow_mut() = None;
                    self.guide_habitat.set(guide);
                    self.guide6.set(if guide { GUIDE6_TARGET } else { 0 });
                    self.step_started.set(elapsed);
                } else {
                    eprintln!("U038 : destination GO indisponible pour {}", task.name);
                }
                return true;
            }
            Some(QuestAction::AcceptIntro) => {
                if quest::accept_offer(self.quests.get_mut(), self.quest_def.get(), elapsed) {
                    if let Some(e) = self
                        .quest_entries
                        .borrow_mut()
                        .iter_mut()
                        .find(|e| Some(e.index) == self.quest_def.get())
                    {
                        e.accepted = true;
                        e.rect = None;
                    }
                    self.show_quest(quest::Phase::Tasks, scene.as_deref());
                }
                return true;
            }
            None => {}
        }
        // 006fad2c : compteur 1, la cible +0x68 doit être non nulle et
        // identique à l'objet cliqué. Le clic sur l'habitat cible passe le
        // filtre ; 006fa8d4 (cas 2 de 006fa7c4) masque la bulle, pointe la
        // flèche sur P6 fiche 3 (écran 6, décalage 232×36, animation 51) et
        // inscrit UI+964/968 = (6,3), puis 006fad40 attend P6 fiche 3.
        if self.guide6.get() == GUIDE6_TARGET {
            if let Some(polygon) = self.guide_polygon.get() {
                let hit = guide6_target_hit(polygon, p);
                if guide6_step(GUIDE6_TARGET, hit, None) == Some(Guide6Step::OpenPanel) {
                    self.guide6.set(GUIDE6_PANEL);
                    if let Some(panel) = &self.panel {
                        panel.set_selection_state(self.members.get());
                    }
                    eprintln!(
                        "Tutoriel 6 : clic sur l'habitat (006fad2c), P6 fiche 3 ouvert état {} (006fad40).",
                        companion::GUIDE6_SELECTION_STATE
                    );
                    return true;
                }
            }
        }
        // 005e0850 cas 6 → 006f7e3c(UI+3b8,0,6,3) → 006facac : en état 2,
        // seule la fiche 3 de P6 passe ; 004e1838 → 004e2368 ferme P6 puis
        // 004cc148 demande P30 (0x1e) pour +0xec 2/3 sans nid correspondant.
        if self.guide6.get() == GUIDE6_PANEL {
            if let Some(panel) = &self.panel {
                if let Some(fiche) = panel.fiche_at(p, w) {
                    match guide6_step(GUIDE6_PANEL, false, Some(fiche)) {
                        Some(Guide6Step::OpenP30) => {
                            // 004e2368 : 004cc148 puis 004e2fc8 dans le même
                            // appel si aucun nid ne correspond (research/220).
                            if self.nursery_panel.is_some() {
                                self.adopt_baby(elapsed);
                            }
                        }
                        _ => eprintln!(
                            "Tutoriel 6 : fiche P6 {fiche} refusée (006f7e3c, 006facac attend 6,3)."
                        ),
                    }
                    return true;
                }
            }
        }
        let before = self.guide6.get();
        self.tick_nest(elapsed);
        if self.guide6.get() != before {
            return true;
        }
        // 006fad18 : la fiche 5 appelle 00675510 → 00671f6c(0).
        if matches!(
            self.guide6.get(),
            GUIDE6_P30 | GUIDE6_CONFIRM | GUIDE6_READY
        ) {
            if let Some(panel) = &self.nursery_panel {
                if self.guide6.get() == GUIDE6_CONFIRM {
                    let (Some(price), Some(family)) = (self.instant_price(), self.family.get())
                    else {
                        return true;
                    };
                    if price > 0
                        && price <= self.wallet(family)[1]
                        && confirm_first_egg(
                            &mut self.nursery.borrow_mut(),
                            panel.confirmation_hit(p, w),
                            elapsed,
                        )
                    {
                        self.acorns_spent.set(self.acorns_spent.get() + price);
                        self.step_started.set(elapsed);
                        self.accelerated_at.set(Some(elapsed));
                        self.guide6.set(GUIDE6_READY);
                    }
                    return true;
                }
                if self.guide6.get() == GUIDE6_READY {
                    // 0066fee8 → 00670e74, premier nid de la famille en état 3.
                    if self.nursery.borrow().slots()[0].state == NEST_READY
                        && place_ready(
                            self.guide6.get(),
                            panel.fiche_at(p, w),
                            elapsed.saturating_sub(self.step_started.get()),
                        )
                    {
                        if let Some(hatch) = &self.hatch {
                            hatch.start(elapsed);
                            self.guide6.set(GUIDE6_HATCH);
                        } else {
                            eprintln!("U039 : P54 indisponible, vérifier 19_054 et /40 entrée 1.");
                        }
                    }
                    return true;
                }
                if let Some(fiche) = panel.fiche_at(p, w) {
                    match guide6_step(GUIDE6_P30, false, Some(fiche)) {
                        Some(Guide6Step::AskInstant) => {
                            self.guide6.set(GUIDE6_CONFIRM);
                            self.step_started.set(elapsed);
                        }
                        _ => eprintln!(
                            "Tutoriel 6 : fiche P30 {fiche} refusée (006f7e3c, 006fad18 attend 0x1e,5)."
                        ),
                    }
                }
                return true;
            }
        }
        // 0073cb08 puis 0071f160 : le clic sur la bulle de quête entre dans
        // 006c89b0(gestionnaire, +0x344, 1, 0), seule entrée du panneau : la
        // présentation de la quête (titre, texte d'introduction, bouton
        // d'acceptation), qui mène aux tâches par `QuestAction::AcceptIntro`.
        // 0071f160 sort aussi quand un panneau est ouvert (006f71dc).
        let story_actor = self
            .second
            .borrow()
            .as_ref()
            .and_then(|second| second.actor());
        if let Some(entry) = self.bubble_at(p) {
            if clicked_panel_phase(true, story_actor).is_some() {
                self.select_quest(entry, scene.as_deref());
                return true;
            }
        }
        // Sortie du tutoriel : panneau 0xb puis second dialogue.
        if let Some(done) = self.release_exit(elapsed, p, w) {
            return done;
        }
        if let Some(mut family) = self.family.get() {
            if self.confirm_press.take() != Some(p) {
                return false;
            }
            if family.stage == Stage::Animal {
                if !family.select_habitat(elapsed) {
                    return false;
                }
                self.step_started.set(elapsed);
            } else if !family.confirm(elapsed) {
                return false;
            }
            self.family.set(Some(family));
            return true;
        }
        if let (Some(market), Some(mut family)) = (&self.market, initial) {
            if self.step == Stage::Market {
                let ms = elapsed.saturating_sub(self.step_started.get());
                match market.release(p, w, ms) {
                    market::Release::Turn => return true,
                    market::Release::Purchase
                        if self.step.accepts_widget(19, 32, self.drawer_open)
                            && family.choose(elapsed) =>
                    {
                        self.step = family.stage;
                        self.family.set(Some(family));
                        return true;
                    }
                    _ => return false,
                }
            }
        }
        let delta = w - 960;
        let inside = |(x, y, bw, bh): (i32, i32, i32, i32)| {
            let a = x + delta;
            p.x >= (a - 12) as f32
                && p.x <= (a + bw + 12) as f32
                && p.y >= (y - 2) as f32
                && p.y <= (y + bh + 2) as f32
        };
        let on_stuff = inside(STUFF_BOX);
        let on_shop = inside(SHOP_BOX);
        if let Some((step, drawer_open)) =
            next_step(self.step, self.drawer_open, on_stuff, on_shop, elapsed)
        {
            self.step = step;
            self.drawer_open = drawer_open;
            self.step_started.set(elapsed);
            true
        } else {
            false
        }
    }
}

/// 01673110 (libiceage.so) : animations de la flèche de pointage par
/// direction — `[49, 52, 51, 50]`. Direction 1, celle du pas 1 du tutoriel 6
/// (`006f6d24(UI+0x3b8, cible +0x68, 1, 0, 0, 0, 0)`), vaut 52.
const GUIDE_POINTER: usize = 52;
/// `01658620[1] = 52` (`004d1404`); même pointeur orange que le tutoriel
/// (`01673110[1]`, research/223).
const GO_POINTER: usize = GUIDE_POINTER;

/// La flèche du guidage n'existe qu'au pas 1 (`guide6 == 1`) et seulement
/// lorsque la cible a une empreinte écran (`00869888`).
fn guide_arrow_source(guide6: u8, anchor: Option<Vec2>) -> Option<Vec2> {
    if guide6 == GUIDE6_TARGET {
        anchor
    } else {
        None
    }
}

// 00671f6c et 00672b88, branche payante de la prévisualisation market.
fn instant_cost(ms: i64, cap: i64) -> i64 {
    if ms <= 0 {
        return 0;
    }
    let seconds = ms as f32 / 1000.;
    ((seconds.powf(0.57692) * 0.0333) as i64).max(1).min(cap)
}

// 004e2fc8 : vérifier le solde avant l’événement 10. Enregistrer le débit
// uniquement si 00670858 a pu réserver un nid.
fn pay_and_adopt(
    quests: &mut reborn_core::quests::QuestLog,
    nursery: &mut reborn_core::breeding::Nursery,
    baby: reborn_core::breeding::Baby,
    elapsed: u64,
    price: i64,
    balance: i64,
    spent: &Cell<i64>,
) -> Option<(usize, Option<String>)> {
    if price < 0 || balance < price {
        return None;
    }
    let total = spent.get().checked_add(price)?;
    let result = quests.adopt(nursery, baby, elapsed).ok()?;
    nursery.tick(elapsed);
    spent.set(total);
    Some(result)
}

fn nest_remaining(slot: &reborn_formats::breeding::NurserySlot, elapsed: u64) -> i64 {
    let end = slot.baby_id
        + slot.parent_a
        + if slot.state == NEST_READY {
            slot.parent_b
        } else {
            0
        };
    (end - elapsed as i64).max(0)
}

// 0066f1c8 : état 2 avant la première durée (incubation, 006704f8),
// 3 après (prêt, 00670618), 4 au-delà des deux durées (expiré, 00670738).
const NEST_INCUBATION: u32 = 2;
const NEST_READY: u32 = 3; // 0066f1c8 après recalage de l’état 5
const NEST_EXPIRED: u32 = 4;

// 005190d8 → 00672b88. Le moteur expose les nids en lecture seule.
// On conserve aussi les octets de remplissage du profil.
fn confirm_first_egg(
    nursery: &mut reborn_core::breeding::Nursery,
    yes: bool,
    elapsed: u64,
) -> bool {
    confirm_egg(nursery, 0, yes, elapsed)
}

fn confirm_egg(
    nursery: &mut reborn_core::breeding::Nursery,
    index: usize,
    yes: bool,
    elapsed: u64,
) -> bool {
    let first = &nursery.slots()[index];
    if !yes || first.species.is_empty() || matches!(first.state, NEST_READY | NEST_EXPIRED | 5) {
        return false;
    }
    let Some(mut file) = reborn_formats::breeding::BreedingFile::parse(&nursery.to_plaintext())
    else {
        return false;
    };
    let slots = &mut file.slots;
    slots[index].state = NEST_READY;
    // 00672b88 recale le début pour faire partir le délai de départ.
    if slots[index].parent_a >= 0 {
        slots[index].baby_id = elapsed as i64 - slots[index].parent_a;
    }
    *nursery = reborn_core::breeding::Nursery::new(file);
    nursery.tick(elapsed);
    true
}

// UI+a48 est réinitialisé par 00672b88 à la confirmation.
fn place_ready(state: u8, fiche: Option<i32>, since_confirmation: u64) -> bool {
    state == GUIDE6_READY && fiche == Some(5) && since_confirmation > 0x1c1
}

const GUIDE6_REWARD: u8 = 0x41; // état interne P9

/// 004e1838 : la fiche 3 de P6 ouvre la nurserie dès que la chaîne du
/// tutoriel est finie (`guide6 == 0`) et que la famille n'est plus à l'étape
/// qui confirme la sélection de l'habitat (`Stage::AnimalPanel`).
fn habitat_buy_click(guide6: u8, stage: Stage, fiche: Option<i32>) -> bool {
    guide6 == 0 && stage != Stage::AnimalPanel && fiche == Some(3)
}

/// 004e2fc8 : `bVar2` est vrai quand aucun nid n'a `+0xc0 == 0` ; le
/// client y range l'absence de nid libre (`state == 1`), seul cas que le
/// profil neuf connaît (`19_030` et `00670858`).
fn nursery_full(nursery: &reborn_core::breeding::Nursery) -> bool {
    !nursery
        .slots()
        .iter()
        .any(reborn_formats::breeding::NurserySlot::is_free)
}

fn arrived_members(previous: u16) -> Option<u16> {
    match previous {
        2 | 3 => Some(previous + 1),
        _ => None,
    }
}

const GUIDE6_REUNION: u8 = 0x40; // état interne de la prévisualisation P2
const GUIDE6_HATCH: u8 = 0x36;
const GUIDE6_TARGET: u8 = 1;
const GUIDE6_PANEL: u8 = 2;
const GUIDE6_P30: u8 = 3;
const GUIDE6_CONFIRM: u8 = 6;
const GUIDE6_READY: u8 = 7;
const GUIDE6_COINS: u8 = 8;
const GUIDE6_ACORNS: u8 = 9;

/// Suite de la chaîne du tutoriel après la réplique des pièces
/// (`GUIDE6_COINS` → `GUIDE6_ACORNS`) puis des glands (`GUIDE6_ACORNS` → 0,
/// chaîne vidée : `tutorial over`). `00530348` : un relâchement = un événement.
fn currency_hint_next(state: u8) -> Option<(u8, bool)> {
    match state {
        GUIDE6_COINS => Some((GUIDE6_ACORNS, false)),
        GUIDE6_ACORNS => Some((0, true)),
        _ => None,
    }
}

fn currency_hint(state: u8) -> Option<(usize, usize)> {
    match state {
        GUIDE6_COINS => Some((3, 1)),
        GUIDE6_ACORNS => Some((4, 3)),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Guide6Step {
    OpenPanel,
    OpenP30,
    AskInstant,
    Deny,
}

// 006fad2c (état 1, cible +0x68), 006fad40 (état 2, P6/3), 006fad18
// (état 5, P30 fiche 5 → demande de finition).
fn guide6_step(state: u8, target_hit: bool, panel_fiche: Option<i32>) -> Option<Guide6Step> {
    match state {
        GUIDE6_TARGET if target_hit => Some(Guide6Step::OpenPanel),
        GUIDE6_PANEL => Some(match panel_fiche {
            Some(3) => Guide6Step::OpenP30,
            _ => Guide6Step::Deny,
        }),
        GUIDE6_P30 => Some(match panel_fiche {
            Some(5) => Guide6Step::AskInstant,
            _ => Guide6Step::Deny,
        }),
        _ => None,
    }
}

// 0073c548 → 007399fc : comptage par parité des intersections vers la
// droite, Y minimum exclu et maximum inclus (même règle que hit_animal).
pub(in crate::loading) fn guide6_target_hit(polygon: [[f32; 2]; 4], p: Vec2) -> bool {
    let p = p.trunc();
    let mut inside = false;
    for i in 0..4 {
        let a = Vec2::from_array(polygon[i]);
        let b = Vec2::from_array(polygon[(i + 1) % 4]);
        if a.y.min(b.y) < p.y
            && p.y <= a.y.max(b.y)
            && p.x <= a.x.max(b.x)
            && p.x <= a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y)
        {
            inside = !inside;
        }
    }
    inside
}

impl Labels {
    /// Charge un atlas de glyphes du cache (`1_000`, `1_006`…) avec ses
    /// avances ; aucun texte n'est pré-rendu.
    fn load(cache: &Path, name: &str) -> Option<Self> {
        let header = load_header(cache, name)?;
        let texture = load_font_texture(&cache.join(format!("textures/{name}.png")), &header)?;
        Some(Self {
            advances: font_metrics(&header).0,
            header,
            texture,
            texts: Vec::new(),
        })
    }

    fn font(&self) -> Option<Font<'_>> {
        self.font_with_map(None)
    }
    fn font_with_map(&self, mapping: Option<&[Option<u32>]>) -> Option<Font<'_>> {
        let (height, space) = metrics(&self.header)?;
        Some(Font::new(
            Atlas {
                id: 2,
                header: &self.header,
            },
            mapping,
            &self.advances,
            space,
            height,
        ))
    }
}

/// `004aca24` accorde l'XP de sortie de tutoriel quand la file du tutoriel est
/// vidée **et** que le panneau du sommet est P0 : le panneau `0x33` (nom du
/// village) est ce sommet, la récompense attend donc la validation du nom
/// (research/243).
fn exit_award_blocked(stage: Stage, naming_open: bool) -> bool {
    stage != Stage::Exhausted || naming_open
}

/// `006f3dfc(0)` (004e8604), le retour de la caméra sur Sid : ce geste arme le
/// glissement `00869bcc` qui suit le dialogue Manny ↔ Sid (research/206).
fn arms_the_sid_glide(actor: u32) -> bool {
    actor == 0
}

/// Glissement armé, quête offerte (la bulle à désigner existe) : la réplique
/// de Sid est due une fois, **pendant** le mouvement de caméra. Capture du
/// propriétaire du 30 décembre (research/193 et 206).
fn quest_greeting_due(returned: bool, armed: bool, shown: bool) -> bool {
    returned && armed && !shown
}

/// Mesures de la capture de l'original (1914 × 1048, unité = 1,6375) :
/// la flèche orange (`24_004`, animation 52, frame 71, 79 u de haut) dépasse
/// le haut de la bulle de quête (399 u) de 30 u : sommet = 369 u ; le cadre
/// blanc du panneau s'arrête à 322 u, soit 45 u de jour (322 + 45 = 367 ≈ 369).
const QUEST_POINTER_OVERHANG_Y: i32 = 30;
const QUEST_POINTER_GAP_Y: i32 = 45;

/// Haut maximal du panneau de la réplique, déduit du rectangle de la bulle de
/// quête (`0073cb08`, `[gauche, haut, largeur, hauteur]` en unité 640). Sans
/// bulle dessinée, aucun plafond.
fn quest_reply_bottom_cap(rect: Option<[f32; 4]>) -> i32 {
    rect.map_or(i32::MAX, |rect| {
        rect[1] as i32 - QUEST_POINTER_OVERHANG_Y - QUEST_POINTER_GAP_Y
    })
}

/// `0073cb08` puis `0071f160` : le clic sur la bulle de quête est la **seule**
/// entrée du panneau P24. `006c7be0`, au retour au village (`006f56ac` puis
/// `006f611c`), appelle aussi `006c89b0(gestionnaire, +0x344, 0, 0)`, mais son
/// troisième argument n'est pas lu dans le corps de `006c89b0` : rien ne
/// s'ouvre sans clic. Voir research/189.
fn clicked_panel_phase(bubble_hit: bool, story_actor: Option<u32>) -> Option<quest::Phase> {
    if bubble_hit && story_actor.is_none_or(|actor| actor == 0) {
        Some(quest::CLICK_PHASE)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    /// Le cadenas de l'entrée Amis (`SOCIAL`, niveau 6 de `21_018`) tombe au
    /// niveau 6 et reste posé avant : `004e590c` ne teste que le drapeau que
    /// `FUN_00526f88` pose à ce palier.
    #[test]
    fn le_cadenas_amis_tombe_au_niveau_du_palier_social() {
        assert!(super::social_padlock(1, 6));
        assert!(super::social_padlock(5, 6));
        assert!(!super::social_padlock(6, 6));
        assert!(!super::social_padlock(7, 6));
    }

    #[test]
    fn short_click_stays_on_the_original_placement_control() {
        for i in 0..3 {
            let press = super::placement_input(None, true, Some(i));
            assert_eq!(press, Some((i, true)));
            assert_eq!(super::placement_input(press, false, Some(i)), press);
            assert_eq!(super::placement_input(press, false, None), Some((i, false)));
            assert_eq!(
                super::placement_input(press, false, Some((i + 1) % 3)),
                Some((i, false))
            );
            assert_eq!(super::placement_input(None, false, Some(i)), None);
        }
    }

    use super::*;

    #[test]
    fn countdown_and_paid_finish_obey_the_deadline() {
        let mut slot = reborn_formats::breeding::NurserySlot::empty();
        slot.baby_id = 2000;
        slot.parent_a = 30000;
        slot.parent_b = 70000;
        assert_eq!(nest_remaining(&slot, 3000), 29000);
        assert_eq!(instant_cost(29000, 100), 1);
        assert_eq!(instant_cost(1, 100), 1);
        assert_eq!(instant_cost(nest_remaining(&slot, 32000), 100), 0);
        assert_eq!(instant_cost(86400000, 2), 2);
        slot.state = NEST_READY;
        assert_eq!(nest_remaining(&slot, 33000), 69000);
    }

    #[test]
    fn only_a_ready_nest_accepts_place_after_the_native_delay() {
        assert!(!place_ready(GUIDE6_CONFIRM, Some(5), 450));
        assert!(!place_ready(GUIDE6_READY, Some(5), 449));
        assert!(!place_ready(GUIDE6_READY, Some(6), 450));
        assert!(place_ready(GUIDE6_READY, Some(5), 450));
        assert!(!place_ready(0, Some(5), 900));
    }

    /// 004e2fc8 : sans nid libre, l'ouverture de P30 affiche
    /// `MessageBreedingMenu_Full` au lieu de laisser acheter.
    #[test]
    fn a_full_nursery_shows_the_message_instead_of_the_adoption() {
        use reborn_formats::breeding::{BreedingFile, NurserySlot};
        let empty = |state: u32| NurserySlot {
            state,
            ..NurserySlot::empty()
        };
        let build = |slots: [NurserySlot; 3]| {
            reborn_core::breeding::Nursery::new(BreedingFile {
                slots,
                padding: vec![0, 0, 0],
            })
        };
        // Profil neuf : emplacement 0 libre, 1 et 2 verrouillés.
        assert!(!nursery_full(&build([
            empty(1),
            NurserySlot::empty(),
            NurserySlot::empty()
        ])));
        // Les trois nids pris (état 5, œuf prêt) : plus de place.
        assert!(nursery_full(&build([empty(5), empty(5), empty(5)])));
        assert!(nursery_full(&build([
            NurserySlot::empty(),
            NurserySlot::empty(),
            NurserySlot::empty()
        ])));
    }

    #[test]
    fn free_adoption_charges_only_the_reserved_nest() {
        use reborn_formats::breeding::{BreedingFile, NurserySlot};
        let mut file = BreedingFile {
            slots: std::array::from_fn(|_| NurserySlot::empty()),
            padding: vec![0, 0, 0],
        };
        file.slots[1].state = 1;
        file.slots[1].flag = 0;
        let mut nursery = reborn_core::breeding::Nursery::new(file);
        let mut log = reborn_core::quests::QuestLog::from_definitions(vec![], vec![]);
        let spent = Cell::new(0);
        let mut buy = |balance| {
            pay_and_adopt(
                &mut log,
                &mut nursery,
                reborn_core::breeding::Baby {
                    species: "test".into(),
                    baby_id: 50,
                    template_value_a: 80,
                    template_value_b: 30,
                    value_90: (-37_i32) as u32,
                    action_code: 1,
                },
                50,
                37,
                balance,
                &spent,
            )
        };
        assert!(buy(36).is_none());
        assert_eq!(spent.get(), 0);
        assert_eq!(buy(100), Some((1, None)));
        assert_eq!(100 - spent.get(), 63);
        assert!(buy(63).is_none());
        assert_eq!(spent.get(), 37);
        let slot = nursery.slot(1).unwrap();
        assert_eq!(slot.species, "test");
        assert_eq!(slot.kind, 1);
        assert_eq!(nest_remaining(slot, nursery.now_ms()), 80);
        assert!(confirm_egg(&mut nursery, 1, true, 60));
        assert_eq!(nursery.slots()[1].state, NEST_READY);
        assert_eq!(nursery.slots()[0], NurserySlot::empty());
    }

    /// Une avance (ou une accélération) de l'horloge de jeu amène l'œuf à
    /// l'état « prêt » : les minuteurs de la nurserie suivent la même horloge.
    #[test]
    fn an_egg_becomes_ready_as_the_debug_clock_advances() {
        use reborn_formats::breeding::{BreedingFile, NurserySlot};
        let pour = || {
            let mut file = BreedingFile {
                slots: std::array::from_fn(|_| NurserySlot::empty()),
                padding: vec![0, 0, 0],
            };
            // Incubation `parent_a`, disponibilité `parent_b`, origine `baby_id`.
            file.slots[0].species = "test".into();
            file.slots[0].state = 2;
            file.slots[0].flag = 0;
            file.slots[0].baby_id = 0;
            file.slots[0].parent_a = 60_000;
            file.slots[0].parent_b = 3_600_000;
            reborn_core::breeding::Nursery::new(file)
        };
        let mut nursery = pour();
        crate::debug_menu::reset();
        // Au repos : 30 s réelles laissent l'œuf en incubation.
        nursery.refresh_eggs(crate::debug_menu::game_time(30_000));
        assert_eq!(nursery.slots()[0].state, 2);
        assert_eq!(
            nest_remaining(&nursery.slots()[0], nursery.now_ms()),
            30_000,
            "il reste 30 s d'incubation"
        );
        // Une avance de 15 minutes le rend prêt.
        crate::debug_menu::advance_at(30_000, 900_000);
        nursery.refresh_eggs(crate::debug_menu::game_time(30_000));
        assert_eq!(nursery.slots()[0].state, NEST_READY);
        // ×10 : 6 s réelles valent 60 s de jeu, l'incubation est écoulée.
        let mut nursery = pour();
        crate::debug_menu::reset();
        crate::debug_menu::set_speed_at(0, 10);
        nursery.refresh_eggs(crate::debug_menu::game_time(6_000));
        assert_eq!(nursery.slots()[0].state, NEST_READY);
        // Gelé : le temps réel ne fait plus vieillir l'œuf.
        let mut nursery = pour();
        crate::debug_menu::reset();
        crate::debug_menu::freeze_at(0);
        nursery.refresh_eggs(crate::debug_menu::game_time(600_000));
        assert_eq!(nursery.slots()[0].state, 2);
        crate::debug_menu::reset();
    }

    #[test]
    fn guided_confirmation_changes_only_the_first_egg_once() {
        use reborn_formats::breeding::{BreedingFile, NurserySlot};
        let mut file = BreedingFile {
            slots: std::array::from_fn(|_| NurserySlot::empty()),
            padding: vec![0, 0, 0],
        };
        let mut empty = reborn_core::breeding::Nursery::new(file.clone());
        assert!(!confirm_first_egg(&mut empty, true, 1000));
        file.slots[0].species = "test".into();
        file.slots[0].parent_a = 5000;
        file.slots[0].timer_or_value = (-37_i32) as u32;
        let mut nursery = reborn_core::breeding::Nursery::new(file.clone());
        assert!(!confirm_first_egg(&mut nursery, false, 1000));
        assert_eq!(nursery.slots(), &file.slots);
        assert!(confirm_first_egg(&mut nursery, true, 2000));
        file.slots[0].state = NEST_READY;
        file.slots[0].baby_id = -3000;
        assert!(!confirm_first_egg(&mut nursery, true, 3000));
        assert_eq!(nursery.slots(), &file.slots);
        assert_eq!(nursery.now_ms(), 2000);
        assert_eq!(nursery.to_plaintext(), file.encode());
    }

    #[test]
    #[ignore = "cache privé, affichage graphique et profil market requis"]
    fn probe_nursery_opens_with_first_egg_and_charges_once() {
        let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
        macroquad::Window::from_config(crate::window_conf(), async move {
            let mut screen = LoadingScreen::load(&cache).unwrap();
            let mut family = screen.projection.as_ref().unwrap().family().unwrap();
            family.stage = Stage::Market;
            assert!(family.choose(0) && family.confirm(0));
            for t in [301, 1302, 1303, 10000, 12000] {
                family.update(t);
            }
            assert!(family.select_habitat(12000) && family.confirm(12000));
            for t in [12301, 13302, 13303, 22000, 24000] {
                family.update(t);
            }
            let mut hud = screen.preview.take().unwrap();
            hud.family.set(Some(family));
            assert_eq!(hud.wallet(family)[1], 20);
            hud.game.get_mut().level = 2;
            assert_eq!(hud.wallet(family)[1], 21);
            assert_eq!(hud.wallet(family)[0], family.coins() + 60);
            assert!(hud.quests.get_mut().accept("Breeding1", 24000));
            hud.guide6.set(GUIDE6_PANEL);
            let panel = hud.panel.as_ref().unwrap();
            panel.set_selection_state(companion::GUIDE6_SELECTION_STATE);
            let button = (0..640)
                .find_map(|y| {
                    (0..960)
                        .map(|x| vec2(x as f32, y as f32))
                        .find(|&p| panel.fiche_at(p, 960) == Some(3))
                })
                .unwrap();
            assert!(hud.release_at([960, 640], button, 25000, Some(family)));
            assert_eq!(hud.guide6.get(), GUIDE6_P30);
            assert_eq!(hud.nursery_spent.get(), family.prices()[1]);
            assert_eq!(
                hud.nursery.borrow().slots()[0].species,
                hud.habitat_entity.as_deref().unwrap()
            );
            hud.draw(&screen, [960, 640], 25000, None);
            next_frame().await;
            assert!(hud.release_at([960, 640], vec2(372., 501.), 26000, Some(family)));
            assert_eq!(hud.guide6.get(), GUIDE6_CONFIRM);
            assert_eq!(hud.instant_price(), Some(1));
            hud.draw(&screen, [960, 640], 26000, None);
            next_frame().await;
            assert!(hud.release_at([960, 640], vec2(363., 312.), 27000, Some(family)));
            assert_eq!(hud.guide6.get(), GUIDE6_CONFIRM);
            assert!(hud.release_at([960, 640], vec2(612., 312.), 28000, Some(family)));
            assert_eq!(hud.guide6.get(), GUIDE6_READY);
            assert_eq!(hud.nursery.borrow().slots()[0].state, NEST_READY);
            assert!(hud.release_at([960, 640], vec2(612., 312.), 29000, Some(family)));
            assert_eq!(hud.acorns_spent.get(), 1);
            assert_eq!(hud.wallet(family)[1], 20);
            hud.draw(&screen, [1280, 720], 29000, None);
            next_frame().await;
            assert_eq!(hud.nursery_spent.get(), family.prices()[1]);
            let place = vec2(372., 501.);
            assert!(hud.release_at([960, 640], place, 30000, Some(family)));
            assert_eq!(hud.guide6.get(), GUIDE6_HATCH);
            assert!(!hud.quests.borrow().is_completed("Breeding1"));
            hud.draw(&screen, [960, 640], 30000, None);
            next_frame().await;
            let hatch = hud.hatch.as_ref().unwrap();
            assert!(!hatch.advance(31000, None, 960));
            let (work, goal) = hatch.progress();
            assert_eq!(work, 1000);
            assert_eq!(hatch.coins(), 0);
            assert!(!hatch.advance(30000 + goal, None, 960));
            assert_eq!(hatch.progress().0, goal);
            hatch.start(30000);
            assert!(!hatch.advance(31010, Some(vec2(350., 350.)), 960));
            assert!(!hatch.advance(31100, Some(vec2(360., 350.)), 960));
            assert!(!hatch.advance(31200, Some(vec2(550., 350.)), 960));
            for now in (31300..33400).step_by(100) {
                let x = if now % 200 == 0 { 350. } else { 550. };
                assert!(!hatch.advance(now, Some(vec2(x, 350.)), 960));
            }
            if let Ok(root) = std::env::var("REBORN_TEST_CAPTURE") {
                let size = [screen_width() as u32, screen_height() as u32];
                let width = (screen_width() * REFERENCE_HEIGHT / screen_height()) as u32;
                let unit = vec2(
                    screen_width() / width as f32,
                    screen_height() / REFERENCE_HEIGHT,
                );
                hatch.draw(
                    &hud,
                    &screen,
                    Viewport::new([width, 640], size).unwrap(),
                    unit,
                    width as i32,
                );
                get_screen_data().export_png(&format!("{root}/p54.png"));
                next_frame().await;
            }
            assert!(hatch.coins() > 0);
            assert!(hatch.progress().0 > 3300);
            let mut revealed = false;
            for now in (33400..60000).step_by(100) {
                let size = [screen_width() as u32, screen_height() as u32];
                hud.draw(&screen, size, now, None);
                if !revealed && hatch.revealing() {
                    revealed = true;
                    if let Ok(root) = std::env::var("REBORN_TEST_CAPTURE") {
                        get_screen_data().export_png(&format!("{root}/p54-naissance.png"));
                    }
                }
                if hud.guide6.get() != GUIDE6_HATCH {
                    break;
                }
                next_frame().await;
            }
            assert!(revealed);
            assert!(hud.nursery.borrow().slots()[0].is_free());
            assert!(!hud.quests.borrow().is_completed("Breeding1"));
            assert!(hud.hatch_coins.get() > 0);
            assert!(hud.reunion.is_some());
            for now in (60000..70000).step_by(100) {
                hud.advance_arrival(now);
            }
            assert!(hud.quests.borrow().is_completed("Breeding1"));
            assert_eq!(hud.members.get(), 3);
            assert!(hud.breeding_reward.is_some());
            assert_eq!(hud.guide6.get(), GUIDE6_REWARD);
            hud.draw(&screen, [960, 640], 70000, None);
            next_frame().await;
            assert!(hud.release_at([960, 640], vec2(601., 484.), 71000, Some(family)));
            for phase in [GUIDE6_COINS, GUIDE6_ACORNS] {
                assert_eq!(hud.guide6.get(), phase);
                assert!(hud.release_at([960, 640], place, 72000, Some(family)));
            }
            assert_eq!(hud.guide6.get(), 0);
            assert!(hud.nursery.borrow().now_ms() > 31200);
            assert_eq!(hud.nursery_spent.get(), family.prices()[1]);
            // Hors tutoriel, la fiche 3 de P6 pose l'œuf dans le nid libre
            // (004e2fc8 : 008087d0 puis 00670858) et ouvre la nurserie.
            let button = (0..640)
                .find_map(|y| {
                    (0..960)
                        .map(|x| vec2(x as f32, y as f32))
                        .find(|&p| hud.panel.as_ref().unwrap().fiche_at(p, 960) == Some(3))
                })
                .unwrap();
            let avant = hud.nursery_spent.get();
            let scene = screen.projection.as_mut().unwrap();
            scene.select_initial_for_test(90000);
            scene.sync_births(&hud, 70000);
            assert_eq!(scene.selected_habitat(), Some(true));
            hud.select_family(scene.selected_element().unwrap())
                .unwrap();
            assert_eq!(
                hud.selection_action(true, false, button, 960),
                Some(ObjectAction::Buy)
            );
            let price = hud.next_baby_price().unwrap();
            let balance = hud.wallet(family);
            let capture = std::env::var("REBORN_TEST_CAPTURE").ok();
            let size = [screen_width() as u32, screen_height() as u32];
            if let Some(root) = &capture {
                clear_background(BLACK);
                screen
                    .projection
                    .as_mut()
                    .unwrap()
                    .draw(size, 90000, Stage::Exhausted, false, false, false, None)
                    .unwrap();
                hud.draw(&screen, size, 90000, None);
                get_screen_data().export_png(&format!("{root}/p6.png"));
                next_frame().await;
            }
            // Le relâchement doit traverser le vrai branchement de loading.rs.
            screen.dialogue_open = false;
            screen.preview = Some(hud);
            while screen
                .projection
                .as_ref()
                .unwrap()
                .passage
                .sample((get_time() * 1000.) as u64)
                .and_then(|(_, _, ms)| ms)
                .is_none()
            {
                next_frame().await;
            }
            assert!(screen.release_at([960, 640], button));
            assert_eq!(screen.projection.as_ref().unwrap().selected_habitat(), None);
            let mut hud = screen.preview.take().unwrap();
            if let Some(root) = &capture {
                hud.draw(&screen, size, hud.step_started.get(), None);
                get_screen_data().export_png(&format!("{root}/p30.png"));
                next_frame().await;
            }
            assert_eq!(hud.wallet(family)[0], balance[0] - price);
            assert!(matches!(hud.page, Some(DrawerPage::Nursery)));
            assert!(hud.nest_dialog.is_none());
            assert_eq!(
                hud.nursery.borrow().slots()[0].species,
                hud.habitat_entity.clone().unwrap()
            );
            assert_eq!(hud.nursery.borrow().slots()[0].state, 2);
            assert!(hud.nursery_spent.get() > avant);
            // Trois nids pris : le clic n'encaisse plus et affiche le message.
            hud.page = None;
            {
                let mut nursery = hud.nursery.borrow_mut();
                let mut file =
                    reborn_formats::breeding::BreedingFile::parse(&nursery.to_plaintext()).unwrap();
                // Trois autres espèces. Si le nid prêt est celui de la
                // sélection, 004e250c lance P54 avant de vérifier la place.
                let species = reborn_formats::tables::parse_elements(
                    &std::fs::read(cache.join("tables/21_001.bin")).unwrap(),
                )
                .unwrap();
                let mut others = species
                    .iter()
                    .filter(|m| m.type_ == 0 && m.name != family.species());
                for slot in &mut file.slots {
                    let model = others.next().unwrap();
                    slot.species.clone_from(&model.name);
                    slot.parent_a = model.ints[1].into();
                    slot.parent_b = model.ints[2].into();
                    slot.baby_id = 91000 - slot.parent_a;
                    slot.state = NEST_READY;
                    slot.flag = 0;
                }
                *nursery = reborn_core::breeding::Nursery::new(file);
            }
            let spent = hud.nursery_spent.get();
            assert!(hud.buy_selected(91000));
            assert!(matches!(hud.page, Some(DrawerPage::Nursery)));
            assert_eq!(hud.nest_dialog, Some(free_nursery::Dialog::Full));
            assert_eq!(hud.nursery_spent.get(), spent);
        });
    }

    /// Retour au village (`006c7be0` → `006c89b0(…, 0, 0)`), file P55 finie et
    /// caméra ancrée sur Sid : aucun panneau ne s'ouvre sans clic. Seul le clic
    /// sur la bulle (`0071f160` → `006c89b0(…, 1, 0)`) entre dans la
    /// présentation de la quête.
    #[test]
    fn the_quest_panel_opens_on_the_bubble_click_only() {
        assert_eq!(clicked_panel_phase(false, Some(0)), None);
        assert_eq!(
            clicked_panel_phase(true, Some(0)),
            Some(quest::Phase::Intro)
        );
        // Hors de la bulle, ou avant la fin de la file P55 : rien.
        assert_eq!(clicked_panel_phase(false, None), None);
        assert_eq!(clicked_panel_phase(true, Some(1)), None);
        assert_eq!(clicked_panel_phase(true, None), Some(quest::Phase::Intro));
    }

    /// Glissement de la caméra vers Sid : la réplique est due une seule fois,
    /// et seulement quand la quête est offerte. Elle se referme au clic sans
    /// ouvrir P24, que le clic sur la bulle continue d'ouvrir.
    #[test]
    fn the_sid_greeting_comes_once_while_the_camera_slides_to_sid() {
        assert!(quest_greeting_due(true, true, false));
        // Pendant le dialogue Manny ↔ Sid, avant le glissement : rien.
        assert!(!quest_greeting_due(false, true, false));
        // Sans quête offerte : rien.
        assert!(!quest_greeting_due(true, false, false));
        // Déjà montrée (donc fermée au clic) : elle ne revient pas.
        assert!(!quest_greeting_due(true, true, true));
        // Seul `006f3dfc(0)` (004e8604) arme le glissement ; `006f3dfc(1)`
        // (004e7864, acteur 1, avant l'attente de 1000 ms) ne l'arme pas.
        assert!(arms_the_sid_glide(0));
        assert!(!arms_the_sid_glide(1));
        // La porte de P24 ne dépend pas de la réplique.
        assert_eq!(
            clicked_panel_phase(true, Some(0)),
            Some(quest::Phase::Intro)
        );
    }

    /// Plafond bas de la réplique : sur la référence 1914 × 1048, la bulle de
    /// quête a son cadre haut à 399 u ; le panneau blanc s'arrête à 322 u et le
    /// sommet de la flèche est à 369 u. `399 − 30 − 45 = 324 u` laisse le
    /// panneau sous le sommet de la flèche avec 45 u de jour.
    #[test]
    fn le_plafond_bas_de_la_replique_suit_la_bulle_et_la_fleche() {
        let bulle = Some([305.0, 399.0, 511.0, 104.0]);
        assert_eq!(quest_reply_bottom_cap(bulle), 324);
        assert_eq!(quest_reply_bottom_cap(None), i32::MAX);
    }

    /// Le widget doit se charger sur les données réelles : la clé
    /// `TutorialsTutorial_Quest_QuestGiver` tient dans la zone de texte de
    /// P55 (fiche 5, 444 de large) et tous ses glyphes existent en 1_000.
    #[test]
    #[ignore = "cache privé et affichage graphique requis"]
    fn the_sid_greeting_widget_loads_from_the_cache() {
        let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
        macroquad::Window::from_config(crate::window_conf(), async move {
            let header = crate::loading::load_header(&cache, "1_000").unwrap();
            let (advances, _) = crate::loading::font_metrics(&header);
            let map = std::fs::read_to_string(cache.join("fonts/glyph-map.json")).unwrap();
            let mapping = crate::loading::glyph_mapping(&map, "1_000").unwrap();
            for index in [0, 1] {
                let lang =
                    LoadedLang::load(&cache.join(format!("lang/22.pak_{index:03}.bin"))).unwrap();
                let text = lang.get("TutorialsTutorial_Quest_QuestGiver").unwrap();
                assert!(!text.is_empty());
                let mut dialogue = super::super::Dialogue::quest_giver(
                    &cache, &lang, &header, &mapping, &advances,
                )
                .expect("P55 et la clé QuestGiver doivent charger");
                assert!(!dialogue.closed());
                // Cadre 511 × 61 u (frame 60) et 503 × 53 u (frame 58) :
                // la réplique le pose à k = 0,436·w / 488 (remplissage mesuré),
                // et non à 1,33 (recherche 223 §9).
                let frame58 = dialogue.bubble.header.frames[58].bounds.unwrap();
                let frame60 = dialogue.bubble.header.frames[60].bounds.unwrap();
                assert_eq!((frame58.w, frame58.h), (503, 53));
                assert_eq!((frame60.w, frame60.h), (511, 61));
                // L'anglais tient sur 3 lignes, le français sur 2 (00790168).
                let expected_lines = if index == 0 { 3 } else { 2 };
                assert_eq!(dialogue.lines[0].text.lines().count(), expected_lines);
                // Un clic referme la réplique : la seule ligne est consommée.
                assert!(dialogue.advance());
                assert!(dialogue.closed());
            }
        });
    }

    /// 006fad2c : le clic doit tomber dans l'empreinte de l'habitat cible
    /// (+0x68) ; un clic hors de l'empreinte n'avance pas le compteur.
    #[test]
    /// 004e1838 : la fiche 3 de P6 ouvre P30 hors tutoriel comme pendant
    /// le tutoriel ; les autres fiches, le tutoriel en cours et l'étape
    /// `AnimalPanel` de la famille gardent leur traitement.
    #[test]
    fn habitat_buy_click_opens_the_nursery_outside_the_tutorial() {
        assert!(habitat_buy_click(0, Stage::Shop, Some(3)));
        assert!(habitat_buy_click(0, Stage::Market, Some(3)));
        assert!(!habitat_buy_click(0, Stage::Shop, Some(0)));
        assert!(!habitat_buy_click(0, Stage::Shop, None));
        assert!(!habitat_buy_click(0, Stage::AnimalPanel, Some(3)));
        assert!(!habitat_buy_click(GUIDE6_PANEL, Stage::Shop, Some(3)));
    }

    #[test]
    fn tutorial6_target_click_requires_the_habitat_footprint() {
        let polygon = [[100., 100.], [140., 100.], [150., 160.], [90., 160.]];
        assert!(guide6_target_hit(polygon, vec2(120., 130.)));
        // 007399fc : Y minimum exclu, Y maximum inclus.
        assert!(!guide6_target_hit(polygon, vec2(120., 100.)));
        assert!(guide6_target_hit(polygon, vec2(120., 160.)));
        assert!(!guide6_target_hit(polygon, vec2(120., 162.)));
        assert!(!guide6_target_hit(polygon, vec2(80., 130.)));
        assert!(!guide6_target_hit(polygon, vec2(160., 130.)));
    }

    /// Flèche du pas 1 du tutoriel 6 : animation 52 (01673110[1]) de la planche
    /// `24_004`, présente à `guide6 == 1` et pointée sur l'ancre de l'habitat ;
    /// absente aux autres pas et quand la cible n'est pas projetée.
    #[test]
    fn guide_pointer_points_the_habitat_only_on_step_one() {
        assert_eq!(GUIDE_POINTER, 52);
        assert_eq!(GUIDE6_TARGET, 1);
        let anchor = vec2(320., 200.);
        assert_eq!(
            guide_arrow_source(1, Some(anchor)).map(|v| v.to_array()),
            Some([320., 200.])
        );
        assert!(guide_arrow_source(GUIDE6_PANEL, Some(anchor)).is_none());
        assert!(guide_arrow_source(GUIDE6_P30, Some(anchor)).is_none());
        assert!(guide_arrow_source(1, None).is_none());
    }

    /// Clic dans l'empreinte → P6 ouvert avec l'état +0xec 3 (libellé
    /// Complete, test companion) ; clic P6 fiche 3 → P30 demandé ; une
    /// autre fiche est refusée.
    #[test]
    fn tutorial6_target_click_opens_p6_then_button_three_requests_p30() {
        assert_eq!(
            guide6_step(GUIDE6_TARGET, true, None),
            Some(Guide6Step::OpenPanel)
        );
        assert_eq!(guide6_step(GUIDE6_TARGET, false, None), None);
        assert_eq!(
            guide6_step(GUIDE6_PANEL, false, Some(3)),
            Some(Guide6Step::OpenP30)
        );
        assert_eq!(
            guide6_step(GUIDE6_PANEL, false, Some(0)),
            Some(Guide6Step::Deny)
        );
        assert_eq!(
            guide6_step(GUIDE6_P30, false, Some(5)),
            Some(Guide6Step::AskInstant)
        );
        assert_eq!(
            guide6_step(GUIDE6_P30, false, Some(3)),
            Some(Guide6Step::Deny)
        );
        assert_eq!(companion::GUIDE6_SELECTION_STATE, 2);
        assert_eq!(arrived_members(2), Some(3));
        assert_eq!(arrived_members(3), Some(4));
        assert_eq!(arrived_members(4), None);
    }

    /// FUN_00492a4c : UI+0xcd0 cumule les deltas UI+0xcc0 bornés à 200 ms ;
    /// 004aca24 lit le bit 1 de l'octet UI+0xcd1, soit le bit 9 du compteur.
    #[test]
    fn exit_clock_pulses_bit_1_of_ui_cd1() {
        assert_eq!(exit_clock_add(0, 2000), 200);
        assert_eq!(exit_clock_add(200, 0), 200);
        let mut clock = 0;
        for _ in 0..3 {
            clock = exit_clock_add(clock, 200);
        }
        assert_eq!(clock, 600);
        assert!(cd1_bit1(clock));
        assert!(!cd1_bit1(511));
        assert!(cd1_bit1(512));
        // Le battement retombe 512 ms plus tard.
        assert!(!cd1_bit1(1024));
        assert!(cd1_bit1(1536));
    }

    /// 004aca24 : l'XP de sortie attend le premier battement du compteur
    /// `UI+0xcd0`. Trente-deux images de 16 ms l'atteignent ; la 31e non.
    #[test]
    fn exit_award_follows_the_cd0_pulse_after_queue_exhausted() {
        let mut game = reborn_core::Game::new(&reborn_formats::village::Village {
            bounds: [0, 0, 10, 10],
            plots: vec![],
            objects: vec![],
        });
        assert!(game.set_level_steps(vec![1, 3, 5]));
        let mut exit = TutorialExit::at_queue_exhausted(true, game.level);
        assert_eq!(exit, TutorialExit::XpArmed);
        let mut clock = 0u32;
        for _ in 0..31 {
            clock = exit_clock_add(clock, 16);
            assert!(!exit.award_exit_xp(Some(0), cd1_bit1(clock), &mut game));
        }
        assert_eq!(clock, 496);
        assert_eq!((game.level, exit), (1, TutorialExit::XpArmed));
        clock = exit_clock_add(clock, 16);
        assert!(exit.award_exit_xp(Some(0), cd1_bit1(clock), &mut game));
        assert_eq!((game.level, game.xp), (2, 0));
        assert_eq!(exit, TutorialExit::LevelUpPanel);
    }

    /// La chaîne du tutoriel se termine sur la réplique des glands : c'est
    /// seulement là que le panneau du nom du village peut s'ouvrir.
    #[test]
    fn the_tutorial_chain_ends_on_the_acorn_hint() {
        assert_eq!(
            currency_hint_next(GUIDE6_COINS),
            Some((GUIDE6_ACORNS, false))
        );
        assert_eq!(currency_hint_next(GUIDE6_ACORNS), Some((0, true)));
        assert_eq!(currency_hint_next(0), None);
        assert_eq!(currency_hint_next(GUIDE6_READY), None);
    }

    /// Le panneau `0x33` (nom du village) est le sommet de la pile de
    /// panneaux : l'XP de sortie de tutoriel et le panneau 0xb l'attendent.
    #[test]
    fn the_village_name_panel_holds_the_exit_award() {
        assert!(exit_award_blocked(Stage::Exhausted, true));
        assert!(!exit_award_blocked(Stage::Exhausted, false));
        assert!(exit_award_blocked(Stage::Animal, false));
    }

    /// Le panneau 0xb est posé au-dessus de P0 : la couche P0 doit rester
    /// peinte en fin de file, sinon le panneau n'est jamais dessiné.
    #[test]
    fn level_up_panel_keeps_the_p0_layer_after_queue_exhausted() {
        assert!(draws_p0_layer(Stage::Exhausted, true));
        assert!(draws_p0_layer(Stage::Animal, false));
        assert!(draws_p0_layer(Stage::Animal, true));
        assert!(!draws_p0_layer(Stage::Placement, false));
        assert!(!draws_p0_layer(Stage::Market, false));
    }

    /// Fin de la file du tutoriel (`Stage::Exhausted`, `004b4e48` faux au
    /// niveau 2) : la porte de P0 laisse passer, sinon rien du village n'est
    /// peint — ni la barre supérieure (19_000 fiches 0, 1 et 3).
    #[test]
    fn the_top_bar_is_reached_after_the_tutorial_queue() {
        assert!(draws_p0_layer(Stage::Exhausted, false));
        assert!(bar_visible(Stage::Exhausted));
    }

    /// Retour du propriétaire (essai du 30 décembre) : « il ne faut pas l'HUD
    /// avant l'ouverture de la boutique au début du tuto, et il ne faut pas non
    /// plus le voir quand Sid demande d'appuyer sur l'habitat avant l'achat de
    /// l'ami du paresseux ». La visibilité suit l'étape du tutoriel.
    #[test]
    fn the_top_bar_follows_the_tutorial_step() {
        // Avant l'ouverture de la boutique.
        assert!(!bar_visible(Stage::Tools));
        assert!(!bar_visible(Stage::Shop));
        // Pendant la demande d'habitat, avant l'achat du paresseux.
        assert!(!bar_visible(Stage::Animal));
        assert!(!bar_visible(Stage::AnimalPanel));
        // Après l'achat (AnimalUpdate) et en fin de file, au niveau 2.
        assert!(bar_visible(Stage::AnimalUpdate));
        assert!(bar_visible(Stage::Exhausted));
        // Pendant la pose de l'habitat, la boutique est ouverte : barre présente.
        assert!(bar_visible(Stage::Placement));
        assert!(bar_visible(Stage::Market));
    }

    #[test]
    fn bar_moves_with_the_ring_without_stretching() {
        let mut rows = vec![vec![0i16; 30]; 96];
        rows[95][2] = 467;
        rows[5][2] = 683;
        rows[7][2] = 7;
        rows[59] = vec![7, 15, 558, 18, 11, 122, 20, 1];
        for (width, dx) in [(960, 0.), (1137, 86.), (1168, 101.)] {
            for i in BAR_ROWS {
                assert_eq!(bar_position(&rows, i, width).x, f32::from(rows[i][2]) + dx);
            }
            assert_eq!(bar_text_center(&rows, 59, width), vec2(619. + dx, 28.));
        }
    }

    /// 006c57b8 au chargement : 006c9af0 ouvre la quête du niveau et
    /// 0071eae8 en tire le porteur ; sans elle la liste reste vide et
    /// `006cc798` n'active jamais le marcheur (+0x310 nul).
    #[test]
    fn the_opened_quest_gives_the_bubble_carrier() {
        let quest = |name: &str, min: &str, actor: u32| reborn_formats::quests::QuestDef {
            name: name.to_owned(),
            a: 0,
            b: 0,
            prereqs: vec![reborn_formats::quests::Prereq {
                mode: 2,
                value: min.to_owned(),
                extra: 0,
                quest: String::new(),
            }],
            tasks: Vec::new(),
            reward_a: 0,
            reward_b: 0,
            reward_c: 0,
            entity: String::new(),
            loc_intro: String::new(),
            intro_flag: actor,
            loc_title: String::new(),
            loc_hint: String::new(),
            loc_end: String::new(),
            quest_id: 0,
            condition: String::new(),
            flags: [0; 4],
            extra_u16: Vec::new(),
            tail: [0; 2],
        };
        let quests = vec![quest("First", "2", 0), quest("Second", "5", 1)];
        let mut log = reborn_core::quests::QuestLog::from_definitions(quests, vec![]);
        let mut entries = Vec::new();
        for (level, count) in [(1, 0), (2, 1), (5, 2), (5, 2)] {
            quest::refresh(&mut entries, &mut log, level);
            assert_eq!(entries.len(), count);
        }
        assert_eq!(entries[0].marker.actor, 0);
        assert_eq!(entries[1].marker.actor, 1);
    }

    #[test]
    fn anchors_preserve_margins_and_parent_offset() {
        let mut rows = vec![vec![0; 4]; 114];
        rows[107][2] = 120;
        rows[109][2] = 300;
        rows[79][2] = 810;
        assert_eq!(position(&rows, 52, 1200).x, 0.);
        assert_eq!(position(&rows, 79, 1200).x, 1050.);
        assert_eq!(position(&rows, 109, 1200).x, 330.);
        assert!(check_panel(&rows).is_none());
        assert!(check_panel(&[]).is_none());
    }

    /// 005536bc : les fiches 39 à 51 du tiroir GOALS (drapeau 0) gardent
    /// leur x de table, quel que soit le repère horizontal.
    #[test]
    fn quest_drawer_anchors_keep_table_x() {
        let mut rows = vec![vec![0; 30]; 114];
        rows[107][2] = 120;
        rows[39][2] = 61;
        rows[40][2] = -248;
        rows[50][2] = -250;
        rows[51][2] = -278;
        rows[52][2] = 60;
        assert_eq!(position(&rows, 39, 1138).x, 61.);
        assert_eq!(position(&rows, 40, 1138).x, -248.);
        assert_eq!(position(&rows, 50, 1138).x, -250.);
        assert_eq!(position(&rows, 51, 1138).x, -278.);
        assert_eq!(position(&rows, 40, 960).x, -248.);
        assert_eq!(position(&rows, 52, 1138).x, 60.);
    }

    #[test]
    fn hit_rules_follow_006fb1b0() {
        let mut rows = vec![vec![0; 4]; 114];
        rows[107][2] = 104;
        rows[79][2] = 899;
        rows[87][2] = 899;
        assert_eq!(position(&rows, 79, 1138).x, 899. + 178.);
        assert_eq!(position(&rows, 87, 1138).x, 899. + 178.);
        // Pas 0 : STUFF (0x4f) seulement si UI+a27 est nul.
        assert_eq!(
            next_step(Stage::Tools, false, true, false, 0),
            Some((Stage::Shop, true))
        );
        assert_eq!(next_step(Stage::Tools, true, true, false, 0), None);
        assert_eq!(next_step(Stage::Tools, false, false, true, 0), None);
        // Pas 1 : seul Shop (0x57) est accepté.
        assert_eq!(
            next_step(Stage::Shop, true, true, true, 0),
            Some((Stage::Market, false))
        );
        assert_eq!(next_step(Stage::Shop, true, false, false, 0), None);
        // Cas 2 : bulle masquée, aucune transition supplémentaire ici.
        assert_eq!(next_step(Stage::Market, true, true, true, 0), None);
    }

    #[test]
    fn the_top_bar_amounts_sit_on_the_two_fields() {
        // Fiches 59 et 60 de 19_000 : boîtes 122×20 en (558, 18) et 110×20
        // en (745, 18), dans les deux champs blancs de la fiche 5
        // (24_004 3, x 464..892) ; centres (619, 28) et (800, 28).
        let mut rows = vec![vec![0i16; 16]; 96];
        rows[5] = vec![1, 93, 683, 0, 25, 4, 3, -1];
        rows[7] = vec![1, 113, 7, 0, 25, 4, 269, -1];
        rows[59] = vec![7, 15, 558, 18, 11, 122, 20, 1];
        rows[60] = vec![7, 16, 745, 18, 11, 110, 20, 1];
        assert_eq!(bar_text_center(&rows, 59, 960), vec2(619., 28.));
        assert_eq!(bar_text_center(&rows, 60, 960), vec2(800., 28.));
    }

    /// 0080834c : le portefeuille du profil neuf vaut 5000 et 20 ; 00808580
    /// n'affiche que les cases 0 et 1 (research/98).
    #[test]
    fn the_top_bar_amounts_come_from_the_profile_wallet() {
        assert_eq!(bar_wallet([5000, 20, 0]), [5000, 20]);
        assert_eq!(bar_wallet([17, 20, 0]), [17, 20]);
    }

    #[test]
    fn the_avatar_is_stretched_to_the_frame_bounds() {
        let pos = vec2(466., 32.);
        let fm = vec2(10., 9.);
        let (p, scale) = bar_bounds_paint(pos, [-33., -33., 66., 66.], vec2(46., 48.), fm);
        assert_eq!(p + scale * fm, vec2(433., -1.));
        assert_eq!(scale * vec2(46., 48.), vec2(66., 66.));
    }

    /// 0054313c : taille peinte des fiches de la barre. Sans drapeau dans
    /// `word[28]`, `fVar10 = fVar11 = 1.0` : la plaque 269 (`24_004`, bounds
    /// `(2, 0, 232, 57)`) est peinte 232 × 57 unités, l'avatar 464 (bounds
    /// `(-33, -33, 66, 66)`) 66 × 66, l'image d'avatar `42_003` 0 (bounds
    /// `(-36, -36, 72, 72)`) 72 × 72. Le corps clair mesuré dans la référence
    /// (195 × 31) est la partie opaque de la texture, pas une échelle de 0,85.
    #[test]
    fn the_top_bar_frames_paint_at_their_native_size() {
        let mut rows = vec![vec![0i16; 30]; 100];
        let row = |a: [i16; 8]| {
            let mut v = vec![0i16; 30];
            v[..8].copy_from_slice(&a);
            v
        };
        rows[5] = row([1, 93, 683, 0, 25, 4, 3, -1]);
        rows[7] = row([1, 113, 7, 0, 25, 4, 269, -1]);
        rows[93] = row([1, 230, 466, 32, 25, 4, 464, -1]);
        rows[94] = row([1, 226, 466, 32, 25, 42, 0, -1]);
        rows[59] = row([7, 15, 558, 18, 11, 122, 20, 1]);
        rows[60] = row([7, 16, 745, 18, 11, 110, 20, 1]);
        let unit = vec2(1280. / 960., 720. / 640.);
        for i in BAR_ROWS {
            assert_eq!(bar_paint_scale(&rows[i], unit, 1280), vec2(1., 1.));
            assert_eq!(bar_paint_scale(&rows[i], unit, 960), vec2(1., 1.));
        }
        assert_eq!(bar_paint_scale(&rows[59], unit, 1280), vec2(1., 1.));
        assert_eq!(bar_paint_scale(&rows[60], unit, 1280), vec2(1., 1.));
        // Plaque 269 : 232 × 57 unités de table, sans facteur.
        assert_eq!(
            vec2(232., 57.) * bar_paint_scale(&rows[7], unit, 1280),
            vec2(232., 57.)
        );
        // Avatar : fond 464 = 66 × 66, image 42_003 0 = 72 × 72, échelle 1,0.
        assert_eq!(
            vec2(66., 66.) * bar_paint_scale(&rows[93], unit, 1280),
            vec2(66., 66.)
        );
        assert_eq!(
            vec2(72., 72.) * bar_paint_scale(&rows[94], unit, 1280),
            vec2(72., 72.)
        );
        // Drapeaux levés (aucune fiche de la barre) : la formule de 0054313c
        // rend `(largeur/960)/d` et `(hauteur/640)/d`.
        rows[7][28] = 3;
        assert_eq!(
            bar_paint_scale(&rows[7], unit, 1280),
            vec2(1280. / 960., 720. / 640.)
        );
    }

    #[test]
    fn bar_paints_only_one_name() {
        let lang = LoadedLang {
            entries: vec![(BAR_TITLE_KEY.into(), "A".into())],
        };
        for (name, expected) in [(None, "A"), (Some(""), "A"), (Some("B"), "B")] {
            let labels = bar_texts(None, 2, &lang, name);
            assert_eq!(labels, [(10, expected.into()), (16, "2".into())]);
        }
    }

    #[test]
    fn bar_text_uses_type_seven_fields() {
        let mut rows = vec![vec![0; 30]; 96];
        rows[10] = vec![7, 94, 59, 13, 11, 170, 28, 1];
        rows[16] = vec![7, 78, 17, 17, 11, 30, 23, 1];
        assert_eq!(bar_text_center(&rows, BAR_TITLE_ROW, 960), vec2(144., 27.));
        assert_eq!(bar_text_center(&rows, BAR_LEVEL_ROW, 960), vec2(32., 28.));
        assert_eq!(bar_level_text(12), "12");
    }
}

#[cfg(test)]
mod fleche_de_quete_tests {
    use super::*;

    /// La flèche orange est posée au-dessus de la bulle (research/223 §7).
    #[test]
    fn la_pointe_de_la_fleche_orange_tombe_sur_le_bord_haut_de_la_bulle() {
        let bulle = [815.0, 454.0, 119.0, 207.0];
        let cible = Habitat::quest_pointer_target(bulle);
        assert!((cible.x - (815.0 + 59.5)).abs() < 0.01);
        assert!((cible.y - 454.0).abs() < 0.01);
    }
}

/// Rejeu complet sur le cache privé : l'état obtenu est celui d'après
/// tutoriel (les trois paresseux, niveau 2, `Breeding1` terminée).
///
/// ```bash
/// REBORN_TEST_CACHE=~/iav-cache \
///   cargo test --locked -p reborn-app debug_skip_tutorial -- --ignored --nocapture
/// ```
#[test]
#[ignore = "cache privé et affichage graphique requis"]
fn debug_skip_tutorial_reaches_the_post_tutorial_village() {
    let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
    macroquad::Window::from_config(crate::window_conf(), async move {
        let mut screen = LoadingScreen::load(&cache).unwrap();
        let mut hud = screen.preview.take().unwrap();
        let mut scene = screen.projection.take().unwrap();
        let now = 10_000;
        scene.passage.begin(now);
        scene.update_camera(now, Stage::Tools, false);
        assert!(hud.debug_play_tutorial(&mut scene, now));
        let family = hud.family.get().expect("famille installée");
        assert_eq!(family.stage, Stage::Exhausted);
        assert_eq!(hud.step(), Stage::Exhausted);
        assert!(hud.tutorial_over());
        assert_eq!(hud.guide6.get(), 0);
        assert_eq!(hud.members.get(), 3);
        assert!(hud.quests.borrow().is_completed("Breeding1"));
        assert!(hud.reward_earned.get());
        assert!(hud.game.borrow().level >= 2);
        let entries = hud.quest_entries.borrow();
        let log = hud.quests.borrow();
        assert_eq!(
            entries
                .iter()
                .map(|e| (log.defs[e.index].name.as_str(), e.marker.actor))
                .collect::<Vec<_>>(),
            [("CompleteFamily1", 0), ("Placement1", 1)]
        );
        scene.set_quests(entries.iter().map(|e| (e.marker, true)));
        scene.update_camera(now + 10000, hud.step(), false).unwrap();
        scene
            .draw(
                [1280, 720],
                now + 10000,
                hud.step(),
                false,
                false,
                false,
                None,
            )
            .unwrap();
        for entry in entries.iter() {
            assert!(scene.quest_marker_rect(entry.marker).is_some());
        }
        assert!(hud.hatch_coins.get() > 0);
        let wallet = hud.wallet(family);
        assert!(wallet[0] > 0, "solde de pièces après le tutoriel");
        // 004dcfd0 : la pose validée note l'origine du temps de l'habitat ;
        // sans elle la fiche 15 de P6 reste vide (ni minuterie, ni butin).
        assert!(
            scene.habitat_start().is_some(),
            "origine du temps de l'habitat notée par 0073d19c"
        );
    });
}

/// Panneau « famille réunie » (P2) avec la ligne de bonus de la fiche 9
/// (`MessageFamilyComplete_Info`, recherche 268).
///
/// ```bash
/// REBORN_TEST_CACHE=~/iav-cache REBORN_TEST_CAPTURE=/tmp/reunion \
///   cargo test --locked -p reborn-app reunion_bonus_capture -- --ignored --nocapture
/// ```
#[test]
#[ignore = "cache privé et affichage graphique requis"]
fn reunion_bonus_capture() {
    let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
    let out = std::env::var("REBORN_TEST_CAPTURE").ok();
    macroquad::Window::from_config(crate::window_conf(), async move {
        let mut screen = LoadingScreen::load(&cache).unwrap();
        let mut hud = screen.preview.take().unwrap();
        let mut scene = screen.projection.take().unwrap();
        let now = 10_000;
        scene.passage.begin(now);
        scene.update_camera(now, Stage::Tools, false);
        assert!(hud.debug_play_tutorial(&mut scene, now));
        screen.projection = Some(scene);
        assert!(hud.reunion.is_some());
        hud.guide6.set(GUIDE6_REUNION);
        let size = [screen_width() as u32, screen_height() as u32];
        clear_background(BLACK);
        hud.draw(&screen, size, now, None);
        if let Some(root) = &out {
            get_screen_data().export_png(&format!("{root}/reunion.png"));
        }
        next_frame().await;
    });
}

/// Le porte-monnaie reçoit les ressources du panneau de debug, sans aucune
/// table : c'est l'addition faite dans `wallet`, relue à chaque affichage.
///
/// ```bash
/// REBORN_TEST_CACHE=~/iav-cache REPBORN_TEST_CAPTURE=/tmp/x.png \
///   cargo test --locked -p reborn-app debug_grant_reaches_the_wallet -- --ignored --nocapture
/// ```
#[test]
#[ignore = "cache privé et affichage graphique requis"]
fn debug_grant_reaches_the_wallet() {
    let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
    macroquad::Window::from_config(crate::window_conf(), async move {
        let mut screen = LoadingScreen::load(&cache).unwrap();
        let mut hud = screen.preview.take().unwrap();
        let family = screen.projection.as_ref().unwrap().family().unwrap();
        hud.family.set(Some(family));
        let before = hud.wallet(family);
        for (grant, slot) in [(1_000, 0), (10, 1), (2, 2)] {
            crate::debug_menu::force(|s| {
                s.coins = 0;
                s.acorns = 0;
                s.hearts = 0;
                match slot {
                    0 => s.coins = grant,
                    1 => s.acorns = grant,
                    _ => s.hearts = grant,
                }
            });
            assert_eq!(hud.wallet(family)[slot], before[slot] + grant);
        }
        crate::debug_menu::force(|s| {
            s.coins = 0;
            s.acorns = 0;
            s.hearts = 0;
        });
        assert_eq!(hud.wallet(family), before);
        // Le gain d'XP passe par `gain_xp` : le multiplicateur y est relu.
        // Niveau 2 : le seuil du niveau est 15 (21_000), le gain reste petit.
        hud.game.borrow_mut().level = 2;
        hud.game.borrow_mut().xp = 0;
        crate::debug_menu::force(|s| s.xp_mult = 10);
        hud.gain_xp(1, 1_000);
        assert_eq!(hud.game.borrow().xp, 10);
        crate::debug_menu::force(|s| s.xp_mult = 1);
        hud.gain_xp(1, 1_000);
        assert_eq!(hud.game.borrow().xp, 11);
    });
}

/// Capture hors écran de **notre** barre supérieure, au seul moment où elle
/// existe (`bar_visible`, research/247) : le lot -2 avait pris ses captures
/// pendant « clique l'habitat » (`Stage::Animal`), où la barre est masquée.
///
/// ```bash
/// REBORN_TEST_CACHE=~/iav-cache REBORN_TEST_CAPTURE=/tmp/barre.png \
///   cargo test --locked -p reborn-app hud_barre_capture -- --ignored --nocapture
/// ```
#[test]
#[ignore = "cache privé et affichage graphique requis"]
fn hud_barre_capture() {
    use macroquad::prelude::*;
    let cache = std::path::PathBuf::from(std::env::var_os("REBORN_TEST_CACHE").unwrap());
    let path = std::env::var("REBORN_TEST_CAPTURE").unwrap();
    let read = |k: &str, d: i32| std::env::var(k).map_or(d, |v| v.parse().expect("entier attendu"));
    let mut conf = crate::window_conf();
    conf.window_width = read("REBORN_TEST_W", 1280);
    conf.window_height = read("REBORN_TEST_H", 720);
    conf.window_resizable = false;
    macroquad::Window::from_config(conf, async move {
        let mut screen = LoadingScreen::load(&cache).unwrap();
        let mut hud = screen.preview.take().unwrap();
        let mut family = screen.projection.as_ref().unwrap().family().unwrap();
        family.stage = Stage::Exhausted;
        hud.family.set(Some(family));
        hud.game.get_mut().level = 2;
        hud.step = Stage::Exhausted;
        assert!(bar_visible(hud.step));
        clear_background(BLACK);
        let size = [screen_width() as u32, screen_height() as u32];
        hud.draw(&screen, size, 1000, None);
        get_screen_data().export_png(&path);
    });
}

#[cfg(test)]
mod tests_land {
    use super::*;

    /// Le contour bleu suit la parcelle dès le tap (`00621598`) : `P14` ou sa
    /// confirmation ouverte, la sélection du monde pointe la même parcelle.
    #[test]
    fn land_selection_follows_the_click_then_clears() {
        let parcel = (14, 0);
        // Tap : ni panneau ni confirmation encore, mais l'objet est choisi.
        assert_eq!(
            land_selection(false, None, false, None, Some(parcel)),
            Some(parcel)
        );
        // P14 ouvert (`00516210`).
        assert_eq!(
            land_selection(true, Some(parcel), false, None, Some(parcel)),
            Some(parcel)
        );
        // Confirmation ouverte (`006f36cc`).
        assert_eq!(
            land_selection(false, Some(parcel), true, Some(parcel), Some(parcel)),
            Some(parcel)
        );
        // Fermeture sans achat : plus rien.
        assert_eq!(land_selection(false, None, false, None, None), None);
        // La confirmation d'une autre parcelle prime sur la sélection du monde.
        assert_eq!(
            land_selection(false, None, true, Some((7, 14)), Some(parcel)),
            Some((7, 14))
        );
    }

    /// `005f7218` : 300 ms (`00621598`) avant l'ouverture de P14, jamais moins.
    #[test]
    fn land_wait_counts_down_three_hundred_milliseconds() {
        let mut wait = Habitat::LAND_TAP_DELAY_MS;
        assert_eq!(wait, 300);
        wait = land_wait_step(wait, 16);
        assert_eq!(wait, 284);
        wait = land_wait_step(wait, 284);
        assert_eq!(wait, 0);
        assert_eq!(land_wait_step(0, 16), 0);
    }
}
