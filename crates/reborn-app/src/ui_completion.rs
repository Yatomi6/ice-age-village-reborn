//! Popup de collection complète et de succès (`MessageCollectionComplete_*`,
//! `Achievement_Popup_Complete`, checklist 06).
//!
//! Extrait de `main.rs` par C25 sans changement de rendu. Le kit commun
//! (`Ui`, `Effect`, `Align`, `label`, `with_alpha`, couleurs) reste dans
//! `main.rs`/`ui_reborn.rs`.
//!
//! C43 consolide ici la logique pure de la galerie Inventaire / Collections
//! (`21_012`) : progression, disponibilité de récompense dérivée du cœur
//! (`CollectionLog`), onglets et repli de libellé. Ces fonctions ne font que
//! lire les états fournis par `reborn-core` ; elles sont testables sans rendu.
//! Le câblage `main.rs`/`ui_shop.rs` est décrit dans `docs/progress/ui-c43.md`
//! (« à intégrer ») tant que l'intégrateur ne l'a pas reporté.
//!
//! C44 ajoute la file des fenêtres de complétion (`CompletionQueue`) : elle
//! sépare la notification (file d'affichage `FUN_00830428`) de l'attribution
//! (crédit unique `FUN_004cbb10`, opéré par `Session::collection_event`),
//! cumule les montants retournés par le cœur et retient les acquittements
//! pour qu'une récompense déjà prise ne revienne jamais, y compris après une
//! interruption / reprise (`CompletionQueue::resumed`). Le câblage `main.rs`
//! est décrit dans `docs/progress/ui-c44.md` (« à intégrer »).

use super::*;
use reborn_core::collections::{
    credit_capped, CollectionLog, CollectionReward, World as CollWorld,
};
use reborn_formats::collections::{CollectionDef, SLOT_COMPLETE_STATE};
use std::collections::VecDeque;

/// Popup de collection complète (`MessageCollectionComplete_*`, checklist 06) :
/// titre, description avec le nom de la collection, récompense, boutons OK et
/// Partager (`_Button_OK`, `_Button_Share`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Completion {
    Collection(String),
    Achievement(String),
}

fn reward_line(reward_label: &str, coins: u32, acorns: u32, acorns_label: &str) -> String {
    format!(
        "{} {} coins + {} {}",
        reward_label, coins, acorns, acorns_label
    )
}

// =====================================================================
// C43 — modèle pur de l'écran Inventaire / Collections (`21_012`).
// Aucune simulation ici : tout est lu depuis `CollectionLog` du cœur.
// =====================================================================

/// Onglet de l'écran Inventaire / Collections (miroir de `ui_shop::StoreTab`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)] // à intégrer dans main.rs/ui_shop.rs (remplace `coll_tab`)
pub(crate) enum CollectionsTab {
    Inventory,
    Collections,
}

impl CollectionsTab {
    pub(crate) fn toggled(self) -> Self {
        match self {
            Self::Inventory => Self::Collections,
            Self::Collections => Self::Inventory,
        }
    }
}

/// État de navigation de l'écran : onglet courant et sélections par onglet.
/// Changer d'onglet puis revenir restitue la sélection précédente (lien
/// galerie ↔ inventaire). Par défaut : onglet Collections, comme `main.rs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub(crate) struct CollectionsState {
    tab: CollectionsTab,
    inventory_selection: usize,
    collection_selection: usize,
}

impl Default for CollectionsState {
    fn default() -> Self {
        Self {
            tab: CollectionsTab::Collections,
            inventory_selection: 0,
            collection_selection: 0,
        }
    }
}

#[allow(dead_code)]
impl CollectionsState {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn tab(&self) -> CollectionsTab {
        self.tab
    }

    /// Bascule d'onglet (`Tab`) sans perdre les sélections.
    pub(crate) fn toggle_tab(&mut self) -> CollectionsTab {
        self.tab = self.tab.toggled();
        self.tab
    }

    /// Sélection directe d'un onglet (clic `InventoryTab`/`CollectionsTab`).
    /// Retourne `true` si l'onglet a changé (son `sfx_ui_select`).
    pub(crate) fn select_tab(&mut self, tab: CollectionsTab) -> bool {
        let changed = self.tab != tab;
        self.tab = tab;
        changed
    }

    pub(crate) fn inventory_selection(&self) -> usize {
        self.inventory_selection
    }

    pub(crate) fn collection_selection(&self) -> usize {
        self.collection_selection
    }

    /// Index de la ligne sélectionnée dans l'onglet actif (`Selection::Row`).
    pub(crate) fn row_selection(&self) -> usize {
        match self.tab {
            CollectionsTab::Inventory => self.inventory_selection,
            CollectionsTab::Collections => self.collection_selection,
        }
    }

    /// Sélection d'une ligne de l'onglet actif (clic) ; l'autre onglet garde
    /// sa propre sélection.
    pub(crate) fn select_row(&mut self, index: usize) {
        match self.tab {
            CollectionsTab::Inventory => self.inventory_selection = index,
            CollectionsTab::Collections => self.collection_selection = index,
        }
    }

    /// Déplacement clavier borné dans la galerie (`Up`/`Down` de `main.rs` :
    /// bouclage modulo le nombre d'entrées). Retourne `true` si la sélection
    /// a changé (son `sfx_ui_select`).
    pub(crate) fn move_collection(&mut self, count: usize, delta: isize) -> bool {
        if count == 0 {
            self.collection_selection = 0;
            return false;
        }
        let current = self.collection_selection.min(count - 1) as isize;
        let next = (current + delta).rem_euclid(count as isize) as usize;
        let changed = next != self.collection_selection;
        self.collection_selection = next;
        changed
    }

