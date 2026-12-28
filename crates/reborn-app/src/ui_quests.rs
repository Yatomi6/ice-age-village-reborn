//! C14 UI Reborn — Quêtes, objectifs, popups et dialogues guidés.
//!
//! Écrans reconstruits avec le kit `ui_reborn` d'après les captures originales
//! #4 (popup de quête bleu), #22–#23 (dialogue vert à étapes) et #24
//! (confirmation de destination), hors dépôt, et
//! `docs/design/ui-reborn-ecrans.md` §8 + `docs/design/ui-reborn.md` §4.4.
//! Le panneau GOALS n'a pas de capture dédiée : son gabarit reprend le panneau
//! vert « quêtes / confirmation » (§4.4) et les zones du HUD (bouton GOALS).
//!
//! Provenance (aucune valeur de gameplay inventée) :
//! - quêtes, tâches, prérequis, récompenses : `21_003` / `21_004`
//!   (`rebuild_formats::quests`, `research/12-quests.md`, `research/23-quest-rewards.md`) ;
//! - état : `IceAgeQuestStatuses` via `reborn-core::QuestLog` ;
//! - libellés : clés `.LANG` existantes (`MessageHUD_Quest`, `Quest_Title_*`
//!   via `QuestDef::loc_title`, `Quest_Intro_*`, `Quest_End_*`, `Quest_Task_*`,
//!   `Quest_Reward`, `Quest_AcceptBTN`, `Quest_GoToBTN`, `Quest_SkipBTN`,
//!   `MarketItemUnlockLevel`, `MainHelp_Resources_{Coins,Cash,Xp}_Title`,
//!   `MessageToIceWorld`, `MessageToDinoWorld`, `MessageCashConfirmCancel`,
//!   `MessageCashConfirmYes`, `MainOKLabel`, `MessageQuestionMark`) ;
//! - prix de passe : aucun coût décodé (C1 PC-08, `Quest_SkipBTN` = `%i`) →
//!   le bouton `Skip` reste **masqué** tant que `SKIP_PRICE` vaut `None` ;
//! - destination : tâches Dino World (kinds 34/35/45, `research/23` §4) →
//!   `DinoWorld`, sinon `IceWorld` (capture #24, confiance moyenne).

use super::ui_reborn::{self, draw_close, draw_panel, Bounds, ButtonState};
use super::*;
use reborn_formats::quests::{QuestDef, TaskKind};

/// Lignes visibles dans la liste des quêtes du panneau GOALS.
pub(super) const LIST_ROWS: usize = 7;
/// Tâches affichées dans le détail (`21_003` : jusqu'à 3 tâches).
pub(super) const DETAIL_TASKS: usize = 3;
/// Prérequis affichés (`21_003` : 4 emplacements).
pub(super) const DETAIL_PREREQS: usize = 4;

/// Prix de passe non décodé (PC-08) : le bouton `Quest_SkipBTN` est masqué.
pub(super) const SKIP_PRICE: Option<u32> = None;

fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color::from_rgba(r, g, b, a)
}

fn relative(parent: Bounds, x: f32, y: f32, w: f32, h: f32) -> Bounds {
    Bounds {
        x: parent.x + parent.w * x,
        y: parent.y + parent.h * y,
        w: parent.w * w,
        h: parent.h * h,
    }
}

fn green_panel() -> Color {
    ui_reborn::GREEN
}

fn green_dark() -> Color {
    rgba(46, 140, 0, 250)
}

fn white_card() -> Color {
    ui_reborn::CARD
}

fn dark_text() -> Color {
    rgba(28, 110, 156, 255)
}

// =====================================================================
// Données (libellés, état, tâches, récompenses, prérequis, flux)
// =====================================================================