    /// Borne la sélection après changement de table ou de sauvegarde.
    pub(crate) fn clamp_collections(&mut self, count: usize) {
        self.collection_selection = self.collection_selection.min(count.saturating_sub(1));
    }
}

/// Progression d'une collection : emplacements complets (`state = 4`,
/// `SLOT_COMPLETE_STATE`) sur les emplacements requis (1..4). Même règle que
/// `main.rs::collection_progress`, isolée ici pour être confrontée au cœur
/// (`is_complete`).
#[allow(dead_code)]
pub(crate) fn collection_progress(states: Option<[u32; 4]>, animals: usize) -> (usize, usize) {
    let total = animals.clamp(1, 4);
    let present = states
        .map(|s| {
            s[..total]
                .iter()
                .filter(|&&v| v == SLOT_COMPLETE_STATE)
                .count()
        })
        .unwrap_or(0);
    (present, total)
}

/// Disponibilité de la récompense d'une collection, dérivée du cœur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub(crate) enum RewardStatus {
    /// Collection inconnue ou incomplète : aucune récompense due.
    Unavailable,
    /// Collection complète, aucune récompense encore produite par le cœur.
    Due,
    /// Collection complète déjà créditée : le cœur porte la récompense dans
    /// `CollectionLog::rewards`. Après `take_rewards`, le cœur ne conserve
    /// aucun marqueur « déjà vue » (le drapeau monde 0/1 bloque seulement un
    /// nouveau crédit), donc le statut redevient `Due` : c'est une limite du
    /// cœur, pas du rendu.
    Granted,
}

/// Drapeau monde (`Ice`/`Dino`) qui supprime le crédit d'une récompense
/// (`CollectionLog::on_event`).
#[allow(dead_code)]
pub(crate) fn world_reward_blocked(log: &CollectionLog, world: CollWorld) -> bool {
    let index = match world {
        CollWorld::Ice => 0,
        CollWorld::Dino => 1,
    };
    log.world_flags()[index] != 0
}

/// Statut de récompense d'une collection, strictement dérivé de
/// `CollectionLog::is_complete` et `CollectionLog::rewards`.
#[allow(dead_code)]
pub(crate) fn reward_status(log: &CollectionLog, name: &str) -> RewardStatus {
    if !log.is_complete(name) {
        return RewardStatus::Unavailable;
    }
    if log.rewards().iter().any(|r| r.collection == name) {
        RewardStatus::Granted
    } else {
        RewardStatus::Due
    }
}

/// Ligne de galerie d'une collection : compteurs et récompense accordés au
/// cœur (`is_complete`, `reward_status`).
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(dead_code)]
pub(crate) struct CollectionRow {
    pub name: String,
    pub present: usize,
    pub total: usize,
    pub complete: bool,
    pub reward: RewardStatus,
    pub coins: u32,
    pub acorns: u32,
}

/// `None` si la famille est inconnue du log (`21_012` absent ou nom inconnu).
#[allow(dead_code)]
pub(crate) fn collection_row(log: &CollectionLog, name: &str) -> Option<CollectionRow> {
    let def = log.def(name)?;
    let states = log.slot_states(name);
    let (present, total) = collection_progress(states, def.animals.len());
    Some(CollectionRow {
        name: def.name.clone(),
        present,
        total,
        complete: log.is_complete(&def.name),
        reward: reward_status(log, &def.name),
        coins: def.reward,
        acorns: def.acorns(),
    })
}

/// Galerie complète des collections définies par la table (`21_012`).
#[allow(dead_code)]
pub(crate) fn collection_rows(log: &CollectionLog) -> Vec<CollectionRow> {
    log.defs()
        .iter()
        .filter_map(|def| collection_row(log, &def.name))
        .collect()
}

/// Libellé `.LANG` formaté et non vide, sinon libellé générique localisé
/// (`MessageQuestionMark`, jamais l'identifiant technique brut, PC-18).
pub(crate) fn localized_or_generic(lang: &HashMap<String, String>, key: &str) -> String {
    match lang.get(key).and_then(|raw| format_lang(raw, lang, &[])) {
        Some(value) if !value.trim().is_empty() => value,
        _ => label(lang, "MessageQuestionMark", "?"),
    }
}

/// Nom localisé d'une collection ; repli générique localisé si la clé manque.
pub(crate) fn collection_display_name(
    lang: &HashMap<String, String>,
    def: &CollectionDef,
) -> String {
    localized_or_generic(lang, &def.loc_name)
}

/// Textes du popup de collection complète (`MessageCollectionComplete_*`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CompletionTexts {
    pub title: String,
    pub name: String,
    pub desc: String,
    /// Vide quand aucune récompense n'est due (collection inconnue ou
    /// incomplète) : le popup n'affiche alors pas de ligne de récompense.
    pub reward: String,
    pub ok: String,
    pub share: String,
}