/// Icône d'état (remplace les `[x]`/`[ ]` du client R6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum IconState {
    /// Tâche ou quête terminée (coche).
    Done,
    /// Quête active (pastille + pointeur).
    Active,
    /// Quête ou tâche disponible (cercle).
    Available,
    /// Verrouillée (cadenas).
    Locked,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct TaskView {
    pub text: String,
    pub done: bool,
    /// Compteur décodé uniquement pour `CollectCoinsTotal` (`kind 19`, `e`).
    pub counter: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct RewardEntry {
    pub label: String,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PrereqRow {
    pub text: String,
    pub ok: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum QuestAction {
    Accept,
    Guide,
    Disabled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Destination {
    IceWorld,
    DinoWorld,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum QuestFlow {
    Intro { quest: String, dest: Destination },
    Objective { quest: String, dest: Destination },
    Destination { quest: String, dest: Destination },
    Complete { quest: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FlowInput {
    Advance,
    Confirm,
    Cancel,
    Close,
}

/// Texte `.LANG` formaté, `None` si la clé manque, est vide ou garde un
/// substituant sans valeur (PC-08). Aucun identifiant brut n'est renvoyé.
pub(super) fn loc_text(lang: &HashMap<String, String>, key: &str) -> Option<String> {
    let raw = lang.get(key)?;
    let text = format_lang(raw, lang, &[])?;
    let text = text.trim().to_string();
    (!text.is_empty()).then_some(text)
}

/// Titre localisé d'une quête (`Quest_Title_*`), `None` si absent.
pub(super) fn title_for(
    ql: &QuestLog,
    lang: &HashMap<String, String>,
    name: &str,
) -> Option<String> {
    loc_text(lang, &ql.def(name)?.loc_title)
}

/// Quête démarrée : active courante du cœur ou statut `raw[0..4] != 0`
/// (plusieurs quêtes peuvent être démarrées dans `IceAgeQuestStatuses`).
fn quest_started(ql: &QuestLog, name: &str) -> bool {
    ql.active.as_deref() == Some(name) || ql.is_started(name)
}

/// Objectif explicitement terminé par le cœur et connu de la table `21_004`.
/// Un objectif inconnu (absent de la table) n'est jamais validé par défaut.
pub(super) fn task_done(ql: &QuestLog, quest: &str, task: &str) -> bool {
    ql.tasks.contains_key(task) && ql.is_task_done(quest, task)
}

/// État affiché d'une quête : terminée, active, disponible ou verrouillée.
pub(super) fn quest_status(ql: &QuestLog, def: &QuestDef, level: u32) -> IconState {
    if quest_completed(ql, &def.name) {
        IconState::Done
    } else if quest_started(ql, &def.name) {
        IconState::Active
    } else if quest_unlocked(def, level, |name| quest_completed(ql, name)).is_ok() {
        IconState::Available
    } else {
        IconState::Locked
    }
}

/// Index de la quête active dans la liste, sinon 0 (liste vide incluse).
#[allow(dead_code)] // branché dans main.rs au lot d'intégration
pub(super) fn active_index(ql: &QuestLog) -> usize {
    ql.active
        .as_deref()
        .and_then(|name| ql.defs.iter().position(|d| d.name == name))
        .unwrap_or(0)
}

/// Sélection mémorisée du panneau GOALS : un départ vers le village
/// (`leave_for_village`) puis une réouverture (`open`) restaure la ligne
/// choisie ; sinon la quête active est sélectionnée (0 si liste vide).
#[allow(dead_code)] // branché dans main.rs au lot d'intégration
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct QuestSelection {
    selected: usize,
    name: Option<String>,
    returning: bool,
}

#[allow(dead_code)] // branché dans main.rs au lot d'intégration
impl QuestSelection {
    pub(super) fn new() -> Self {
        Self::default()
    }

    pub(super) fn selected(&self) -> usize {
        self.selected
    }

    /// À l'ouverture du panneau : restaure la sélection mémorisée si elle
    /// existe encore, sinon la quête active. Liste vide : 0.
    pub(super) fn open(&mut self, ql: &QuestLog) {
        let saved = self.name.as_deref().filter(|_| self.returning);
        let index = saved
            .and_then(|name| ql.defs.iter().position(|def| def.name == name))
            .unwrap_or_else(|| active_index(ql));
        self.returning = false;
        self.selected = index;
        self.name = ql.defs.get(index).map(|def| def.name.clone());
    }

    /// Sélectionne une ligne existante (ignore un index hors liste).
    pub(super) fn select(&mut self, ql: &QuestLog, index: usize) {
        if let Some(def) = ql.defs.get(index) {
            self.name = Some(def.name.clone());
            self.selected = index;
        }
    }

    /// Mémorise la ligne courante avant un départ vers le village.
    pub(super) fn leave_for_village(&mut self) {
        self.returning = true;
    }
}

/// Action principale du détail : accepter (disponible), guider (quête active)
/// ou rien (terminée/verrouillée). Aucune action factice.
pub(super) fn primary_action(ql: &QuestLog, def: &QuestDef, level: u32) -> QuestAction {
    if quest_completed(ql, &def.name) {
        return QuestAction::Disabled;
    }
    // Une quête déjà démarrée reste guidable (aucun blocage rétroactif),
    // y compris quand plusieurs statuts sont actifs simultanément.
    if quest_started(ql, &def.name) {
        return QuestAction::Guide;
    }
    if quest_unlocked(def, level, |name| quest_completed(ql, name)).is_err() {
        QuestAction::Disabled
    } else {
        QuestAction::Accept
    }
}

/// Tâches localisées (`Quest_Task_<task>`). Une clé absente ou non formatable
/// est masquée (jamais le nom technique de la tâche). Seul le compteur des
/// tâches de type `CollectCoinsTotal` est décodé (`collected / e`).
pub(super) fn task_views(
    ql: &QuestLog,
    def: &QuestDef,
    lang: &HashMap<String, String>,
) -> Vec<TaskView> {
    def.tasks
        .iter()
        .filter_map(|task| {
            let text = loc_text(lang, &format!("Quest_Task_{task}"))?;
            let done = task_done(ql, &def.name, task);
            let counter = ql.tasks.get(task).and_then(|td| {
                if td.kind_enum() == TaskKind::CollectCoinsTotal && td.e > 0 {
                    let collected = ql
                        .collected
                        .get(&def.name)
                        .copied()
                        .unwrap_or(0)
                        .min(td.e as u64);
                    Some(format!(
                        "{} / {}",
                        scene_ui::counter(collected),
                        scene_ui::counter(td.e)
                    ))
                } else {
                    None
                }
            });
            Some(TaskView {
                text,
                done,
                counter,
            })
        })
        .collect()
}

/// Étape courante du dialogue guidé : `(index 1-based, total, tâche)`.
pub(super) fn current_task(
    ql: &QuestLog,
    def: &QuestDef,
    lang: &HashMap<String, String>,
) -> Option<(usize, usize, TaskView)> {
    let views = task_views(ql, def, lang);
    let total = views.len();
    if total == 0 {
        return None;
    }
    let index = views.iter().position(|v| !v.done).unwrap_or(total - 1);
    let task = views[index].clone();
    Some((index + 1, total, task))
}

/// Récompenses décodées (`reward_a` pièces, `reward_b` glands, `reward_c` XP,
/// `research/23` §2). Une récompense nulle ou sans libellé `.LANG` est omise.
pub(super) fn reward_entries(lang: &HashMap<String, String>, def: &QuestDef) -> Vec<RewardEntry> {
    let mut out = Vec::new();
    for (key, amount) in [
        ("MainHelp_Resources_Coins_Title", def.reward_coins()),
        ("MainHelp_Resources_Cash_Title", def.reward_currency()),
        ("MainHelp_Resources_Xp_Title", def.reward_xp()),
    ] {
        if amount == 0 {
            continue;
        }
        if let Some(label) = loc_text(lang, key) {
            out.push(RewardEntry {
                label,
                value: scene_ui::counter(amount),
            });
        }
    }
    out
}

/// Prérequis décodés : niveau minimum (mode 2, `MarketItemUnlockLevel`) et
/// quête terminée (mode 1, titre localisé). Modes 0/3 ignorés, modes inconnus
/// masqués (aucun texte inventé).
pub(super) fn prereq_rows(
    lang: &HashMap<String, String>,
    def: &QuestDef,
    level: u32,
    completed: &dyn Fn(&str) -> bool,
    title: &dyn Fn(&str) -> Option<String>,
) -> Vec<PrereqRow> {
    let mut out = Vec::new();
    for prereq in &def.prereqs {
        match prereq.mode {
            1 => {
                if let Some(quest) = prereq.required_quest() {
                    if let Some(text) = title(quest) {
                        out.push(PrereqRow {
                            text,
                            ok: completed(quest),
                        });
                    }
                }
            }
            2 => {
                if let Some(need) = prereq.min_level() {
                    if let Some(text) = lang
                        .get("MarketItemUnlockLevel")
                        .and_then(|raw| format_lang(raw, lang, &[need.to_string()]))
                    {
                        out.push(PrereqRow {
                            text,
                            ok: level >= need,
                        });
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// Premier prérequis bloquant, libellé `.LANG`, pour le message de refus.
pub(super) fn lock_reason(
    lang: &HashMap<String, String>,
    ql: &QuestLog,
    def: &QuestDef,
    level: u32,
    completed: &dyn Fn(&str) -> bool,
) -> Option<String> {
    prereq_rows(lang, def, level, completed, &|name| {
        title_for(ql, lang, name)
    })
    .into_iter()
    .find(|row| !row.ok)
    .map(|row| row.text)
}

/// Libellé `.LANG` `Quest_SkipBTN` formaté avec le prix. Sans prix décodé
/// (`None`), retourne `None` : le bouton est masqué (PC-08).
pub(super) fn skip_label(lang: &HashMap<String, String>, price: Option<u32>) -> Option<String> {
    let arg = price?;
    let raw = lang.get("Quest_SkipBTN")?;
    format_lang(raw, lang, &[arg.to_string()])
}

/// Destination de la quête : Dino World si une de ses tâches utilise un kind
/// Dino World (34, 35, 45 ; `research/23` §4), sinon Ice World (capture #24).
pub(super) fn destination_for(ql: &QuestLog, def: &QuestDef) -> Destination {
    let dino = def.tasks.iter().any(|task| {
        ql.tasks.get(task).is_some_and(|td| {
            matches!(
                td.kind_enum(),
                TaskKind::VisitDinoWorld | TaskKind::ReturnFromDinoWorld | TaskKind::Unknown45
            )
        })
    });
    if dino {
        Destination::DinoWorld
    } else {
        Destination::IceWorld
    }
}

/// Message `.LANG` de confirmation de destination.
pub(super) fn destination_message(
    lang: &HashMap<String, String>,
    dest: Destination,
) -> Option<String> {
    let key = match dest {
        Destination::IceWorld => "MessageToIceWorld",
        Destination::DinoWorld => "MessageToDinoWorld",
    };
    loc_text(lang, key)
}

/// Premier objet du village correspondant à la cible d'une tâche ou de la
/// quête (branchement réel de `Go There!` / `Yes` vers le village).
pub(super) fn go_target(
    ql: &QuestLog,
    def: &QuestDef,
    objects: &[reborn_core::PlacedObject],
) -> Option<usize> {
    let mut entities: Vec<&str> = Vec::new();
    for task in &def.tasks {
        if task_done(ql, &def.name, task) {
            continue;
        }
        if let Some(td) = ql.tasks.get(task) {
            if !td.entity.is_empty() {
                entities.push(td.entity.as_str());
            }
            for entity in &td.entities {
                if !entity.is_empty() {
                    entities.push(entity.as_str());
                }
            }
        }
    }
    if !def.entity.is_empty() {
        entities.push(def.entity.as_str());
    }
    objects
        .iter()
        .position(|object| entities.iter().any(|entity| *entity == object.name))
}

pub(super) fn completed_names(log: &QuestLog) -> impl Iterator<Item = &str> {
    log.statuses.iter().filter_map(|status| {
        // Same marker as quests::status_completed, linear scan on every frame.
        (status.raw[4..8] != [0; 4]).then_some(status.name.as_str())
    })
}

/// Transition pure du dialogue guidé (clavier et clic partagent la même table).
pub(super) fn next_flow(flow: &QuestFlow, input: FlowInput) -> Option<QuestFlow> {
    match (flow, input) {
        (QuestFlow::Intro { quest, dest }, FlowInput::Advance) => Some(QuestFlow::Objective {
            quest: quest.clone(),
            dest: *dest,
        }),
        (QuestFlow::Intro { .. }, FlowInput::Close | FlowInput::Cancel) => None,
        (QuestFlow::Objective { quest, dest }, FlowInput::Advance) => {
            Some(QuestFlow::Destination {
                quest: quest.clone(),
                dest: *dest,
            })
        }
        (QuestFlow::Objective { .. }, FlowInput::Close | FlowInput::Cancel) => None,
        (QuestFlow::Destination { .. }, FlowInput::Confirm) => None,
        (QuestFlow::Destination { quest, dest }, FlowInput::Cancel | FlowInput::Close) => {
            Some(QuestFlow::Objective {
                quest: quest.clone(),
                dest: *dest,
            })
        }
        (QuestFlow::Complete { .. }, _) => None,
        (_, _) => Some(flow.clone()),
    }
}

/// Entrée de flux associée à un clic sur les boutons du dialogue.
pub(super) fn flow_click(flow: &QuestFlow, selection: Selection) -> Option<FlowInput> {
    match (flow, selection) {
        (QuestFlow::Intro { .. }, Selection::QuestNext) => Some(FlowInput::Advance),
        (QuestFlow::Intro { .. }, Selection::QuestClose) => Some(FlowInput::Close),
        (QuestFlow::Objective { .. }, Selection::QuestGo) => Some(FlowInput::Advance),
        (QuestFlow::Objective { .. }, Selection::QuestClose) => Some(FlowInput::Close),
        (QuestFlow::Objective { .. }, Selection::QuestSkip) => None,
        (QuestFlow::Destination { .. }, Selection::QuestConfirmYes) => Some(FlowInput::Confirm),
        (QuestFlow::Destination { .. }, Selection::QuestConfirmNo) => Some(FlowInput::Cancel),
        (QuestFlow::Complete { .. }, Selection::QuestNext) => Some(FlowInput::Advance),
        (QuestFlow::Complete { .. }, Selection::QuestClose) => Some(FlowInput::Close),
        _ => None,
    }
}

// =====================================================================
// Layouts
// =====================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct GoalsLayout {
    pub panel: Bounds,
    pub header: Bounds,
    pub title: Bounds,
    pub list: Bounds,
    pub rows: [Bounds; LIST_ROWS],
    pub detail: Bounds,
    pub detail_title: Bounds,
    pub detail_intro: Bounds,
    pub detail_tasks: [Bounds; DETAIL_TASKS],
    pub detail_reward_label: Bounds,
    pub detail_rewards: Bounds,
    pub detail_prereqs: [Bounds; DETAIL_PREREQS],
    pub accept: Bounds,
    pub close: Bounds,
}

impl GoalsLayout {
    pub(super) fn new(width: f32, height: f32) -> Self {
        let area = |values| Bounds::percent(width, height, values);
        // Panneau vert (R12 §4.4 ; aucune capture GOALS dédiée).
        let panel = area([7.2, 6.0, 85.6, 82.0]);
        let header = relative(panel, 0.0, 0.0, 1.0, 0.085);
        let title = relative(header, 0.05, 0.12, 0.82, 0.76);
        let list = relative(panel, 0.02, 0.12, 0.36, 0.85);
        let detail = relative(panel, 0.40, 0.12, 0.58, 0.85);
        let rows = std::array::from_fn(|i| {
            let step = 1.0 / LIST_ROWS as f32;
            relative(list, 0.01, i as f32 * step + 0.004, 0.98, step * 0.94)
        });
        let detail_title = relative(detail, 0.02, 0.00, 0.96, 0.09);
        let detail_intro = relative(detail, 0.02, 0.10, 0.96, 0.13);
        let detail_tasks =
            std::array::from_fn(|i| relative(detail, 0.02, 0.26 + i as f32 * 0.075, 0.96, 0.07));
        let detail_reward_label = relative(detail, 0.02, 0.49, 0.96, 0.07);
        let detail_rewards = relative(detail, 0.02, 0.56, 0.96, 0.08);
        let detail_prereqs =
            std::array::from_fn(|i| relative(detail, 0.02, 0.68 + i as f32 * 0.042, 0.96, 0.04));
        let accept = relative(detail, 0.27, 0.86, 0.46, 0.13);
        let close = ui_reborn::corner(panel);
        Self {
            panel,
            header,
            title,
            list,
            rows,
            detail,
            detail_title,
            detail_intro,
            detail_tasks,
            detail_reward_label,
            detail_rewards,
            detail_prereqs,
            accept,
            close,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct IntroLayout {
    pub panel: Bounds,
    pub title: Bounds,
    pub intro: Bounds,
    pub action: Bounds,
    pub close: Bounds,
    pub portrait: Bounds,
}

impl IntroLayout {
    pub(super) fn new(width: f32, height: f32) -> Self {
        let area = |values| Bounds::percent(width, height, values);
        // Capture #22 : panneau vert 32,2–93,8 % x, 22,2–82,2 % y.
        let panel = area([32.2, 22.7, 61.2, 59.1]);
        let title = relative(panel, 0.06, 0.05, 0.80, 0.28);
        let intro = relative(panel, 0.08, 0.36, 0.84, 0.32);
        let action = relative(panel, 0.30, 0.74, 0.40, 0.16);
        let close = ui_reborn::corner(panel);
        let portrait = area([8.6, 20.5, 25.6, 68.5]);
        Self {
            panel,
            title,
            intro,
            action,
            close,
            portrait,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ObjectiveLayout {
    pub panel: Bounds,
    pub title: Bounds,
    pub band: Bounds,
    pub icon: Bounds,
    pub counter: Bounds,
    pub task: Bounds,
    pub go_there: Bounds,
    pub skip: Bounds,
    pub close: Bounds,
    pub portrait: Bounds,
}

impl ObjectiveLayout {
    pub(super) fn new(width: f32, height: f32) -> Self {
        let area = |values| Bounds::percent(width, height, values);
        // Capture #23 : panneau 30,3–93,8 % x, 20,5–59,6 % y ; bandeau blanc
        // ~32,5–82,2 % x, 28,1–41,1 % y ; Go There ~32,8–59,9 % x, 43,2–52,1 % y ;
        // Skip ~74,5–91,7 % x, 42,3–51,4 % y (R14 §8, confiance moyenne/élevée).
        let panel = area([30.3, 20.5, 63.5, 39.1]);
        let title = relative(panel, 0.05, 0.03, 0.82, 0.15);
        let band = relative(panel, 0.035, 0.19, 0.78, 0.33);
        let icon = relative(band, 0.02, 0.18, 0.14, 0.64);
        let counter = relative(band, 0.18, 0.08, 0.60, 0.30);
        let task = relative(band, 0.18, 0.42, 0.60, 0.48);
        let go_there = relative(panel, 0.04, 0.57, 0.43, 0.24);
        let skip = relative(panel, 0.70, 0.56, 0.26, 0.24);
        let close = ui_reborn::corner(panel);
        let portrait = area([8.6, 20.5, 25.6, 68.5]);
        Self {
            panel,
            title,
            band,
            icon,
            counter,
            task,
            go_there,
            skip,
            close,
            portrait,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct DestinationLayout {
    pub panel: Bounds,
    pub message: Bounds,
    pub not_now: Bounds,
    pub yes: Bounds,
}

impl DestinationLayout {
    pub(super) fn new(width: f32, height: f32) -> Self {
        let area = |values| Bounds::percent(width, height, values);
        // Capture #24 : panneau 23,9–77,3 % x, 22,2–55,1 % y ; Not Now
        // ~27,4–48,8 %, Yes ~50,9–74,2 % (R14 §8).
        let panel = area([23.9, 22.2, 53.4, 32.9]);
        let message = relative(panel, 0.07, 0.10, 0.86, 0.36);
        let not_now = relative(panel, 0.12, 0.62, 0.34, 0.26);
        let yes = relative(panel, 0.54, 0.62, 0.34, 0.26);
        Self {
            panel,
            message,
            not_now,
            yes,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct CompleteLayout {
    pub panel: Bounds,
    pub title: Bounds,
    pub end: Bounds,
    pub reward_label: Bounds,
    pub rewards: Bounds,
    pub action: Bounds,
    pub close: Bounds,
}

impl CompleteLayout {
    pub(super) fn new(width: f32, height: f32) -> Self {
        let area = |values| Bounds::percent(width, height, values);
        // Modale de complétion : décision de design R14 (x 25–75 %, y 22–70 %).
        let panel = area([26.0, 20.0, 48.0, 46.0]);
        let title = relative(panel, 0.06, 0.04, 0.80, 0.16);
        let end = relative(panel, 0.07, 0.22, 0.86, 0.28);
        let reward_label = relative(panel, 0.07, 0.52, 0.60, 0.09);
        let rewards = relative(panel, 0.07, 0.61, 0.86, 0.10);
        let action = relative(panel, 0.32, 0.76, 0.36, 0.19);
        let close = ui_reborn::corner(panel);
        Self {
            panel,
            title,
            end,
            reward_label,
            rewards,
            action,
            close,
        }
    }
}

// =====================================================================
// Dessin
// =====================================================================

fn hovered_state(ui: &Ui<'_, '_>, bounds: Bounds) -> ButtonState {
    let pixel = ui.pixel_rect(bounds.rect());
    let mouse: [f32; 2] = mouse_position().into();
    let hovered = pixel.contains(mouse.into());
    ButtonState {
        hovered,
        pressed: hovered && is_mouse_button_down(MouseButton::Left),
        focused: false,
    }
}

fn text_in(
    ui: &Ui<'_, '_>,
    bounds: Bounds,
    text: &str,
    preferred: f32,
    color: Color,
    align: Align,
    fx: Effect,
) {
    if text.is_empty() || bounds.w <= 0.0 {
        return;
    }
    let available = (bounds.w - 4.0).max(1.0);
    let scale = hud_label_scale(ui.font.line_width(text), available, preferred);
    let text = fit_text(text, available, scale, &|s| ui.font.line_width(s).max(1.0));
    let x = match align {
        Align::Left => bounds.x + 2.0,
        Align::Right => bounds.x + bounds.w - 2.0,
        Align::Center => bounds.x + bounds.w * 0.5,
    };
    ui.text(
        &text,
        x,
        bounds.y + bounds.h * 0.72,
        scale,
        color,
        align,
        fx,
    );
}

fn draw_focus(ui: &Ui<'_, '_>, bounds: Bounds, fx: Effect) {
    let pixel = ui.pixel_rect(bounds.rect());
    draw_rectangle_lines(
        pixel.x - 2.0,
        pixel.y - 2.0,
        pixel.w + 4.0,
        pixel.h + 4.0,
        2.5,
        with_alpha(rgba(255, 214, 90, 255), fx.alpha),
    );
}

fn draw_button(ui: &Ui<'_, '_>, bounds: Bounds, label: Option<&str>, primary: bool, fx: Effect) {
    let a = fx.alpha;
    let state = hovered_state(ui, bounds);
    ui_reborn::action(ui, bounds, primary, true, state, a);
    if let Some(label) = label {
        text_in(
            ui,
            bounds,
            label,
            0.6,
            with_alpha(WHITE, a),
            Align::Center,
            fx,
        );
    }
}

fn draw_status_icon(ui: &Ui<'_, '_>, bounds: Bounds, state: IconState, fx: Effect) {
    let pixel = ui.pixel_rect(bounds.rect());
    let cx = pixel.x + pixel.w * 0.5;
    let cy = pixel.y + pixel.h * 0.5;
    let r = (pixel.w.min(pixel.h) * 0.45).max(2.0);
    let a = fx.alpha;
    match state {
        IconState::Done => {
            draw_circle(cx, cy, r, with_alpha(rgba(46, 140, 0, 255), a));
            draw_circle_lines(cx, cy, r, 1.5, with_alpha(WHITE, a));
            draw_line(
                cx - r * 0.45,
                cy,
                cx - r * 0.1,
                cy + r * 0.35,
                2.2,
                with_alpha(WHITE, a),
            );
            draw_line(
                cx - r * 0.1,
                cy + r * 0.35,
                cx + r * 0.5,
                cy - r * 0.4,
                2.2,
                with_alpha(WHITE, a),
            );
        }
        IconState::Active => {
            draw_circle(cx, cy, r, with_alpha(rgba(255, 196, 48, 255), a));
            draw_circle_lines(cx, cy, r, 1.5, with_alpha(WHITE, a));
            draw_triangle(
                vec2(cx - r * 0.25, cy - r * 0.45),
                vec2(cx + r * 0.45, cy),
                vec2(cx - r * 0.25, cy + r * 0.45),
                with_alpha(WHITE, a),
            );
        }
        IconState::Available => {
            draw_circle_lines(cx, cy, r, 1.8, with_alpha(WHITE, a));
        }
        IconState::Locked => {
            let c = with_alpha(WHITE, a);
            let thickness = (pixel.w * 0.09).max(1.4);
            draw_rectangle_lines(cx - r * 0.45, cy - r * 0.85, r * 0.9, r * 0.8, thickness, c);
            draw_rectangle(cx - r * 0.65, cy - r * 0.15, r * 1.3, r * 1.05, c);
        }
    }
}

/// Illustration de personnage neutre (aucun asset de personnage mappé par
/// quête : forme vectorielle muette, sans texte).
fn draw_character(ui: &Ui<'_, '_>, bounds: Bounds, fx: Effect) {
    let pixel = ui.pixel_rect(bounds.rect());
    let a = fx.alpha;
    let cx = pixel.x + pixel.w * 0.5;
    let body_cy = pixel.y + pixel.h * 0.68;
    draw_ellipse(
        cx,
        body_cy,
        pixel.w * 0.34,
        pixel.h * 0.26,
        0.0,
        with_alpha(rgba(196, 132, 72, 235), a),
    );
    draw_ellipse_lines(
        cx,
        body_cy,
        pixel.w * 0.34,
        pixel.h * 0.26,
        0.0,
        2.0,
        with_alpha(WHITE, a * 0.8),
    );
    let head_cy = pixel.y + pixel.h * 0.34;
    draw_circle(
        cx,
        head_cy,
        pixel.w * 0.22,
        with_alpha(rgba(214, 150, 88, 235), a),
    );
    draw_circle_lines(cx, head_cy, pixel.w * 0.22, 2.0, with_alpha(WHITE, a * 0.8));
    draw_circle(
        cx - pixel.w * 0.07,
        head_cy - pixel.h * 0.02,
        pixel.w * 0.025,
        with_alpha(rgba(40, 30, 24, 235), a),
    );
    draw_circle(
        cx + pixel.w * 0.07,
        head_cy - pixel.h * 0.02,
        pixel.w * 0.025,
        with_alpha(rgba(40, 30, 24, 235), a),
    );
}

/// Icône générique de tâche (cristal stylisé, sans texte).
fn draw_task_icon(ui: &Ui<'_, '_>, bounds: Bounds, fx: Effect) {
    let pixel = ui.pixel_rect(bounds.rect());
    let cx = pixel.x + pixel.w * 0.5;
    let cy = pixel.y + pixel.h * 0.5;
    let r = pixel.w.min(pixel.h) * 0.42;
    draw_poly(
        cx,
        cy,
        6,
        r,
        0.0,
        with_alpha(rgba(200, 44, 44, 255), fx.alpha),
    );
    draw_poly_lines(cx, cy, 6, r, 0.0, 1.5, with_alpha(WHITE, fx.alpha));
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_goals(
    hits: &mut Rows,
    ui: &Ui<'_, '_>,
    sess: &Session,
    selected: usize,
    keyboard_focus: bool,
    fx: Effect,
    debug: bool,
) {
    let layout = GoalsLayout::new(ui.w, ui.h);
    let a = fx.alpha;
    let white = with_alpha(WHITE, a);
    let dark = with_alpha(dark_text(), a);
    let gold = with_alpha(rgba(255, 214, 90, 255), a);
    let ql = sess.simulation().quests();
    let level = sess.simulation().game().level;

    draw_panel(
        ui,
        layout.panel,
        with_alpha(green_panel(), a),
        with_alpha(WHITE, a * 0.9),
    );
    draw_panel(
        ui,
        layout.header,
        with_alpha(green_dark(), a),
        with_alpha(WHITE, a * 0.8),
    );
    if let Some(title) = ui_reborn::localized(ui.lang, "MessageHUD_Quest") {
        text_in(ui, layout.title, &title, 1.0, white, Align::Center, fx);
    }

    let count = ql.defs.len();
    let start = if count == 0 {
        0
    } else {
        selected
            .saturating_sub(LIST_ROWS / 2)
            .min(count.saturating_sub(LIST_ROWS))
    };
    for (row_index, row) in layout.rows.iter().enumerate() {
        let i = start + row_index;
        let Some(def) = ql.defs.get(i) else {
            break;
        };
        let row = *row;
        let is_selected = i == selected;
        let icon_state = quest_status(ql, def, level);
        let hover = hovered_state(ui, row);
        let fill = if is_selected {
            with_alpha(white_card(), a)
        } else if hover.hovered {
            with_alpha(rgba(103, 202, 30, 255), a)
        } else {
            with_alpha(green_dark(), a * 0.55)
        };
        ui.rectangle(row.rect(), fill);
        if is_selected {
            ui.outline(row.rect(), 1.5, gold);
        }
        if keyboard_focus && is_selected {
            draw_focus(ui, row, fx);
        }
        hits.add(row.rect(), Selection::Row(i));
        let side = row.h * 0.64;
        let icon = Bounds {
            x: row.x + row.h * 0.18,
            y: row.y + (row.h - side) * 0.5,
            w: side,
            h: side,
        };
        draw_status_icon(ui, icon, icon_state, fx);
        let title = title_for(ql, ui.lang, &def.name).unwrap_or_default();
        let text_x = icon.x + icon.w + row.h * 0.15;
        let text_area = Bounds {
            x: text_x,
            y: row.y,
            w: (row.x + row.w - text_x - row.h * 0.1).max(0.0),
            h: row.h,
        };
        text_in(
            ui,
            text_area,
            &title,
            0.55,
            if is_selected { dark } else { white },
            Align::Left,
            fx,
        );
    }

    if let Some(def) = ql.defs.get(selected) {
        if let Some(title) = title_for(ql, ui.lang, &def.name) {
            text_in(ui, layout.detail_title, &title, 0.85, gold, Align::Left, fx);
        }
        if let Some(intro) = loc_text(ui.lang, &def.loc_intro) {
            ui.paragraph(layout.detail_intro, &intro, 0.5, white, Align::Left, fx);
        }
        let tasks = task_views(ql, def, ui.lang);
        for (idx, task) in tasks.iter().take(DETAIL_TASKS).enumerate() {
            let area = layout.detail_tasks[idx];
            let side = area.h * 0.76;
            let icon = Bounds {
                x: area.x,
                y: area.y + (area.h - side) * 0.5,
                w: side,
                h: side,
            };
            draw_status_icon(
                ui,
                icon,
                if task.done {
                    IconState::Done
                } else {
                    IconState::Available
                },
                fx,
            );
            let line = match &task.counter {
                Some(counter) => format!("{}  ({})", task.text, counter),
                None => task.text.clone(),
            };
            let text_x = icon.x + icon.w + area.h * 0.15;
            let text_area = Bounds {
                x: text_x,
                y: area.y,
                w: (area.x + area.w - text_x).max(0.0),
                h: area.h,
            };
            text_in(
                ui,
                text_area,
                &line,
                0.52,
                if task.done { gold } else { white },
                Align::Left,
                fx,
            );
        }
        if let Some(label) = ui_reborn::localized(ui.lang, "Quest_Reward") {
            text_in(
                ui,
                layout.detail_reward_label,
                &label,
                0.55,
                gold,
                Align::Left,
                fx,
            );
        }
        let rewards = reward_entries(ui.lang, def);
        if !rewards.is_empty() {
            let line = rewards
                .iter()
                .map(|entry| format!("{} {}", entry.label, entry.value))
                .collect::<Vec<_>>()
                .join("   ");
            text_in(
                ui,
                layout.detail_rewards,
                &line,
                0.55,
                white,
                Align::Left,
                fx,
            );
        }
        let prereqs = prereq_rows(
            ui.lang,
            def,
            level,
            &|name| quest_completed(ql, name),
            &|name| title_for(ql, ui.lang, name),
        );
        for (idx, prereq) in prereqs.iter().take(DETAIL_PREREQS).enumerate() {
            let area = layout.detail_prereqs[idx];
            let side = area.h * 0.8;
            let icon = Bounds {
                x: area.x,
                y: area.y + (area.h - side) * 0.5,
                w: side,
                h: side,
            };
            draw_status_icon(
                ui,
                icon,
                if prereq.ok {
                    IconState::Done
                } else {
                    IconState::Locked
                },
                fx,
            );
            let text_x = icon.x + icon.w + area.h * 0.15;
            let text_area = Bounds {
                x: text_x,
                y: area.y,
                w: (area.x + area.w - text_x).max(0.0),
                h: area.h,
            };
            text_in(
                ui,
                text_area,
                &prereq.text,
                0.45,
                if prereq.ok { white } else { gold },
                Align::Left,
                fx,
            );
        }
        match primary_action(ql, def, level) {
            QuestAction::Accept => {
                let label = ui_reborn::localized(ui.lang, "Quest_AcceptBTN");
                draw_button(ui, layout.accept, label.as_deref(), true, fx);
                if keyboard_focus {
                    draw_focus(ui, layout.accept, fx);
                }
                hits.add(layout.accept.rect(), Selection::QuestAccept);
            }
            QuestAction::Guide => {
                let label = ui_reborn::localized(ui.lang, "Quest_GoToBTN");
                draw_button(ui, layout.accept, label.as_deref(), true, fx);
                if keyboard_focus {
                    draw_focus(ui, layout.accept, fx);
                }
                hits.add(layout.accept.rect(), Selection::QuestGuide);
            }
            QuestAction::Disabled => {}
        }
    }

    hits.add(layout.close.rect(), Selection::Close);
    draw_close(ui, layout.close, fx);

    if debug {
        let line = format!("[C14] goals sel={} rows={}", selected, count);
        text_in(
            ui,
            Bounds {
                x: layout.title.x,
                y: layout.title.y + layout.title.h,
                w: layout.title.w,
                h: 12.0,
            },
            &line,
            0.35,
            with_alpha(WHITE, a),
            Align::Left,
            fx,
        );
    }
}

pub(super) fn draw_flow(
    hits: &mut Rows,
    ui: &Ui<'_, '_>,
    sess: &Session,
    flow: &QuestFlow,
    fx: Effect,
    debug: bool,
) {
    let ql = sess.simulation().quests();
    let a = fx.alpha;
    let white = with_alpha(WHITE, a);
    let gold = with_alpha(rgba(255, 214, 90, 255), a);

    match flow {
        QuestFlow::Intro { quest, .. } => {
            let layout = IntroLayout::new(ui.w, ui.h);
            draw_character(ui, layout.portrait, fx);
            draw_panel(
                ui,
                layout.panel,
                with_alpha(green_panel(), a),
                with_alpha(WHITE, a * 0.9),
            );

            if let Some(def) = ql.def(quest) {
                if let Some(title) = title_for(ql, ui.lang, quest) {
                    text_in(ui, layout.title, &title, 1.0, white, Align::Center, fx);
                }
                if let Some(intro) = loc_text(ui.lang, &def.loc_intro) {
                    ui.paragraph(layout.intro, &intro, 0.58, white, Align::Center, fx);
                }
            }
            let label = ui_reborn::localized(ui.lang, "Quest_AcceptBTN");
            draw_button(ui, layout.action, label.as_deref(), true, fx);
            hits.add(layout.action.rect(), Selection::QuestNext);
            hits.add(layout.close.rect(), Selection::QuestClose);
            draw_close(ui, layout.close, fx);
        }
        QuestFlow::Objective { quest, .. } => {
            let layout = ObjectiveLayout::new(ui.w, ui.h);
            draw_character(ui, layout.portrait, fx);
            draw_panel(
                ui,
                layout.panel,
                with_alpha(green_panel(), a),
                with_alpha(WHITE, a * 0.9),
            );

            if let Some(def) = ql.def(quest) {
                if let Some(title) = title_for(ql, ui.lang, quest) {
                    text_in(ui, layout.title, &title, 0.82, white, Align::Center, fx);
                }
                draw_panel(
                    ui,
                    layout.band,
                    with_alpha(white_card(), a),
                    with_alpha(green_dark(), a * 0.5),
                );
                draw_task_icon(ui, layout.icon, fx);
                if let Some((step, total, task)) = current_task(ql, def, ui.lang) {
                    let counter = format!("{step} / {total}");
                    text_in(
                        ui,
                        layout.counter,
                        &counter,
                        0.62,
                        with_alpha(dark_text(), a),
                        Align::Center,
                        fx,
                    );
                    text_in(
                        ui,
                        layout.task,
                        &task.text,
                        0.52,
                        with_alpha(dark_text(), a),
                        Align::Center,
                        fx,
                    );
                }
                if let Some(label) = ui_reborn::localized(ui.lang, "Quest_GoToBTN") {
                    draw_button(ui, layout.go_there, Some(&label), false, fx);
                    hits.add(layout.go_there.rect(), Selection::QuestGo);
                }
                if let Some(label) = skip_label(ui.lang, SKIP_PRICE) {
                    draw_button(ui, layout.skip, Some(&label), true, fx);
                    hits.add(layout.skip.rect(), Selection::QuestSkip);
                }
                hits.add(layout.close.rect(), Selection::QuestClose);
                draw_close(ui, layout.close, fx);
            }
        }
        QuestFlow::Destination { dest, .. } => {
            let layout = DestinationLayout::new(ui.w, ui.h);
            draw_panel(
                ui,
                layout.panel,
                with_alpha(green_panel(), a),
                with_alpha(WHITE, a * 0.9),
            );
            if let Some(message) = destination_message(ui.lang, *dest) {
                text_in(ui, layout.message, &message, 0.72, white, Align::Center, fx);
            }
            if let Some(label) = ui_reborn::localized(ui.lang, "MessageCashConfirmCancel") {
                draw_button(ui, layout.not_now, Some(&label), false, fx);
            }
            hits.add(layout.not_now.rect(), Selection::QuestConfirmNo);
            if let Some(label) = ui_reborn::localized(ui.lang, "MessageCashConfirmYes") {
                draw_button(ui, layout.yes, Some(&label), true, fx);
            }
            hits.add(layout.yes.rect(), Selection::QuestConfirmYes);
        }
        QuestFlow::Complete { quest } => {
            let layout = CompleteLayout::new(ui.w, ui.h);
            draw_panel(
                ui,
                layout.panel,
                with_alpha(green_panel(), a),
                with_alpha(WHITE, a * 0.9),
            );
            if let Some(def) = ql.def(quest) {
                if let Some(title) = title_for(ql, ui.lang, quest) {
                    text_in(ui, layout.title, &title, 0.9, gold, Align::Center, fx);
                }
                if let Some(end) = loc_text(ui.lang, &def.loc_end) {
                    text_in(ui, layout.end, &end, 0.55, white, Align::Center, fx);
                }
                if let Some(label) = ui_reborn::localized(ui.lang, "Quest_Reward") {
                    text_in(ui, layout.reward_label, &label, 0.5, gold, Align::Left, fx);
                }
                let rewards = reward_entries(ui.lang, def);
                if !rewards.is_empty() {
                    let line = rewards
                        .iter()
                        .map(|entry| format!("{} {}", entry.label, entry.value))
                        .collect::<Vec<_>>()
                        .join("   ");
                    text_in(ui, layout.rewards, &line, 0.55, white, Align::Left, fx);
                }
            }
            if let Some(label) = ui_reborn::localized(ui.lang, "MainOKLabel") {
                draw_button(ui, layout.action, Some(&label), true, fx);
            }
            hits.add(layout.action.rect(), Selection::QuestNext);
            hits.add(layout.close.rect(), Selection::QuestClose);
            draw_close(ui, layout.close, fx);
        }
    }

    if debug {
        let name = match flow {
            QuestFlow::Intro { .. } => "intro",
            QuestFlow::Objective { .. } => "objective",
            QuestFlow::Destination { .. } => "destination",
            QuestFlow::Complete { .. } => "complete",
        };
        text_in(
            ui,
            Bounds {
                x: ui.w * 0.30,
                y: ui.h * 0.04,
                w: ui.w * 0.40,
                h: 14.0,
            },
            &format!("[C14] flow={name}"),
            0.4,
            white,
            Align::Center,
            fx,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn within(bounds: Bounds, width: f32, height: f32) {
        assert!(bounds.x >= 0.0 && bounds.y >= 0.0, "{bounds:?}");
        assert!(bounds.x + bounds.w <= width + 0.01, "{bounds:?}");
        assert!(bounds.y + bounds.h <= height + 0.01, "{bounds:?}");
        assert!(bounds.w > 0.0 && bounds.h > 0.0, "{bounds:?}");
    }

    fn inside(inner: Bounds, outer: Bounds) {
        assert!(
            inner.x >= outer.x - 0.01
                && inner.y >= outer.y - 0.01
                && inner.x + inner.w <= outer.x + outer.w + 0.01
                && inner.y + inner.h <= outer.y + outer.h + 0.01,
            "{inner:?} not in {outer:?}"
        );
    }

    fn put_str(data: &mut Vec<u8>, value: &str) {
        data.extend_from_slice(&(value.len() as u16).to_le_bytes());
        data.extend_from_slice(value.as_bytes());
    }

    fn quest_table(tasks: &[&str]) -> Vec<u8> {
        let mut d = Vec::new();
        d.extend_from_slice(&1u32.to_le_bytes());
        put_str(&mut d, "Test1");
        d.extend_from_slice(&39u32.to_le_bytes());
        d.extend_from_slice(&0u32.to_le_bytes());
        d.extend_from_slice(&0u16.to_le_bytes()); // prereqs
        d.extend_from_slice(&(tasks.len() as u16).to_le_bytes());
        for task in tasks {
            put_str(&mut d, task);
        }
        d.extend_from_slice(&1000u32.to_le_bytes()); // reward_a (coins)
        d.extend_from_slice(&7u32.to_le_bytes()); // reward_b (acorns)
        d.extend_from_slice(&70u32.to_le_bytes()); // reward_c (XP)
        put_str(&mut d, "deco_sign");
        put_str(&mut d, "Quest_Intro_Test1");
        d.extend_from_slice(&0u32.to_le_bytes());
        put_str(&mut d, "Quest_Title_Test1");
        put_str(&mut d, "Quest_Hint_Test1");
        put_str(&mut d, "Quest_End_Test1");
        d.extend_from_slice(&23306u32.to_le_bytes());
        put_str(&mut d, "0_Always");
        for _ in 0..4 {
            d.extend_from_slice(&0u32.to_le_bytes());
        }
        d.extend_from_slice(&0u16.to_le_bytes()); // extra_u16
        d.extend_from_slice(&0u32.to_le_bytes());
        d.extend_from_slice(&0u32.to_le_bytes());
        d
    }

    fn task_table(tasks: &[(&str, u16, u32)]) -> Vec<u8> {
        let mut d = Vec::new();
        d.extend_from_slice(&(tasks.len() as u32).to_le_bytes());
        for (name, kind, e) in tasks {
            put_str(&mut d, name);
            d.extend_from_slice(&78u32.to_le_bytes());
            d.extend_from_slice(&kind.to_le_bytes());
            d.extend_from_slice(&2u16.to_le_bytes());
            d.extend_from_slice(&0u16.to_le_bytes());
            d.extend_from_slice(&e.to_le_bytes());
            put_str(&mut d, &format!("Quest_Task_{name}"));
            d.extend_from_slice(&2u16.to_le_bytes());
            d.extend_from_slice(&0u32.to_le_bytes());
            put_str(&mut d, "");
            put_str(&mut d, "deco_sign");
            d.extend_from_slice(&0u32.to_le_bytes());
        }
        d
    }

    fn sample_def() -> QuestDef {
        QuestDef {
            name: "Test1".into(),
            a: 0,
            b: 0,
            prereqs: vec![],
            tasks: vec!["Test1_Task1".into(), "Test1_Task2".into()],
            reward_a: 1000,
            reward_b: 7,
            reward_c: 70,
            entity: "deco_sign".into(),
            loc_intro: "Quest_Intro_Test1".into(),
            intro_flag: 0,
            loc_title: "Quest_Title_Test1".into(),
            loc_hint: String::new(),
            loc_end: "Quest_End_Test1".into(),
            quest_id: 0,
            condition: String::new(),
            flags: [0; 4],
            extra_u16: vec![],
            tail: [0; 2],
        }
    }

    fn sample_lang() -> HashMap<String, String> {
        HashMap::from([
            ("Quest_Title_Test1".into(), "Titre quete".into()),
            ("Quest_Intro_Test1".into(), "Intro quete".into()),
            ("Quest_End_Test1".into(), "Fin quete".into()),
            ("Quest_Task_Test1_Task1".into(), "Tache une".into()),
            ("Quest_Task_Test1_Task2".into(), "Tache deux".into()),
            ("Quest_Reward".into(), "RECOMPENSES".into()),
            ("Quest_AcceptBTN".into(), "Let's Go!".into()),
            ("Quest_GoToBTN".into(), "Go There!".into()),
            ("Quest_SkipBTN".into(), r"Skip for %i\[29]".into()),
            ("MainHelp_Resources_Coins_Title".into(), "Coins".into()),
            ("MainHelp_Resources_Cash_Title".into(), "Acorns".into()),
            ("MainHelp_Resources_Xp_Title".into(), "XP".into()),
            ("MarketItemUnlockLevel".into(), "Level %i".into()),
            ("MessageHUD_Quest".into(), "GOALS".into()),
            (
                "MessageToIceWorld".into(),
                "Would you like to go to Ice World?".into(),
            ),
            (
                "MessageToDinoWorld".into(),
                "Would you like to go to Dino World?".into(),
            ),
            ("MessageCashConfirmCancel".into(), "Not Now".into()),
            ("MessageCashConfirmYes".into(), "Yes".into()),
            ("MainOKLabel".into(), "OK".into()),
            ("MessageQuestionMark".into(), "?".into()),
        ])
    }

    #[test]
    fn goals_layout_fits_reference_and_window_sizes() {
        for (width, height) in [(938.0, 522.0), (1280.0, 720.0), (2560.0, 1080.0)] {
            let layout = GoalsLayout::new(width, height);
            for bounds in [
                layout.panel,
                layout.header,
                layout.title,
                layout.list,
                layout.detail,
                layout.detail_title,
                layout.detail_intro,
                layout.detail_reward_label,
                layout.detail_rewards,
                layout.accept,
                layout.close,
            ] {
                within(bounds, width, height);
            }
            inside(layout.header, layout.panel);
            inside(layout.title, layout.header);
            inside(layout.list, layout.panel);
            inside(layout.detail, layout.panel);
            inside(layout.close, layout.panel);
            assert!(layout.close.w >= ui_reborn::TARGET);
            assert!(!layout.list.overlaps(layout.detail));
            assert!(!layout.close.overlaps(layout.title));
            for i in 0..LIST_ROWS {
                inside(layout.rows[i], layout.list);
                assert!(layout.rows[i].h >= ui_reborn::TARGET);
                if i + 1 < LIST_ROWS {
                    assert!(!layout.rows[i].overlaps(layout.rows[i + 1]));
                }
            }
            for bounds in layout
                .detail_tasks
                .iter()
                .chain(layout.detail_prereqs.iter())
            {
                inside(*bounds, layout.detail);
            }
            inside(layout.accept, layout.detail);
            assert!(!layout.accept.overlaps(layout.detail_tasks[2]));
            assert!(!layout.accept.overlaps(layout.detail_prereqs[3]));
        }
    }

    #[test]
    fn flow_layouts_fit_reference_and_window_sizes() {
        for (width, height) in [(938.0, 522.0), (1280.0, 720.0), (2560.0, 1080.0)] {
            let intro = IntroLayout::new(width, height);
            for bounds in [
                intro.panel,
                intro.title,
                intro.intro,
                intro.action,
                intro.close,
                intro.portrait,
            ] {
                within(bounds, width, height);
            }
            for bounds in [intro.title, intro.intro, intro.action, intro.close] {
                inside(bounds, intro.panel);
            }
            assert!(!intro.action.overlaps(intro.intro));
            assert!(!intro.close.overlaps(intro.title));

            let objective = ObjectiveLayout::new(width, height);
            for bounds in [
                objective.panel,
                objective.title,
                objective.band,
                objective.icon,
                objective.counter,
                objective.task,
                objective.go_there,
                objective.skip,
                objective.close,
                objective.portrait,
            ] {
                within(bounds, width, height);
            }
            for bounds in [
                objective.title,
                objective.band,
                objective.go_there,
                objective.skip,
                objective.close,
            ] {
                inside(bounds, objective.panel);
            }
            for bounds in [objective.icon, objective.counter, objective.task] {
                inside(bounds, objective.band);
            }
            assert!(!objective.icon.overlaps(objective.counter));
            assert!(!objective.counter.overlaps(objective.task));
            assert!(!objective.go_there.overlaps(objective.skip));
            assert!(!objective.close.overlaps(objective.title));
            assert!(objective.go_there.y >= objective.band.y + objective.band.h - 0.01);

            let dest = DestinationLayout::new(width, height);
            for bounds in [dest.panel, dest.message, dest.not_now, dest.yes] {
                within(bounds, width, height);
                inside(bounds, dest.panel);
            }
            assert!(!dest.not_now.overlaps(dest.yes));
            assert!(!dest.message.overlaps(dest.not_now));

            let complete = CompleteLayout::new(width, height);
            for bounds in [
                complete.panel,
                complete.title,
                complete.end,
                complete.reward_label,
                complete.rewards,
                complete.action,
                complete.close,
            ] {
                within(bounds, width, height);
                inside(bounds, complete.panel);
            }
            assert!(!complete.action.overlaps(complete.rewards));
            assert!(!complete.close.overlaps(complete.title));
        }
    }

    #[test]
    fn tasks_rewards_and_prereqs_are_localized_without_hardcoded_text() {
        let lang = sample_lang();
        let ql = QuestLog::from_data(
            &quest_table(&["Test1_Task1", "Test1_Task2"]),
            &task_table(&[("Test1_Task1", 19, 400), ("Test1_Task2", 2, 0)]),
        )
        .unwrap()
        .with_statuses(vec![]);
        let def = ql.def("Test1").unwrap();
        let views = task_views(&ql, def, &lang);
        assert_eq!(views.len(), 2);
        assert_eq!(views[0].text, "Tache une");
        assert_eq!(views[0].counter.as_deref(), Some("0 / 400"));
        assert!(views[1].counter.is_none());
        // Une clé de tâche absente est masquée, jamais remplacée par son id.
        let mut partial = lang.clone();
        partial.remove("Quest_Task_Test1_Task2");
        let views = task_views(&ql, def, &partial);
        assert_eq!(views.len(), 1);
        assert!(!views.iter().any(|v| v.text.contains("Test1_Task")));

        let rewards = reward_entries(&lang, def);
        let rewards_line: Vec<String> = rewards
            .iter()
            .map(|r| format!("{} {}", r.label, r.value))
            .collect();
        assert_eq!(
            rewards_line,
            vec![
                "Coins 1,000".to_string(),
                "Acorns 7".to_string(),
                "XP 70".to_string()
            ]
        );

        let mut gated = sample_def();
        gated.prereqs = vec![
            reborn_formats::quests::Prereq {
                mode: 2,
                value: "5".into(),
                extra: 0,
                quest: String::new(),
            },
            reborn_formats::quests::Prereq {
                mode: 1,
                value: String::new(),
                extra: 0,
                quest: "Test1".into(),
            },
            reborn_formats::quests::Prereq {
                mode: 4,
                value: "?".into(),
                extra: 0,
                quest: String::new(),
            },
        ];
        let rows = prereq_rows(&lang, &gated, 4, &|name| name == "Test1", &|name| {
            title_for(&ql, &lang, name)
        });
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].text, "Level 5");
        assert!(!rows[0].ok);
        assert_eq!(rows[1].text, "Titre quete");
        assert!(rows[1].ok);
        assert_eq!(
            lock_reason(&lang, &ql, &gated, 4, &|name| name == "Test1").as_deref(),
            Some("Level 5")
        );
    }

    #[test]
    fn skip_is_hidden_until_price_is_decoded() {
        let lang = sample_lang();
        assert!(skip_label(&lang, None).is_none());
        assert!(skip_label(&lang, SKIP_PRICE).is_none());
        let label = skip_label(&lang, Some(3)).unwrap();
        assert!(label.contains('3'));
        assert!(!label.contains("%i"));
        assert!(!label.contains("\\["));
    }

    #[test]
    fn primary_action_and_status_follow_quest_state() {
        let lang = sample_lang();
        let ql = QuestLog::from_data(
            &quest_table(&["Test1_Task1", "Test1_Task2"]),
            &task_table(&[("Test1_Task1", 2, 0), ("Test1_Task2", 2, 0)]),
        )
        .unwrap()
        .with_statuses(vec![]);
        let def = ql.def("Test1").unwrap();
        // Quête active par défaut (aucun statut) : action = guider.
        assert_eq!(primary_action(&ql, def, 1), QuestAction::Guide);
        assert_eq!(quest_status(&ql, def, 1), IconState::Active);
        // Une autre quête active laisse celle-ci disponible (accepter).
        let other = QuestLog::from_data(
            &quest_table(&["Test1_Task1", "Test1_Task2"]),
            &task_table(&[("Test1_Task1", 2, 0), ("Test1_Task2", 2, 0)]),
        )
        .unwrap()
        .with_statuses(vec![reborn_formats::save::QuestStatus::new(
            "Autre", 1, 0, 0,
        )]);
        assert_eq!(primary_action(&other, def, 1), QuestAction::Accept);
        assert_eq!(quest_status(&other, def, 1), IconState::Available);
        // Niveau insuffisant : verrouillée, aucune action.
        let mut gated = def.clone();
        gated.prereqs = vec![reborn_formats::quests::Prereq {
            mode: 2,
            value: "5".into(),
            extra: 0,
            quest: String::new(),
        }];
        assert_eq!(primary_action(&other, &gated, 4), QuestAction::Disabled);
        assert_eq!(quest_status(&other, &gated, 4), IconState::Locked);
        assert_eq!(primary_action(&other, &gated, 5), QuestAction::Accept);
        // Une quête déjà active reste guidable (aucun blocage rétroactif).
        assert_eq!(primary_action(&ql, &gated, 4), QuestAction::Guide);
        assert_eq!(quest_status(&ql, &gated, 4), IconState::Active);
        // La tâche courante suit l'état des tâches.
        let mut with_done = QuestLog::from_data(
            &quest_table(&["Test1_Task1", "Test1_Task2"]),
            &task_table(&[("Test1_Task1", 2, 0), ("Test1_Task2", 2, 0)]),
        )
        .unwrap()
        .with_statuses(vec![]);
        with_done
            .done_tasks
            .insert("Test1".into(), vec!["Test1_Task1".into()]);
        let (step, total, task) = current_task(&with_done, def, &lang).unwrap();
        assert_eq!((step, total), (2, 2));
        assert_eq!(task.text, "Tache deux");
    }

    #[test]
    fn destination_and_flow_transitions_are_explicit() {
        let lang = sample_lang();
        let ql = QuestLog::from_data(
            &quest_table(&["Test1_Task1"]),
            &task_table(&[("Test1_Task1", 2, 0)]),
        )
        .unwrap()
        .with_statuses(vec![]);
        let def = ql.def("Test1").unwrap();
        assert_eq!(destination_for(&ql, def), Destination::IceWorld);
        assert!(destination_message(&lang, Destination::IceWorld)
            .unwrap()
            .contains("Ice World"));
        assert!(destination_message(&lang, Destination::DinoWorld)
            .unwrap()
            .contains("Dino World"));

        let dino_ql = QuestLog::from_data(
            &quest_table(&["Test1_Task1"]),
            &task_table(&[("Test1_Task1", 34, 0)]),
        )
        .unwrap()
        .with_statuses(vec![]);
        assert_eq!(
            destination_for(&dino_ql, dino_ql.def("Test1").unwrap()),
            Destination::DinoWorld
        );

        let intro = QuestFlow::Intro {
            quest: "Test1".into(),
            dest: Destination::IceWorld,
        };
        let objective = next_flow(&intro, FlowInput::Advance).unwrap();
        assert!(matches!(objective, QuestFlow::Objective { .. }));
        let destination = next_flow(&objective, FlowInput::Advance).unwrap();
        assert!(matches!(destination, QuestFlow::Destination { .. }));
        let back = next_flow(&destination, FlowInput::Cancel).unwrap();
        assert_eq!(back, objective);
        assert!(next_flow(&destination, FlowInput::Confirm).is_none());
        assert!(next_flow(&intro, FlowInput::Close).is_none());
        let complete = QuestFlow::Complete {
            quest: "Test1".into(),
        };
        assert!(next_flow(&complete, FlowInput::Advance).is_none());
        assert_eq!(
            flow_click(&intro, Selection::QuestNext),
            Some(FlowInput::Advance)
        );
        assert_eq!(
            flow_click(&destination, Selection::QuestConfirmNo),
            Some(FlowInput::Cancel)
        );
        assert_eq!(
            flow_click(&destination, Selection::QuestConfirmYes),
            Some(FlowInput::Confirm)
        );
        assert_eq!(flow_click(&objective, Selection::QuestSkip), None);
        let _ = lang;
    }

    fn quest_record(data: &mut Vec<u8>, name: &str, tasks: &[&str]) {
        put_str(data, name);
        data.extend_from_slice(&39u32.to_le_bytes());
        data.extend_from_slice(&0u32.to_le_bytes());
        data.extend_from_slice(&0u16.to_le_bytes()); // prereqs
        data.extend_from_slice(&(tasks.len() as u16).to_le_bytes());
        for task in tasks {
            put_str(data, task);
        }
        data.extend_from_slice(&1000u32.to_le_bytes());
        data.extend_from_slice(&7u32.to_le_bytes());
        data.extend_from_slice(&70u32.to_le_bytes());
        put_str(data, "deco_sign");
        put_str(data, &format!("Quest_Intro_{name}"));
        data.extend_from_slice(&0u32.to_le_bytes());
        put_str(data, &format!("Quest_Title_{name}"));
        put_str(data, &format!("Quest_Hint_{name}"));
        put_str(data, &format!("Quest_End_{name}"));
        data.extend_from_slice(&23306u32.to_le_bytes());
        put_str(data, "0_Always");
        for _ in 0..4 {
            data.extend_from_slice(&0u32.to_le_bytes());
        }
        data.extend_from_slice(&0u16.to_le_bytes());
        data.extend_from_slice(&0u32.to_le_bytes());
        data.extend_from_slice(&0u32.to_le_bytes());
    }

    fn multi_quest_table(quests: &[(&str, &[&str])]) -> Vec<u8> {
        let mut d = Vec::new();
        d.extend_from_slice(&(quests.len() as u32).to_le_bytes());
        for (name, tasks) in quests {
            quest_record(&mut d, name, tasks);
        }
        d
    }

    #[test]
    fn empty_quest_list_is_safe_and_selection_stays_zero() {
        let ql = QuestLog::from_data(&0u32.to_le_bytes(), &0u32.to_le_bytes())
            .unwrap()
            .with_statuses(vec![]);
        assert!(ql.defs.is_empty());
        assert_eq!(active_index(&ql), 0);
        let mut sel = QuestSelection::new();
        sel.open(&ql);
        assert_eq!(sel.selected(), 0);
        sel.select(&ql, 3);
        assert_eq!(sel.selected(), 0);
        sel.leave_for_village();
        sel.open(&ql);
        assert_eq!(sel.selected(), 0);
    }

    #[test]
    fn qst02_return_tracks_last_quest_by_name_after_progress_and_reorder() {
        use reborn_formats::save::QuestStatus;
        let mut log = QuestLog::from_data(
            &multi_quest_table(&[("Test1", &["Test1_Task1"]), ("Test2", &["Test2_Task1"])]),
            &task_table(&[("Test1_Task1", 2, 0), ("Test2_Task1", 2, 0)]),
        )
        .unwrap()
        .with_statuses(vec![QuestStatus::new("Test1", 1, 0, 0)]);
        let mut selection = QuestSelection::new();
        selection.open(&log);
        selection.select(&log, 1);
        selection.leave_for_village();
        log.defs.swap(0, 1);
        log = log.with_statuses(vec![
            QuestStatus::new("Test1", 1, 0, 0),
            QuestStatus::new("Test2", 1, 0, 0),
        ]);
        selection.open(&log);
        let current = &log.defs[selection.selected()];
        assert_eq!(current.name, "Test2");
        assert_eq!(quest_status(&log, current, 1), IconState::Active);
        selection.leave_for_village();
        log.defs[0].name = "Replacement".into();
        log.active = Some("Test1".into());
        selection.open(&log);
        assert_eq!(selection.selected(), 1);
    }

    #[test]
    fn several_started_quests_are_all_active_and_guidable() {
        let mut lang = sample_lang();
        lang.insert("Quest_Title_Test2".into(), "Titre deux".into());
        lang.insert("Quest_Task_Test2_Task1".into(), "Tache trois".into());
        let ql = QuestLog::from_data(
            &multi_quest_table(&[("Test1", &["Test1_Task1"]), ("Test2", &["Test2_Task1"])]),
            &task_table(&[("Test1_Task1", 2, 0), ("Test2_Task1", 2, 0)]),
        )
        .unwrap()
        .with_statuses(vec![
            reborn_formats::save::QuestStatus::new("Test1", 1, 0, 0),
            reborn_formats::save::QuestStatus::new("Test2", 1, 0, 0),
        ]);
        assert_eq!(ql.active.as_deref(), Some("Test1"));
        for name in ["Test1", "Test2"] {
            let def = ql.def(name).unwrap();
            assert_eq!(quest_status(&ql, def, 1), IconState::Active, "{name}");
            assert_eq!(primary_action(&ql, def, 1), QuestAction::Guide, "{name}");
        }
        let test2 = ql.def("Test2").unwrap();
        let views = task_views(&ql, test2, &lang);
        assert_eq!(views.len(), 1);
        assert_eq!(views[0].text, "Tache trois");
        assert!(!views[0].done);
        let mut sel = QuestSelection::new();
        sel.open(&ql);
        assert_eq!(sel.selected(), 0);
        sel.select(&ql, 1);
        sel.open(&ql);
        // Sans retour village, la réouverture revient sur la quête active.
        assert_eq!(sel.selected(), 0);
        sel.select(&ql, 1);
        assert_eq!(sel.selected(), 1);
    }

    #[test]
    fn completed_objective_shows_done_and_disables_action() {
        let lang = sample_lang();
        let mut ql = QuestLog::from_data(
            &quest_table(&["Test1_Task1", "Test1_Task2"]),
            &task_table(&[("Test1_Task1", 2, 0), ("Test1_Task2", 2, 0)]),
        )
        .unwrap()
        .with_statuses(vec![]);
        let def = ql.def("Test1").unwrap().clone();
        assert_eq!(ql.on_placed("deco_sign", 123), Some("Test1".to_string()));
        let views = task_views(&ql, &def, &lang);
        assert_eq!(views.len(), 2);
        assert!(views.iter().all(|v| v.done));
        let (step, total, _) = current_task(&ql, &def, &lang).unwrap();
        assert_eq!((step, total), (2, 2));
        // Une quête terminée (raw[4..8] != 0) est Done et sans action.
        assert_eq!(quest_status(&ql, &def, 99), IconState::Done);
        assert_eq!(primary_action(&ql, &def, 99), QuestAction::Disabled);
        // Objectif seul terminé : le suivi passe à la tâche suivante.
        let mut partial = QuestLog::from_data(
            &quest_table(&["Test1_Task1", "Test1_Task2"]),
            &task_table(&[("Test1_Task1", 2, 0), ("Test1_Task2", 2, 0)]),
        )
        .unwrap()
        .with_statuses(vec![]);
        partial
            .done_tasks
            .insert("Test1".into(), vec!["Test1_Task1".into()]);
        let partial_def = partial.def("Test1").unwrap().clone();
        let views = task_views(&partial, &partial_def, &lang);
        assert!(views[0].done && !views[1].done);
        let (step, total, task) = current_task(&partial, &partial_def, &lang).unwrap();
        assert_eq!((step, total), (2, 2));
        assert_eq!(task.text, "Tache deux");
        assert_eq!(
            primary_action(&partial, &partial_def, 1),
            QuestAction::Guide
        );
    }

    #[test]
    fn unknown_objective_is_never_validated_by_default() {
        let mut lang = sample_lang();
        lang.insert("Quest_Task_Ghost_Task".into(), "Objectif inconnu".into());
        let mut ql = QuestLog::from_data(
            &quest_table(&["Ghost_Task"]),
            &task_table(&[("Test1_Task1", 2, 0)]),
        )
        .unwrap()
        .with_statuses(vec![reborn_formats::save::QuestStatus::new(
            "Autre", 1, 0, 0,
        )]);
        ql.done_tasks
            .insert("Test1".into(), vec!["Ghost_Task".into()]);
        let mut def = ql.def("Test1").unwrap().clone();
        // Objectif absent de `21_004` : jamais marqué terminé, même si une
        // entrée résiduelle existe dans done_tasks.
        assert!(!task_done(&ql, "Test1", "Ghost_Task"));
        let views = task_views(&ql, &def, &lang);
        assert_eq!(views.len(), 1);
        assert!(!views[0].done);
        assert!(views[0].counter.is_none());
        // Type de tâche inconnu : aucun événement du cœur ne le valide.
        assert_eq!(ql.on_increment_event(999, 50, 0), None);
        assert!(!task_done(&ql, "Test1", "Ghost_Task"));
        // Prérequis de mode inconnu : quête verrouillée, aucune action.
        def.prereqs = vec![reborn_formats::quests::Prereq {
            mode: 4,
            value: "?".into(),
            extra: 0,
            quest: String::new(),
        }];
        assert_eq!(quest_status(&ql, &def, 99), IconState::Locked);
        assert_eq!(primary_action(&ql, &def, 99), QuestAction::Disabled);
    }

    #[test]
    fn unreachable_target_is_left_untouched_and_flow_closes() {
        let ql = QuestLog::from_data(
            &quest_table(&["Test1_Task1"]),
            &task_table(&[("Test1_Task1", 2, 0)]),
        )
        .unwrap()
        .with_statuses(vec![]);
        let def = ql.def("Test1").unwrap();
        assert_eq!(go_target(&ql, def, &[]), None);
        let other = [reborn_core::PlacedObject::new("arbre", 1, 1)];
        assert_eq!(go_target(&ql, def, &other), None);
        let mut done = QuestLog::from_data(
            &quest_table(&["Test1_Task1"]),
            &task_table(&[("Test1_Task1", 2, 0)]),
        )
        .unwrap()
        .with_statuses(vec![]);
        done.done_tasks
            .insert("Test1".into(), vec!["Test1_Task1".into()]);
        let mut done_def = done.def("Test1").unwrap().clone();
        done_def.entity = "absent".into();
        let target = [reborn_core::PlacedObject::new("deco_sign", 2, 3)];
        assert_eq!(go_target(&done, &done_def, &target), None);
        let reachable = [reborn_core::PlacedObject::new("deco_sign", 2, 3)];
        assert_eq!(go_target(&ql, def, &reachable), Some(0));
        // Confirmation de destination sans cible : le flux se termine sans
        // toucher à la sélection.
        let dest = QuestFlow::Destination {
            quest: "Test1".into(),
            dest: Destination::IceWorld,
        };
        assert_eq!(next_flow(&dest, FlowInput::Confirm), None);
    }

    #[test]
    fn returning_from_village_restores_the_selected_quest() {
        let ql = QuestLog::from_data(
            &multi_quest_table(&[
                ("Test1", &["Test1_Task1"]),
                ("Test2", &["Test2_Task1"]),
                ("Test3", &["Test3_Task1"]),
            ]),
            &task_table(&[
                ("Test1_Task1", 2, 0),
                ("Test2_Task1", 2, 0),
                ("Test3_Task1", 2, 0),
            ]),
        )
        .unwrap()
        .with_statuses(vec![reborn_formats::save::QuestStatus::new(
            "Test1", 1, 0, 0,
        )]);
        let mut sel = QuestSelection::new();
        sel.open(&ql);
        assert_eq!(sel.selected(), 0);
        sel.select(&ql, 2);
        sel.leave_for_village();
        sel.open(&ql);
        assert_eq!(sel.selected(), 2);
        // Index mémorisé hors liste après changement de table : repli actif.
        sel.select(&ql, 2);
        sel.leave_for_village();
        let shorter = QuestLog::from_data(
            &multi_quest_table(&[("Test1", &["Test1_Task1"])]),
            &task_table(&[("Test1_Task1", 2, 0)]),
        )
        .unwrap()
        .with_statuses(vec![reborn_formats::save::QuestStatus::new(
            "Test1", 1, 0, 0,
        )]);
        sel.open(&shorter);
        assert_eq!(sel.selected(), 0);
        // La sélection restaurée reste dans la liste existante.
        sel.select(&shorter, 0);
        sel.leave_for_village();
        sel.select(&shorter, 0);
        sel.open(&shorter);
        assert_eq!(sel.selected(), 0);
    }

    #[test]
    fn completion_is_unique_across_polling_and_reload() {
        let log = |end: u32| {
            let mut status = reborn_formats::save::QuestStatus::new("Test1", 1, 0, 0);
            status.raw[4..8].copy_from_slice(&end.to_le_bytes());
            QuestLog::from_data(
                &quest_table(&["Test1_Task1"]),
                &task_table(&[("Test1_Task1", 2, 0)]),
            )
            .unwrap()
            .with_statuses(vec![status])
        };
        assert_eq!(completed_names(&log(0)).count(), 0);
        let done = log(2);
        assert!(done.is_completed("Test1"));
        let mut seen = std::collections::HashSet::new();
        for expected in [1, 0] {
            let count = completed_names(&done).filter(|n| seen.insert(*n)).count();
            assert_eq!(count, expected);
        }
        let restored = log(2);
        assert!(completed_names(&restored).all(|name| seen.contains(name)));
    }
}