/// Textes affichés par le popup, dérivés du cœur : famille inconnue ou
/// collection incomplète n'affiche jamais d'identifiant brut ni de récompense.
pub(crate) fn collection_completion_texts(
    lang: &HashMap<String, String>,
    log: &CollectionLog,
    name: &str,
) -> CompletionTexts {
    let title = label(lang, "MessageCollectionComplete_Title", "FELICITATIONS !");
    let ok = label(lang, "MessageCollectionComplete_Button_OK", "OK");
    let share = label(lang, "MessageCollectionComplete_Button_Share", "PARTAGER");
    let localized_name = log
        .def(name)
        .map(|def| collection_display_name(lang, def))
        .unwrap_or_else(|| label(lang, "MessageQuestionMark", "?"));
    let desc = label(
        lang,
        "MessageCollectionComplete_Desc",
        "Ta collection %s est complete !",
    )
    .replace("%s", &localized_name);
    let reward = match (log.def(name), reward_status(log, name)) {
        (Some(def), RewardStatus::Due | RewardStatus::Granted) => {
            let reward_label = label(lang, "MessageCollectionComplete_Reward", "RECOMPENSES !");
            let acorns_label = label(lang, "MainHelp_Resources_Cash_Title", "ACORNS");
            reward_line(&reward_label, def.reward, def.acorns(), &acorns_label)
        }
        _ => String::new(),
    };
    CompletionTexts {
        title,
        name: localized_name,
        desc,
        reward,
        ok,
        share,
    }
}

// =====================================================================
// C44 — File des fenêtres de complétion et réception des récompenses.
//
// Le cœur sépare la notification (`FUN_00830428`, file des noms) et
// l'attribution (`FUN_004cbb10` : crédit des comptes et du bonus, une seule
// fois par collection). `Session::collection_event` crédite, vide ses
// propres files et retourne la liste des récompenses : c'est cette liste qui
// alimente la file d'affichage ci-après. Aucune simulation ici : le solde est
// tenu par le cœur, `balance_after` applique seulement la règle de plafond
// du cœur (`credit_capped`, `Simulation::credit`) aux montants retournés.
// =====================================================================

/// File des fenêtres de complétion : une seule fenêtre est affichée à la fois
/// (`front`), les suivantes attendent leur tour dans l'ordre du cœur.
///
/// - **Notification** : `notify` (succès) et `on_reward`/`on_rewards`
///   (collection) n'ajoutent qu'une fenêtre ; ils ne créditent rien.
/// - **Attribution** : `credited` est le registre cumulé des montants déjà
///   retournés par le cœur dans cette session ; `granted` retient les
///   collections déjà prises (jamais re-créditées ni re-proposées).
/// - **Acquittement** : `acknowledge` (OK / Entrée / clic) et `back`
///   (retour / Échap) retirent exactement une fenêtre.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(dead_code)] // à intégrer dans main.rs (remplace `VecDeque<Completion>`)
pub(crate) struct CompletionQueue {
    pending: VecDeque<Completion>,
    acknowledged: Vec<Completion>,
    granted: Vec<String>,
    credited: Vec<CollectionReward>,
}

#[allow(dead_code)]
impl CompletionQueue {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// Reprise après interruption : les collections déjà complètes dans le
    /// cœur ont déjà été créditées (le crédit est fait à la complétion) et
    /// la file de notification du cœur est vidée par `collection_event` :
    /// elles sont donc acquittées et ne rejouent ni fenêtre ni crédit.
    pub(crate) fn resumed(log: &CollectionLog) -> Self {
        let mut queue = Self::new();
        for def in log.defs() {
            if log.is_complete(&def.name) {
                queue
                    .acknowledged
                    .push(Completion::Collection(def.name.clone()));
                queue.granted.push(def.name.clone());
            }
        }
        queue
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }

    pub(crate) fn len(&self) -> usize {
        self.pending.len()
    }

    /// Fenêtre affichée au premier plan (`draw_completion`).
    pub(crate) fn front(&self) -> Option<&Completion> {
        self.pending.front()
    }

    /// Fenêtres en attente, dans l'ordre d'affichage.
    pub(crate) fn pending(&self) -> impl Iterator<Item = &Completion> {
        self.pending.iter()
    }

    /// Met une notification en file, une seule fois. Retourne `true` si une
    /// fenêtre a été ajoutée (son `sfx_ui_collection_complete`).
    pub(crate) fn notify(&mut self, completion: Completion) -> bool {
        if self.acknowledged.contains(&completion) || self.pending.contains(&completion) {
            return false;
        }
        self.pending.push_back(completion);
        true
    }

    /// Attribution d'une récompense : le cœur a déjà crédité
    /// (`Session::collection_event`). Enregistre le montant cumulé et met la
    /// notification en file. Rejouer une récompense déjà prise ne change ni
    /// le registre ni la file.
    pub(crate) fn on_reward(&mut self, reward: CollectionReward) -> bool {
        if self.granted.contains(&reward.collection) {
            return false;
        }
        self.granted.push(reward.collection.clone());
        let queued = self.notify(Completion::Collection(reward.collection.clone()));
        self.credited.push(reward);
        queued
    }

    /// Plusieurs complétions dans la même image : ordre du cœur conservé,
    /// montants cumulés. Retourne le nombre de fenêtres ajoutées.
    pub(crate) fn on_rewards(&mut self, rewards: &[CollectionReward]) -> usize {
        rewards
            .iter()
            .filter(|reward| self.on_reward((*reward).clone()))
            .count()
    }

    /// OK / Entrée / clic : retire la fenêtre de tête et l'acquitte.
    pub(crate) fn acknowledge(&mut self) -> Option<Completion> {
        let done = self.pending.pop_front()?;
        if !self.acknowledged.contains(&done) {
            self.acknowledged.push(done.clone());
        }
        Some(done)
    }

    /// Retour arrière (`Échap`, bouton retour) : consomme une fenêtre s'il y
    /// en a une ; `false` laisse l'appelant fermer le panneau.
    pub(crate) fn back(&mut self) -> bool {
        self.acknowledge().is_some()
    }

    /// Cible de partage (`T`) : seule une fenêtre de collection est
    /// partageable ; le partage n'acquitte pas la fenêtre.
    pub(crate) fn share_target(&self) -> Option<&str> {
        match self.pending.front() {
            Some(Completion::Collection(name)) => Some(name.as_str()),
            _ => None,
        }
    }

    pub(crate) fn is_acknowledged(&self, completion: &Completion) -> bool {
        self.acknowledged.contains(completion)
    }

    /// Récompenses attribuées dans cette session, dans l'ordre du cœur.
    pub(crate) fn credited(&self) -> &[CollectionReward] {
        &self.credited
    }

    /// Montants cumulés attribués dans la session : `(coins, acorns)`.
    pub(crate) fn totals(&self) -> (u64, u64) {
        let coins = self.credited.iter().map(|r| u64::from(r.coins)).sum();
        let acorns = self.credited.iter().map(|r| u64::from(r.acorns)).sum();
        (coins, acorns)
    }

    /// Solde après attribution des récompenses de la session, avec la règle
    /// de plafond du cœur (`credit_capped`, comme `Simulation::credit`).
    pub(crate) fn balance_after(&self, coins_before: u64, acorns_before: u64) -> (u64, u64) {
        let mut coins = coins_before;
        let mut acorns = acorns_before;
        for reward in &self.credited {
            coins = credit_capped(coins, u64::from(reward.coins));
            acorns = credit_capped(acorns, u64::from(reward.acorns));
        }
        (coins, acorns)
    }
}

pub(crate) fn draw_completion(ui: &Ui<'_, '_>, sess: &Session, item: &Completion, fx: Effect) {
    let a = fx.alpha;
    let gold = with_alpha(Color::from_rgba(255, 214, 90, 255), a);
    let dim = with_alpha(Color::from_rgba(225, 235, 245, 255), a);
    let w = 520.0;
    let h = 220.0;
    let x = (ui.w - w) * 0.5 + fx.offset[0];
    let y = (ui.h - h) * 0.5 + fx.offset[1];
    let bounds = Rect::new(x, y, w, h);
    if !ui.skin.panel(ui.pixel_rect(bounds), with_alpha(WHITE, a)) {
        ui.rectangle(bounds, with_alpha(Color::from_rgba(12, 26, 46, 245), a));
    }
    ui.outline(
        bounds,
        2.0,
        with_alpha(Color::from_rgba(255, 214, 90, 230), a),
    );
    let ok = label(ui.lang, "MessageCollectionComplete_Button_OK", "OK");
    let name = match item {
        Completion::Collection(name) => name,
        Completion::Achievement(name) => {
            let title = label(ui.lang, "Achievement_Popup_Complete", "Succès");
            let text = sess
                .achievements()
                .def(name)
                .map(|a| localized_or_generic(ui.lang, &a.loc_title))
                .unwrap_or_else(|| label(ui.lang, "MessageQuestionMark", "?"));
            for (line, baseline, scale, color) in [
                (title.as_str(), 34., 1., gold),
                (text.as_str(), 78., 0.65, dim),
                (ok.as_str(), h - 34., 0.7, gold),
            ] {
                ui.text(
                    &ui.fit(line, w - 40., scale),
                    x + w * 0.5,
                    y + baseline,
                    scale,
                    color,
                    Align::Center,
                    fx,
                );
            }
            return;
        }
    };
    // Famille inconnue : le popup reste lisible avec le libellé générique
    // localisé (`MessageQuestionMark`) et aucune récompense (C43, cas B1).
    let texts = collection_completion_texts(ui.lang, sess.collections(), name);
    ui.text(
        &ui.fit(&texts.title, w - 32.0, 1.0),
        x + w * 0.5,
        y + 34.0,
        1.0,
        gold,
        Align::Center,
        fx,
    );
    let fit = ui.fit(&texts.desc, w - 40.0, 0.55);
    ui.text(&fit, x + w * 0.5, y + 78.0, 0.55, dim, Align::Center, fx);
    if !texts.reward.is_empty() {
        ui.text(
            &ui.fit(&texts.reward, w - 40.0, 0.65),
            x + w * 0.5,
            y + 124.0,
            0.65,
            gold,
            Align::Center,
            fx,
        );
    }
    ui.text(
        &texts.ok,
        x + w * 0.3,
        y + h - 34.0,
        0.7,
        gold,
        Align::Center,
        fx,
    );
    ui.text(
        &texts.share,
        x + w * 0.7,
        y + h - 34.0,
        0.7,
        dim,
        Align::Center,
        fx,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use reborn_formats::collections::{
        encode_collections_save_with_flags, CollectionSaveEntry, CollectionsSave,
        COLLECTIONS_VERSION,
    };

    /// Fixture synthétique `21_012` (aucune donnée du cache dans Git).
    fn push_str(out: &mut Vec<u8>, value: &str) {
        out.extend_from_slice(&(value.len() as u16).to_le_bytes());
        out.extend_from_slice(value.as_bytes());
    }

    struct TableRow<'a> {
        name: &'a str,
        loc_name: &'a str,
        animals: [&'a str; 4],
        tier: u32,
        reward: u32,
    }

    fn collection_table(rows: &[TableRow<'_>]) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&(rows.len() as u32).to_le_bytes());
        for (index, row) in rows.iter().enumerate() {
            push_str(&mut out, row.name);
            push_str(&mut out, row.loc_name);
            push_str(&mut out, &format!("{}_Desc", row.name));
            for animal in row.animals {
                push_str(&mut out, animal);
            }
            out.extend_from_slice(&row.tier.to_le_bytes());
            out.extend_from_slice(&row.reward.to_le_bytes());
            push_str(&mut out, "");
            out.extend_from_slice(&(20_587 + index as u32).to_le_bytes());
        }
        out
    }

    fn save_with(entries: &[(&str, [u32; 4])], flags: [u8; 2]) -> Vec<u8> {
        let entries = entries
            .iter()
            .map(|(name, states)| {
                let mut raw = [0u8; 16];
                for (slot, state) in states.iter().enumerate() {
                    raw[slot * 4..slot * 4 + 4].copy_from_slice(&state.to_le_bytes());
                }
                CollectionSaveEntry {
                    name: (*name).to_string(),
                    raw,
                }
            })
            .collect();
        encode_collections_save_with_flags(
            &CollectionsSave {
                version: COLLECTIONS_VERSION.to_string(),
                entries,
            },
            Some(flags),
        )
    }

    fn test_lang() -> HashMap<String, String> {
        [
            ("MessageQuestionMark", "?"),
            ("MessageCollection_Title", "Collections"),
            ("MessageCollectionComplete_Title", "FELICITATIONS !"),
            (
                "MessageCollectionComplete_Desc",
                "Ta collection %s est complete !",
            ),
            ("MessageCollectionComplete_Reward", "RECOMPENSES !"),
            ("MessageCollectionComplete_Button_OK", "OK"),
            ("MessageCollectionComplete_Button_Share", "PARTAGER"),
            ("MainHelp_Resources_Cash_Title", "ACORNS"),
        ]
        .into_iter()
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect()
    }

    fn sample_table() -> Vec<u8> {
        collection_table(&[
            TableRow {
                name: "collect_empty",
                loc_name: "Collection_Empty_Name",
                animals: ["", "", "", ""],
                tier: 1,
                reward: 5_000,
            },
            TableRow {
                name: "collect_partial",
                loc_name: "Collection_Partial_Name",
                animals: ["ani_a", "ani_b", "", ""],
                tier: 5,
                reward: 10_000,
            },
            TableRow {
                name: "collect_complete",
                loc_name: "Collection_Complete_Name",
                animals: ["ani_c", "ani_d", "ani_e", ""],
                tier: 10,
                reward: 20_000,
            },
            TableRow {
                name: "collect_new",
                loc_name: "Collection_New_Name",
                animals: ["ani_f", "", "", ""],
                tier: 1,
                reward: 5_000,
            },
        ])
    }

    #[test]
    fn completion_reward_line_keeps_original_format() {
        assert_eq!(
            reward_line("RECOMPENSES !", 5000, 5, "ACORNS"),
            "RECOMPENSES ! 5000 coins + 5 ACORNS"
        );
    }

    #[test]
    fn completion_variants_identify_popup_kind() {
        assert_eq!(
            Completion::Collection("c".into()),
            Completion::Collection("c".into())
        );
        assert_ne!(
            Completion::Collection("c".into()),
            Completion::Achievement("c".into())
        );
    }

    #[test]
    fn collection_progress_keeps_main_and_core_rules() {
        // Parité avec `main.rs::collection_progress`.
        assert_eq!(collection_progress(None, 4), (0, 4));
        assert_eq!(collection_progress(Some([4, 4, 0, 0]), 2), (2, 2));
        assert_eq!(collection_progress(Some([4, 0, 4, 4]), 3), (2, 3));
        assert_eq!(collection_progress(Some([4, 0, 0, 0]), 0), (1, 1));
        // Groupe vide : un emplacement requis (1..4), aucune progression.
        assert_eq!(collection_progress(Some([0, 0, 0, 0]), 0), (0, 1));
    }

    #[test]
    fn collection_rows_match_core_for_unknown_empty_partial_and_complete() {
        let table = sample_table();
        let save = save_with(
            &[
                ("collect_partial", [4, 0, 0, 0]),
                ("collect_complete", [4, 4, 4, 0]),
                ("collect_new", [0, 0, 0, 0]),
            ],
            [0, 0],
        );
        let log = CollectionLog::from_plaintext(&table, &save).expect("log synthetique");

        // Famille inconnue : hors galerie, aucun accès panique.
        assert!(collection_row(&log, "collect_missing").is_none());

        // Groupe vide : incomplet, aucune récompense due (états 0).
        let empty = collection_row(&log, "collect_empty").expect("collect_empty");
        assert_eq!((empty.present, empty.total), (0, 1));
        assert!(!empty.complete);
        assert_eq!(empty.reward, RewardStatus::Unavailable);

        // Groupe partiel : 1/2, incomplet, récompense indisponible.
        let partial = collection_row(&log, "collect_partial").expect("collect_partial");
        assert_eq!((partial.present, partial.total), (1, 2));
        assert!(!partial.complete);
        assert_eq!(partial.reward, RewardStatus::Unavailable);

        // Groupe complet : 3/3, récompense due avec les montants de la table.
        let complete = collection_row(&log, "collect_complete").expect("collect_complete");
        assert_eq!((complete.present, complete.total), (3, 3));
        assert!(complete.complete);
        assert_eq!(complete.reward, RewardStatus::Due);
        assert_eq!((complete.coins, complete.acorns), (20_000, 10));

        // Compteurs et complétion concordent avec le cœur pour chaque ligne.
        let rows = collection_rows(&log);
        assert_eq!(rows.len(), 4);
        for row in &rows {
            assert_eq!(row.complete, log.is_complete(&row.name), "{}", row.name);
            assert_eq!(row.reward == RewardStatus::Unavailable, !row.complete);
        }
    }

    #[test]
    fn completed_collection_queues_reward_once_and_matches_core() {
        let table = collection_table(&[TableRow {
            name: "collect_pair",
            loc_name: "Collection_Pair_Name",
            animals: ["ani_a", "ani_b", "", ""],
            tier: 5,
            reward: 10_000,
        }]);
        let mut log = CollectionLog::from_table(&table).expect("log synthetique");
        assert_eq!(
            collection_row(&log, "collect_pair").map(|r| r.reward),
            Some(RewardStatus::Unavailable)
        );

        // Un seul emplacement rempli : le cœur ne complète pas.
        let rewards = log.on_event("ani_a", 0, 4, CollWorld::Ice);
        assert!(rewards.is_empty());
        let partial = collection_row(&log, "collect_pair").expect("collect_pair");
        assert_eq!((partial.present, partial.total), (1, 2));
        assert_eq!(partial.reward, RewardStatus::Unavailable);
        assert!(log.rewards().is_empty());

        // Second emplacement : complétion, récompense unique et montants du cœur.
        let rewards = log.on_event("ani_b", 0, 4, CollWorld::Ice);
        assert_eq!(rewards.len(), 1);
        let row = collection_row(&log, "collect_pair").expect("collect_pair");
        assert_eq!((row.present, row.total), (2, 2));
        assert!(row.complete);
        assert_eq!(row.reward, RewardStatus::Granted);
        assert_eq!((row.coins, row.acorns), (10_000, 5));
        assert_eq!(
            log.rewards()
                .first()
                .map(|r| (r.collection.as_str(), r.coins, r.acorns)),
            Some(("collect_pair", 10_000, 5))
        );

        // Rejouer l'événement ne re-crédite rien (groupe déjà complet).
        assert!(log.on_event("ani_b", 0, 4, CollWorld::Ice).is_empty());
        assert_eq!(log.rewards().len(), 1);

        // Drapeau monde : le crédit est bloqué sans modifier la complétion.
        let mut blocked = CollectionLog::from_plaintext(
            &table,
            &save_with(&[("collect_pair", [4, 4, 0, 0])], [1, 0]),
        )
        .expect("log synthetique");
        assert!(world_reward_blocked(&blocked, CollWorld::Ice));
        assert!(!world_reward_blocked(&blocked, CollWorld::Dino));
        assert!(blocked.on_event("ani_b", 0, 4, CollWorld::Ice).is_empty());
        let row = collection_row(&blocked, "collect_pair").expect("collect_pair");
        assert!(row.complete);
        assert_eq!(row.reward, RewardStatus::Due);
    }

    #[test]
    fn unknown_family_uses_generic_localized_label_not_raw_identifier() {
        let lang = test_lang();
        let log = CollectionLog::from_plaintext(&sample_table(), &save_with(&[], [0, 0]))
            .expect("log synthetique");

        // Clé `.LANG` absente ou famille inconnue : libellé générique localisé.
        assert_eq!(localized_or_generic(&lang, "Collect_Missing_Name"), "?");
        let unknown = collection_completion_texts(&lang, &log, "collect_missing");
        assert_eq!(unknown.name, "?");
        assert_eq!(unknown.desc, "Ta collection ? est complete !");
        assert!(unknown.reward.is_empty());
        for field in [
            &unknown.title,
            &unknown.name,
            &unknown.desc,
            &unknown.reward,
        ] {
            assert!(!field.contains("collect_"));
        }

        // Collection connue mais nom `.LANG` non résolu : jamais l'identifiant.
        let def = log.def("collect_complete").expect("collect_complete");
        assert_eq!(collection_display_name(&lang, def), "?");
        let missing_loc = collection_completion_texts(&lang, &log, "collect_complete");
        assert_eq!(missing_loc.name, "?");
        assert!(!missing_loc.desc.contains("collect_complete"));
    }

    #[test]
    fn completion_texts_follow_core_reward_availability() {
        let mut lang = test_lang();
        lang.insert(
            "Collection_Complete_Name".to_string(),
            "Famille complete".to_string(),
        );
        let save = save_with(
            &[
                ("collect_partial", [4, 0, 0, 0]),
                ("collect_complete", [4, 4, 4, 0]),
            ],
            [0, 0],
        );
        let log = CollectionLog::from_plaintext(&sample_table(), &save).expect("log synthetique");

        // Groupe incomplet : aucune récompense affichée.
        let partial = collection_completion_texts(&lang, &log, "collect_partial");
        assert!(partial.reward.is_empty());
        assert_eq!(partial.title, "FELICITATIONS !");

        // Groupe complet : libellé localisé et ligne de récompense du cœur.
        let complete = collection_completion_texts(&lang, &log, "collect_complete");
        assert_eq!(complete.title, "FELICITATIONS !");
        assert_eq!(complete.name, "Famille complete");
        assert_eq!(complete.ok, "OK");
        assert_eq!(complete.share, "PARTAGER");
        assert_eq!(
            complete.desc,
            "Ta collection Famille complete est complete !"
        );
        assert_eq!(
            complete.reward,
            reward_line("RECOMPENSES !", 20_000, 10, "ACORNS")
        );
    }

    #[test]
    fn tab_switch_and_inventory_link_keep_selection() {
        let mut state = CollectionsState::new();
        assert_eq!(state.tab(), CollectionsTab::Collections);
        assert_eq!(state.row_selection(), 0);

        // Lien vers l'inventaire : la sélection Collections est conservée.
        state.select_row(12);
        assert!(state.select_tab(CollectionsTab::Inventory));
        assert_eq!(state.tab(), CollectionsTab::Inventory);
        state.select_row(5);
        assert_eq!(state.inventory_selection(), 5);
        assert_eq!(state.collection_selection(), 12);

        // Retour à la galerie : sélection précédente restituée.
        assert!(state.select_tab(CollectionsTab::Collections));
        assert_eq!(state.row_selection(), 12);
        assert!(!state.select_tab(CollectionsTab::Collections));

        // Bascule clavier (`Tab`) : même conservation.
        assert_eq!(state.toggle_tab(), CollectionsTab::Inventory);
        assert_eq!(state.row_selection(), 5);
        assert_eq!(state.toggle_tab(), CollectionsTab::Collections);
        assert_eq!(state.row_selection(), 12);

        // Déplacement borné et bouclage, puis recalage sur une table réduite.
        assert!(state.move_collection(32, 1));
        assert_eq!(state.collection_selection(), 13);
        assert!(!state.move_collection(32, 0));
        assert!(state.move_collection(32, -14));
        assert_eq!(state.collection_selection(), 31);
        state.clamp_collections(3);
        assert_eq!(state.collection_selection(), 2);
        state.clamp_collections(0);
        assert_eq!(state.collection_selection(), 0);
        assert!(!state.move_collection(0, 1));
    }

    // -----------------------------------------------------------------
    // C44 — file de complétion, récompenses cumulées, acquittements.
    // -----------------------------------------------------------------

    /// Table synthétique : deux collections partagent `ani_shared` (une seule
    /// image peut donc en compléter deux) et une troisième reste libre.
    fn reward_table() -> Vec<u8> {
        collection_table(&[
            TableRow {
                name: "collect_alo",
                loc_name: "Collection_Alo_Name",
                animals: ["ani_shared", "", "", ""],
                tier: 5,
                reward: 5_000,
            },
            TableRow {
                name: "collect_alto",
                loc_name: "Collection_Alto_Name",
                animals: ["ani_shared", "", "", ""],
                tier: 10,
                reward: 20_000,
            },
            TableRow {
                name: "collect_neuf",
                loc_name: "Collection_Neuf_Name",
                animals: ["ani_neuf", "", "", ""],
                tier: 1,
                reward: 5_000,
            },
        ])
    }

    fn collection(name: &str) -> Completion {
        Completion::Collection(name.to_string())
    }

    #[test]
    fn two_completions_in_one_frame_queue_two_windows_and_credit_both() {
        let mut log = CollectionLog::from_table(&reward_table()).expect("log synthetique");
        // Un seul événement complète les deux collections qui partagent l'animal.
        let rewards = log.on_event("ani_shared", 0, 4, CollWorld::Ice);
        assert_eq!(rewards.len(), 2);
        assert_eq!(
            rewards
                .iter()
                .map(|r| (r.collection.as_str(), r.coins, r.acorns))
                .collect::<Vec<_>>(),
            vec![("collect_alo", 5_000, 5), ("collect_alto", 20_000, 10)]
        );

        let mut queue = CompletionQueue::new();
        assert!(queue.is_empty());
        // Les deux fenêtres entrent en file dans l'ordre du cœur.
        assert_eq!(queue.on_rewards(&rewards), 2);
        assert_eq!(queue.len(), 2);
        assert_eq!(queue.front(), Some(&collection("collect_alo")));
        assert_eq!(
            queue.pending().cloned().collect::<Vec<_>>(),
            vec![collection("collect_alo"), collection("collect_alto")]
        );

        // Attribution cumulée : montants du cœur additionnés, solde avant/après
        // calculé avec la règle de plafond du cœur (`credit_capped`).
        assert_eq!(queue.totals(), (25_000, 15));
        assert_eq!(queue.credited().len(), 2);
        assert_eq!(queue.balance_after(1_000, 40), (26_000, 55));

        // La file d'affichage ne crédite rien de plus : vider les fenêtres
        // laisse le solde et le registre d'attribution intacts.
        let (coins, acorns) = queue.balance_after(1_000, 40);
        while queue.acknowledge().is_some() {}
        assert!(queue.is_empty());
        assert_eq!(queue.totals(), (25_000, 15));
        assert_eq!(queue.balance_after(1_000, 40), (coins, acorns));
    }

    #[test]
    fn back_acknowledges_one_window_and_keeps_the_queue_order() {
        let mut log = CollectionLog::from_table(&reward_table()).expect("log synthetique");
        let rewards = log.on_event("ani_shared", 0, 4, CollWorld::Ice);
        let mut queue = CompletionQueue::new();
        queue.on_rewards(&rewards);

        // Retour arrière : une seule fenêtre consommée, la seconde reste.
        assert!(queue.back());
        assert_eq!(queue.len(), 1);
        assert_eq!(queue.front(), Some(&collection("collect_alto")));
        assert!(queue.is_acknowledged(&collection("collect_alo")));
        assert!(!queue.is_acknowledged(&collection("collect_alto")));
        // Le retour n'attribue ni ne retire aucune récompense.
        assert_eq!(queue.totals(), (25_000, 15));
        assert_eq!(queue.balance_after(1_000, 40), (26_000, 55));

        assert!(queue.back());
        assert!(queue.is_empty());
        // Plus rien à consommer : l'appelant reprend la main (fermeture panneau).
        assert!(!queue.back());
        assert!(queue.acknowledge().is_none());
    }

    #[test]
    fn acknowledged_reward_never_returns() {
        let mut log = CollectionLog::from_table(&reward_table()).expect("log synthetique");
        let rewards = log.on_event("ani_shared", 0, 4, CollWorld::Ice);
        let mut queue = CompletionQueue::new();
        queue.on_rewards(&rewards);

        // OK acquitte la fenêtre de tête puis la suivante.
        assert_eq!(queue.acknowledge(), Some(collection("collect_alo")));
        assert_eq!(queue.acknowledge(), Some(collection("collect_alto")));
        assert!(queue.is_empty());
        let (coins, acorns) = queue.balance_after(1_000, 40);

        // Rejeu de la même liste de récompenses (double activation, retour
        // d'écran) : aucune fenêtre, aucun crédit supplémentaire.
        assert_eq!(queue.on_rewards(&rewards), 0);
        assert!(queue.is_empty());
        assert!(!queue.notify(collection("collect_alo")));
        assert_eq!(queue.balance_after(1_000, 40), (coins, acorns));
        assert_eq!(queue.totals(), (25_000, 15));

        // Refus côté cœur aussi : une collection complète n'est jamais reprise.
        assert!(log.on_event("ani_shared", 0, 4, CollWorld::Ice).is_empty());
        assert_eq!(log.rewards().len(), 2, "le cœur n'a pas crédité deux fois");
    }

    #[test]
    fn resumed_queue_never_replays_granted_rewards() {
        let table = reward_table();
        let mut log = CollectionLog::from_plaintext(&table, &save_with(&[], [0, 0]))
            .expect("log synthetique");
        let rewards = log.on_event("ani_shared", 0, 4, CollWorld::Ice);
        assert_eq!(rewards.len(), 2);

        // Interruption / reprise : l'état complet et le solde sont dans la
        // sauvegarde, la file de notification en mémoire est perdue.
        let mut resumed = CompletionQueue::resumed(&log);
        assert!(resumed.is_empty());
        assert!(resumed.is_acknowledged(&collection("collect_alo")));
        assert!(resumed.is_acknowledged(&collection("collect_alto")));
        assert!(!resumed.is_acknowledged(&collection("collect_neuf")));

        // Rejouer les récompenses d'avant la reprise ne recrée ni fenêtre ni crédit.
        assert_eq!(resumed.on_rewards(&rewards), 0);
        assert!(resumed.is_empty());
        assert_eq!(resumed.totals(), (0, 0));
        assert_eq!(resumed.balance_after(26_000, 55), (26_000, 55));

        // Une collection complétée après la reprise est, elle, encore notifiée.
        let new_rewards = log.on_event("ani_neuf", 0, 4, CollWorld::Ice);
        assert_eq!(new_rewards.len(), 1);
        assert_eq!(resumed.on_rewards(&new_rewards), 1);
        assert_eq!(resumed.front(), Some(&collection("collect_neuf")));
        assert_eq!(resumed.totals(), (5_000, 1));
        assert_eq!(resumed.balance_after(26_000, 55), (31_000, 56));
    }

    #[test]
    fn notification_is_distinct_from_attribution() {
        let mut queue = CompletionQueue::resumed(
            &CollectionLog::from_table(&reward_table()).expect("log synthetique"),
        );
        // Une notification de succès n'attribue aucune récompense et n'est pas partageable.
        let achievement = Completion::Achievement("ach_test".to_string());
        assert!(queue.notify(achievement.clone()));
        assert_eq!(queue.len(), 1);
        assert_eq!(queue.share_target(), None);
        assert_eq!(queue.totals(), (0, 0));
        assert_eq!(queue.balance_after(1_000, 40), (1_000, 40));
        // Une seule notification par succès : pas de doublon en file.
        assert!(!queue.notify(achievement.clone()));
        assert_eq!(queue.len(), 1);
        assert!(queue.back());
        assert!(!queue.notify(achievement.clone()));
        assert!(queue.is_acknowledged(&achievement));

        // Drapeau monde : le cœur ne produit ni crédit ni notification.
        let mut blocked = CollectionLog::from_plaintext(&reward_table(), &save_with(&[], [1, 0]))
            .expect("log synthetique");
        let rewards = blocked.on_event("ani_shared", 0, 4, CollWorld::Ice);
        assert!(rewards.is_empty());
        assert_eq!(queue.on_rewards(&rewards), 0);
        assert!(queue.is_empty());
        assert_eq!(queue.totals(), (0, 0));
    }

    #[test]
    fn share_target_only_for_collection_front_and_one_ack_per_press() {
        let mut log = CollectionLog::from_table(&reward_table()).expect("log synthetique");
        let rewards = log.on_event("ani_shared", 0, 4, CollWorld::Ice);
        let mut queue = CompletionQueue::new();
        assert_eq!(queue.share_target(), None, "aucune fenêtre ouverte");
        queue.on_rewards(&rewards);

        // Partage (`T`) : cible la collection de tête sans consommer la fenêtre.
        assert_eq!(queue.share_target(), Some("collect_alo"));
        assert_eq!(queue.len(), 2);
        assert!(!queue.is_acknowledged(&collection("collect_alo")));

        // Double activation : chaque appui consomme exactement une fenêtre,
        // la seconde reste en file jusqu'à l'appui suivant.
        assert_eq!(queue.acknowledge(), Some(collection("collect_alo")));
        assert_eq!(queue.len(), 1);
        assert_eq!(queue.share_target(), Some("collect_alto"));
        assert_eq!(queue.acknowledge(), Some(collection("collect_alto")));
        assert_eq!(queue.acknowledge(), None);
    }

    #[test]
    fn cumulative_balance_respects_the_core_currency_cap() {
        let mut log = CollectionLog::from_table(&reward_table()).expect("log synthetique");
        let rewards = log.on_event("ani_shared", 0, 4, CollWorld::Ice);
        let mut queue = CompletionQueue::new();
        queue.on_rewards(&rewards);
        let cap = reborn_core::collections::CURRENCY_CAP;
        // Même plafond que `Simulation::credit` : 25 000 pièces et 15 glands
        // ne dépassent jamais `CURRENCY_CAP`.
        assert_eq!(queue.balance_after(cap - 10, cap - 4), (cap, cap));
        assert_eq!(queue.balance_after(0, 0), (25_000, 15));
    }
}
