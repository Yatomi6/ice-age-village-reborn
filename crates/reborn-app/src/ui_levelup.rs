//! Panneau P=11 : félicitations de montée de niveau et déblocages.
//!
//! Provenance statique (aucune valeur ni libellé propriétaire copié dans le
//! dépôt) : `docs/progress/ui-c72.md`, fiche `C72-01`,
//! `research/64-ui-panneaux.md` et `research/68-hud-1to1.md`.
//! - cible Ghidra `563060` (ELF `0x463060`), appelant statique `527214`
//!   (commande de saut de niveau `Warping to level`) ;
//! - sous-dispatch `0x165a418` (15 entrées, index `0x2f..=0x3d`),
//!   `0x165a3b4` (25 entrées, index `1..=25`) et `0x165a974`
//!   (22 entrées, index `0x45..=0x5a`) ;
//! - bloc `P=11` de l'asset local `19` : 74 fiches (46 images, 28 textes).
//!
//! Le module est volontairement **autonome** : types purs, aucune dépendance
//! au rendu, au cache ou à `main.rs`. Les données locales (fiches, clés et
//! traductions) sont injectées par l'appelant ; aucun texte propriétaire ni
//! clé `.LANG` n'est écrit en dur ici. Le parcours réel d'ouverture après
//! montée de niveau n'est pas démontré : seul le parcours statique de la
//! commande de saut de niveau est documenté, et aucune destination de jeu
//! n'est créée par ce module.

use std::fmt;

/// Nombre de fiches du bloc `P=11` de l'asset 19 (provenance statique).
pub const P11_RECORD_COUNT: usize = 74;
/// Répartition attendue : 46 images (type 1) et 28 textes (type 7).
pub const P11_IMAGE_COUNT: usize = 46;
pub const P11_TEXT_COUNT: usize = 28;
/// Repère logique du panneau (hauteur 640, cf. research/68 §1).
pub const LOGICAL_HEIGHT: f32 = 640.0;
/// Seuil de glissement tactile/souris (px du canevas), même convention que
/// `ui_reborn::DRAG_THRESHOLD`.
pub const DRAG_THRESHOLD: f32 = 10.0;
/// Marque de repli quand aucun libellé local n'est disponible : jamais la clé
/// brute.
pub const MISSING_MARK: &str = "—";

// =====================================================================
// Fiches du panneau (bloc P=11 de l'asset local 19)
// =====================================================================

/// Type d'une fiche (`+0x00` dans le format décrit par research/68 §3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FicheKind {
    Image,
    Text,
    Other(i16),
}

impl FicheKind {
    fn from_raw(raw: i16) -> Self {
        match raw {
            1 => FicheKind::Image,
            7 => FicheKind::Text,
            other => FicheKind::Other(other),
        }
    }
}

/// Une fiche brute du panneau, avec les champs utiles à la mise en page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PanelFiche {
    pub kind: FicheKind,
    pub id: i16,
    pub x: i16,
    pub y: i16,
    /// Nombre de mots `i16` après l'en-tête de 5 mots.
    pub extra_words: i16,
    pub image_or_w: i16,
    pub frame_or_h: i16,
    pub anim_or_state: i16,
    pub flags_i8: i16,
    pub handlers: i16,
    pub visible: bool,
    pub touch: bool,
    pub variant: i16,
    pub rank: i16,
    pub scale_flags: i16,
}

/// Erreur de lecture des fiches. Aucun contenu brut n'est recopié.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelDataError {
    TruncatedHeader,
    InvalidWordCount(i16),
    TruncatedRecord,
    UnexpectedCount { images: usize, texts: usize },
}

impl fmt::Display for PanelDataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PanelDataError::TruncatedHeader => write!(f, "en-tête de fiche tronqué"),
            PanelDataError::InvalidWordCount(k) => write!(f, "nombre de mots invalide ({k})"),
            PanelDataError::TruncatedRecord => write!(f, "fiche tronquée"),
            PanelDataError::UnexpectedCount { images, texts } => {
                write!(
                    f,
                    "répartition inattendue ({images} images, {texts} textes)"
                )
            }
        }
    }
}

fn word_at(words: &[i16], index: usize) -> i16 {
    words.get(index).copied().unwrap_or(0)
}

/// Lit les fiches d'un bloc décompressé (format `10 + 2*k` octets par fiche).
///
/// Le tampon vient du cache local (`~/iav-extracted/19_011.bin`) ; les tests
/// n'utilisent que des fixtures synthétiques.
pub fn parse_fiches(data: &[u8]) -> Result<Vec<PanelFiche>, PanelDataError> {
    let mut offset = 0usize;
    let mut out = Vec::new();
    while offset < data.len() {
        if data.len() - offset < 10 {
            return Err(PanelDataError::TruncatedHeader);
        }
        let mut words = [0i16; 5];
        for (slot, word) in words.iter_mut().enumerate() {
            let pos = offset + slot * 2;
            *word = i16::from_le_bytes([data[pos], data[pos + 1]]);
        }
        let kind_raw = words[0];
        let k = words[4];
        if k < 0 {
            return Err(PanelDataError::InvalidWordCount(k));
        }
        let len = 10usize + 2 * k as usize;
        if offset + len > data.len() {
            return Err(PanelDataError::TruncatedRecord);
        }
        let mut record_words = Vec::with_capacity(5 + k as usize);
        record_words.extend_from_slice(&words);
        for index in 0..k as usize {
            let pos = offset + 10 + index * 2;
            record_words.push(i16::from_le_bytes([data[pos], data[pos + 1]]));
        }
        out.push(PanelFiche {
            kind: FicheKind::from_raw(kind_raw),
            id: record_words[1],
            x: record_words[2],
            y: record_words[3],
            extra_words: k,
            image_or_w: word_at(&record_words, 5),
            frame_or_h: word_at(&record_words, 6),
            anim_or_state: word_at(&record_words, 7),
            flags_i8: word_at(&record_words, 8),
            handlers: word_at(&record_words, 9),
            visible: word_at(&record_words, 10) != 0,
            touch: word_at(&record_words, 13) != 0,
            variant: word_at(&record_words, 20),
            rank: word_at(&record_words, 23),
            scale_flags: word_at(&record_words, 28),
        });
        offset += len;
    }
    Ok(out)
}

/// Vérifie la répartition attendue du bloc `P=11` (74 fiches : 46 images,
/// 28 textes). Retourne une erreur si le bloc est incomplet ou différent.
pub fn validate_p11(fiches: &[PanelFiche]) -> Result<(), PanelDataError> {
    let images = fiches.iter().filter(|f| f.kind == FicheKind::Image).count();
    let texts = fiches.iter().filter(|f| f.kind == FicheKind::Text).count();
    if fiches.len() != P11_RECORD_COUNT || images != P11_IMAGE_COUNT || texts != P11_TEXT_COUNT {
        return Err(PanelDataError::UnexpectedCount { images, texts });
    }
    Ok(())
}

// =====================================================================
// Trois tables de sous-dispatch statiques
// =====================================================================

/// Tables de sous-dispatch relues dans le binaire pour `P=11`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubDispatch {
    /// Table `0x165a3b4` : 25 entrées, index `1..=25`.
    Primary,
    /// Table `0x165a418` : 15 entrées, index `0x2f..=0x3d` (47..=61).
    UnlockLabels,
    /// Table `0x165a974` : 22 entrées, index `0x45..=0x5a` (69..=90).
    /// Seuls les indices 69..=73 existent dans le bloc de 74 fiches.
    Actions,
}

impl SubDispatch {
    pub fn original_table(self) -> u32 {
        match self {
            SubDispatch::Primary => 0x165a3b4,
            SubDispatch::UnlockLabels => 0x165a418,
            SubDispatch::Actions => 0x165a974,
        }
    }

    pub fn range(self) -> (usize, usize) {
        match self {
            SubDispatch::Primary => (1, 25),
            SubDispatch::UnlockLabels => (0x2f, 0x3d),
            SubDispatch::Actions => (0x45, 0x5a),
        }
    }
}

/// Table de sous-dispatch associée à l'indice de fiche `index`, ou `None`
/// hors des trois plages relues.
pub fn sub_dispatch(index: usize) -> Option<SubDispatch> {
    [
        SubDispatch::Primary,
        SubDispatch::UnlockLabels,
        SubDispatch::Actions,
    ]
    .into_iter()
    .find(|table| {
        let (start, end) = table.range();
        (start..=end).contains(&index)
    })
}

// =====================================================================
// Textes localisés injectés
// =====================================================================

/// Texte fourni par l'appelant : clé opaque (jamais affichée), traduction
/// résolue depuis le cache local, et repli local éventuel.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LocalizedText {
    pub key: String,
    pub resolved: Option<String>,
    pub fallback: Option<String>,
}

impl LocalizedText {
    pub fn new(key: impl Into<String>, resolved: Option<String>) -> Self {
        Self {
            key: key.into(),
            resolved,
            fallback: None,
        }
    }

    pub fn with_fallback(
        key: impl Into<String>,
        resolved: Option<String>,
        fallback: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            resolved,
            fallback: Some(fallback.into()),
        }
    }

    pub fn resolved(value: impl Into<String>) -> Self {
        Self {
            key: String::new(),
            resolved: Some(value.into()),
            fallback: None,
        }
    }

    /// Texte affichable : traduction résolue, sinon repli local, sinon marque
    /// neutre. La clé brute n'est jamais renvoyée.
    pub fn display(&self) -> &str {
        if let Some(value) = self.resolved.as_deref() {
            if !value.trim().is_empty() {
                return value;
            }
        }
        if let Some(value) = self.fallback.as_deref() {
            if !value.trim().is_empty() {
                return value;
            }
        }
        MISSING_MARK
    }

    pub fn has_text(&self) -> bool {
        self.display() != MISSING_MARK
    }
}

/// Remplace un marqueur `%i`, `%d` ou `{}` par le niveau, sans inventer de
/// valeur si aucun marqueur n'est présent.
pub fn format_level(template: &str, level: u32) -> String {
    for marker in ["%i", "%d", "{}"] {
        if let Some(pos) = template.find(marker) {
            let mut out = String::with_capacity(template.len() + 8);
            out.push_str(&template[..pos]);
            out.push_str(&level.to_string());
            out.push_str(&template[pos + marker.len()..]);
            return out;
        }
    }
    template.to_string()
}

// =====================================================================
// Modèle de l'écran
// =====================================================================

/// Libellés du panneau, tous résolus depuis le cache local par l'appelant.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LevelUpLabels {
    pub title: LocalizedText,
    pub level_template: LocalizedText,
    pub level_generic_template: LocalizedText,
    pub level_number: LocalizedText,
    pub share: LocalizedText,
    pub continue_label: LocalizedText,
    pub empty_unlocks: LocalizedText,
    pub share_error: LocalizedText,
}

/// Élément de déblocage affiché dans l'un des emplacements de fiche.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnlockItem {
    pub label: LocalizedText,
    pub icon: Option<String>,
}

impl UnlockItem {
    pub fn new(label: LocalizedText) -> Self {
        Self { label, icon: None }
    }
}

/// Résumé VIP optionnel (aucune valeur inventée si absent).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VipSummary {
    pub title: LocalizedText,
    pub progress: LocalizedText,
    pub value: Option<u32>,
}

/// Données d'affichage fournies par l'appelant (état de `reborn-core` ou
/// données de test). Aucune règle de progression n'est recalculée ici.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LevelUpModel {
    pub level_before: u32,
    pub level_after: u32,
    pub labels: LevelUpLabels,
    pub unlocks: Vec<UnlockItem>,
    pub vip: Option<VipSummary>,
    pub share_enabled: bool,
}

impl LevelUpModel {
    pub fn new(level_before: u32, level_after: u32, labels: LevelUpLabels) -> Self {
        Self {
            level_before,
            level_after,
            labels,
            unlocks: Vec::new(),
            vip: None,
            share_enabled: true,
        }
    }

    /// Titre de niveau formaté : gabarit spécifique, sinon gabarit générique,
    /// sinon libellé « numéro » + niveau, sinon marque neutre.
    pub fn level_heading(&self) -> String {
        if self.labels.level_template.has_text() {
            return format_level(self.labels.level_template.display(), self.level_after);
        }
        if self.labels.level_generic_template.has_text() {
            return format_level(
                self.labels.level_generic_template.display(),
                self.level_after,
            );
        }
        if self.labels.level_number.has_text() {
            return format_level(self.labels.level_number.display(), self.level_after);
        }
        MISSING_MARK.to_string()
    }

    pub fn title(&self) -> &str {
        self.labels.title.display()
    }

    pub fn continue_label(&self) -> &str {
        self.labels.continue_label.display()
    }

    pub fn share_label(&self) -> &str {
        self.labels.share.display()
    }
}

// =====================================================================
// Mise en page dérivée des fiches (repère logique 640)
// =====================================================================

/// Rectangle en pixels du canevas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RectF {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl RectF {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x <= self.x + self.w && y >= self.y && y <= self.y + self.h
    }
}

/// Emplacement de déblocage extrait des fiches texte de la table
/// `UnlockLabels` (`0x165a418`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnlockSlot {
    pub x: i16,
    pub y: i16,
    pub w: i16,
    pub h: i16,
}

/// Mise en page des déblocages. Si les fiches locales sont absentes, la
/// grille de repli est calculée depuis la taille du canevas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LevelUpLayout {
    pub slots: Vec<UnlockSlot>,
}

impl LevelUpLayout {
    pub fn fallback() -> Self {
        Self { slots: Vec::new() }
    }

    /// Extrait les emplacements des fiches texte visibles de la table
    /// `UnlockLabels` (`0x165a418`). La première rangée (y croissant) donne
    /// les colonnes ; au-delà la grille de repli est utilisée.
    pub fn from_fiches(fiches: &[PanelFiche]) -> Self {
        let slots = unlock_slots_for_indices(fiches);
        if slots.is_empty() {
            Self::fallback()
        } else {
            Self { slots }
        }
    }

    fn slot_count(&self) -> usize {
        if self.slots.is_empty() {
            7
        } else {
            self.slots.len().min(7)
        }
    }
}

/// Emplacements des déblocages, fondés sur les indices de fiche (source de
/// vérité pour le sous-dispatch). La rangée la plus fournie de la table
/// `UnlockLabels` est retenue (à égalité, la plus haute).
pub fn unlock_slots_for_indices(fiches: &[PanelFiche]) -> Vec<UnlockSlot> {
    let mut rows: Vec<(i16, usize)> = Vec::new();
    for (index, fiche) in fiches.iter().enumerate() {
        if sub_dispatch(index) != Some(SubDispatch::UnlockLabels) {
            continue;
        }
        if !matches!(fiche.kind, FicheKind::Text) || !fiche.visible {
            continue;
        }
        if fiche.y < 0 || fiche.y > LOGICAL_HEIGHT as i16 {
            continue;
        }
        if let Some(entry) = rows.iter_mut().find(|(y, _)| *y == fiche.y) {
            entry.1 += 1;
        } else {
            rows.push((fiche.y, 1));
        }
    }
    rows.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let Some(&(row_y, _)) = rows.first() else {
        return Vec::new();
    };
    let mut slots: Vec<UnlockSlot> = fiches
        .iter()
        .enumerate()
        .filter(|(index, f)| {
            sub_dispatch(*index) == Some(SubDispatch::UnlockLabels)
                && matches!(f.kind, FicheKind::Text)
                && f.visible
                && f.y == row_y
        })
        .map(|(_, f)| UnlockSlot {
            x: f.x,
            y: f.y,
            w: f.image_or_w.max(1),
            h: f.frame_or_h.max(1),
        })
        .collect();
    slots.sort_by_key(|s| s.x);
    slots
}

fn layout_from_indices(fiches: &[PanelFiche]) -> LevelUpLayout {
    let slots = unlock_slots_for_indices(fiches);
    if slots.is_empty() {
        LevelUpLayout::fallback()
    } else {
        LevelUpLayout { slots }
    }
}

// =====================================================================
// Commandes de dessin (indépendantes du moteur de rendu)
// =====================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonId {
    Continue,
    Share,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawKind {
    Panel,
    Title,
    Level,
    UnlockLabel,
    UnlockIcon,
    EmptyNotice,
    Vip,
    Button,
}

/// Commande de dessin neutre que l'appelant convertit en appels `Ui` /
/// `ui_reborn` ou en commandes de test.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawCmd {
    pub kind: DrawKind,
    pub rect: RectF,
    pub text: Option<String>,
    pub icon: Option<String>,
    pub target: Option<ButtonId>,
    pub enabled: bool,
    pub pressed: bool,
    pub focused: bool,
}

/// Bornes (en pixels du canevas) des deux boutons du panneau.
pub fn button_rects(width: f32, height: f32) -> (RectF, RectF) {
    let y = height * 0.80;
    let h = (height * 0.13).max(1.0);
    let w = (width * 0.34).max(1.0);
    let share = RectF {
        x: width * 0.10,
        y,
        w,
        h,
    };
    let cont = RectF {
        x: width * 0.56,
        y,
        w,
        h,
    };
    (share, cont)
}

impl LevelUpLayout {
    fn slot_rect(&self, index: usize, width: f32, height: f32) -> RectF {
        let scale = if height > 0.0 {
            height / LOGICAL_HEIGHT
        } else {
            1.0
        };
        if let Some(slot) = self.slots.get(index) {
            return RectF {
                x: slot.x as f32 * scale,
                y: slot.y as f32 * scale,
                w: (slot.w as f32 * scale).max(1.0),
                h: (slot.h as f32 * scale).max(1.0),
            };
        }
        let cols = 7.0f32;
        let gap = width * 0.02;
        let cell_w = (width * 0.92 - gap * (cols - 1.0)) / cols;
        let x = width * 0.04 + index as f32 * (cell_w + gap);
        RectF {
            x,
            y: height * 0.40,
            w: cell_w.max(1.0),
            h: (height * 0.12).max(1.0),
        }
    }
}

// =====================================================================
// Interactions (souris/tactile, partage simulé, interruption)
// =====================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerEvent {
    Down,
    Move,
    Up,
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    None,
    Close,
    Share,
    Shared,
    ShareFailed,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PointerOutcome {
    pub consumed: bool,
    pub action: Option<Action>,
}

/// Service de partage simulé : aucune implémentation réseau n'est fournie.
pub trait ShareService {
    fn share_level(&mut self, level: u32) -> Result<(), String>;
}

/// État interactif du panneau.
#[derive(Clone, Debug)]
pub struct LevelUpScreen {
    model: LevelUpModel,
    layout: LevelUpLayout,
    pressed: Option<ButtonId>,
    down: Option<(f32, f32)>,
    focus: Option<ButtonId>,
    suspended: bool,
    finished: bool,
    share_error: bool,
}

impl LevelUpScreen {
    /// Un écran indépendant par événement fourni, sans déduire de bonus.
    /// L'appelant avance uniquement sur Close.
    pub fn from_events<'a>(
        events: &'a [reborn_core::progression::LevelUp],
        labels: &'a LevelUpLabels,
    ) -> impl Iterator<Item = Self> + 'a {
        events.iter().map(move |event| {
            Self::new(LevelUpModel::new(
                event.from_level,
                event.to_level,
                labels.clone(),
            ))
        })
    }

    pub fn new(model: LevelUpModel) -> Self {
        Self {
            model,
            layout: LevelUpLayout::fallback(),
            pressed: None,
            down: None,
            focus: None,
            suspended: false,
            finished: false,
            share_error: false,
        }
    }

    /// Construit l'écran avec les fiches locales pour la mise en page.
    pub fn with_fiches(model: LevelUpModel, fiches: &[PanelFiche]) -> Self {
        let mut screen = Self::new(model);
        screen.layout = layout_from_indices(fiches);
        screen
    }

    pub fn model(&self) -> &LevelUpModel {
        &self.model
    }

    pub fn layout(&self) -> &LevelUpLayout {
        &self.layout
    }

    pub fn is_finished(&self) -> bool {
        self.finished
    }

    pub fn is_suspended(&self) -> bool {
        self.suspended
    }

    pub fn share_error(&self) -> bool {
        self.share_error
    }

    pub fn focus(&self) -> Option<ButtonId> {
        self.focus
    }

    fn button_at(&self, x: f32, y: f32, width: f32, height: f32) -> Option<ButtonId> {
        let (share, cont) = button_rects(width, height);
        if self.model.share_enabled && share.contains(x, y) {
            Some(ButtonId::Share)
        } else if cont.contains(x, y) {
            Some(ButtonId::Continue)
        } else {
            None
        }
    }

    /// Interruption : annule tout appui en cours et gèle les activations.
    pub fn suspend(&mut self) {
        self.suspended = true;
        self.pressed = None;
        self.down = None;
    }

    /// Reprise : l'état reste stable, aucun appui n'est rejoué.
    pub fn resume(&mut self) {
        self.suspended = false;
    }

    /// Retour/Échap : ferme le panneau sans partager.
    pub fn back(&mut self) -> PointerOutcome {
        self.pressed = None;
        self.down = None;
        if self.finished || self.suspended {
            return PointerOutcome {
                consumed: true,
                action: None,
            };
        }
        self.finished = true;
        PointerOutcome {
            consumed: true,
            action: Some(Action::Close),
        }
    }

    /// Traite un événement pointeur. L'action de partage est renvoyée à
    /// l'appelant (`Action::Share`) pour exécution via `ShareService`.
    pub fn pointer(
        &mut self,
        event: PointerEvent,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    ) -> PointerOutcome {
        if self.finished || self.suspended {
            return PointerOutcome {
                consumed: true,
                action: None,
            };
        }
        match event {
            PointerEvent::Down => {
                let target = self.button_at(x, y, width, height);
                self.focus = target;
                self.pressed = target;
                self.down = target.map(|_| (x, y));
                PointerOutcome {
                    consumed: true,
                    action: None,
                }
            }
            PointerEvent::Move => {
                if let (Some((dx, dy)), Some(_)) = (self.down, self.pressed) {
                    if (x - dx).abs() > DRAG_THRESHOLD || (y - dy).abs() > DRAG_THRESHOLD {
                        self.pressed = None;
                    }
                }
                PointerOutcome {
                    consumed: true,
                    action: None,
                }
            }
            PointerEvent::Up => {
                let pressed = self.pressed.take();
                self.down = None;
                let Some(button) = pressed else {
                    return PointerOutcome {
                        consumed: true,
                        action: None,
                    };
                };
                if self.button_at(x, y, width, height) != Some(button) {
                    return PointerOutcome {
                        consumed: true,
                        action: None,
                    };
                }
                match button {
                    ButtonId::Share => PointerOutcome {
                        consumed: true,
                        action: Some(Action::Share),
                    },
                    ButtonId::Continue => {
                        self.finished = true;
                        PointerOutcome {
                            consumed: true,
                            action: Some(Action::Close),
                        }
                    }
                }
            }
            PointerEvent::Cancel => {
                self.pressed = None;
                self.down = None;
                PointerOutcome {
                    consumed: true,
                    action: None,
                }
            }
        }
    }

    /// Traite un pointeur puis exécute un partage simulé si demandé.
    /// Une seule activation par geste : l'appui est consommé au `Up`.
    pub fn pointer_with_share<S: ShareService>(
        &mut self,
        event: PointerEvent,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        service: &mut S,
    ) -> PointerOutcome {
        let outcome = self.pointer(event, x, y, width, height);
        if outcome.action != Some(Action::Share) {
            return outcome;
        }
        self.share_error = false;
        let level = self.model.level_after;
        match service.share_level(level) {
            Ok(()) => PointerOutcome {
                consumed: true,
                action: Some(Action::Shared),
            },
            Err(_) => {
                self.share_error = true;
                PointerOutcome {
                    consumed: true,
                    action: Some(Action::ShareFailed),
                }
            }
        }
    }

    /// Produit les commandes de dessin du panneau. Sans données de déblocage,
    /// un avis de repli local est émis (jamais de clé brute).
    pub fn draw(&self, width: f32, height: f32) -> Vec<DrawCmd> {
        if self.finished {
            return Vec::new();
        }
        let mut cmds = Vec::new();
        cmds.push(DrawCmd {
            kind: DrawKind::Panel,
            rect: RectF {
                x: 0.0,
                y: 0.0,
                w: width,
                h: height,
            },
            text: None,
            icon: None,
            target: None,
            enabled: true,
            pressed: false,
            focused: false,
        });
        cmds.push(DrawCmd {
            kind: DrawKind::Title,
            rect: RectF {
                x: width * 0.06,
                y: height * 0.08,
                w: width * 0.88,
                h: height * 0.12,
            },
            text: Some(self.model.title().to_string()),
            icon: None,
            target: None,
            enabled: true,
            pressed: false,
            focused: false,
        });
        cmds.push(DrawCmd {
            kind: DrawKind::Level,
            rect: RectF {
                x: width * 0.06,
                y: height * 0.21,
                w: width * 0.88,
                h: height * 0.10,
            },
            text: Some(self.model.level_heading()),
            icon: None,
            target: None,
            enabled: true,
            pressed: false,
            focused: false,
        });
        if let Some(vip) = &self.model.vip {
            let mut text = vip.title.display().to_string();
            let progress = vip.progress.display();
            if progress != MISSING_MARK {
                text.push_str(" — ");
                text.push_str(progress);
            }
            if let Some(value) = vip.value {
                text.push_str(": ");
                text.push_str(&value.to_string());
            }
            cmds.push(DrawCmd {
                kind: DrawKind::Vip,
                rect: RectF {
                    x: width * 0.06,
                    y: height * 0.31,
                    w: width * 0.88,
                    h: height * 0.07,
                },
                text: Some(text),
                icon: None,
                target: None,
                enabled: true,
                pressed: false,
                focused: false,
            });
        }
        if self.model.unlocks.is_empty() {
            cmds.push(DrawCmd {
                kind: DrawKind::EmptyNotice,
                rect: RectF {
                    x: width * 0.06,
                    y: height * 0.42,
                    w: width * 0.88,
                    h: height * 0.12,
                },
                text: Some(self.model.labels.empty_unlocks.display().to_string()),
                icon: None,
                target: None,
                enabled: true,
                pressed: false,
                focused: false,
            });
        } else {
            let max_slots = self.layout.slot_count();
            for (index, item) in self.model.unlocks.iter().take(max_slots).enumerate() {
                let rect = self.layout.slot_rect(index, width, height);
                if let Some(icon) = &item.icon {
                    cmds.push(DrawCmd {
                        kind: DrawKind::UnlockIcon,
                        rect,
                        text: None,
                        icon: Some(icon.clone()),
                        target: None,
                        enabled: true,
                        pressed: false,
                        focused: false,
                    });
                }
                cmds.push(DrawCmd {
                    kind: DrawKind::UnlockLabel,
                    rect,
                    text: Some(item.label.display().to_string()),
                    icon: None,
                    target: None,
                    enabled: true,
                    pressed: false,
                    focused: false,
                });
            }
        }
        if self.share_error {
            let rect = RectF {
                x: width * 0.54,
                y: height * 0.72,
                w: width * 0.36,
                h: height * 0.06,
            };
            cmds.push(DrawCmd {
                kind: DrawKind::EmptyNotice,
                rect,
                text: Some(self.model.labels.share_error.display().to_string()),
                icon: None,
                target: None,
                enabled: true,
                pressed: false,
                focused: false,
            });
        }
        let (share_rect, cont_rect) = button_rects(width, height);
        for (target, rect, label, enabled) in [
            (
                ButtonId::Share,
                share_rect,
                self.model.share_label(),
                self.model.share_enabled,
            ),
            (
                ButtonId::Continue,
                cont_rect,
                self.model.continue_label(),
                true,
            ),
        ] {
            cmds.push(DrawCmd {
                kind: DrawKind::Button,
                rect,
                text: Some(label.to_string()),
                icon: None,
                target: Some(target),
                enabled,
                pressed: self.pressed == Some(target),
                focused: self.focus == Some(target),
            });
        }
        cmds
    }
}

/// Convertit un emplacement logique (repère 640) en pixels du canevas.
pub fn logical_to_pixels(x: i16, y: i16, _width: f32, height: f32) -> (f32, f32) {
    let scale = if height > 0.0 {
        height / LOGICAL_HEIGHT
    } else {
        1.0
    };
    (x as f32 * scale, y as f32 * scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels() -> LevelUpLabels {
        LevelUpLabels {
            title: LocalizedText::resolved("Unlocked"),
            level_template: LocalizedText::resolved("Level %i"),
            level_generic_template: LocalizedText::resolved("Generic level %i"),
            level_number: LocalizedText::resolved("Level"),
            share: LocalizedText::resolved("Share"),
            continue_label: LocalizedText::resolved("Continue"),
            empty_unlocks: LocalizedText::with_fallback("test.empty", None, "No unlocks"),
            share_error: LocalizedText::with_fallback("test.share.error", None, "Share failed"),
        }
    }

    fn base_fiche(kind: FicheKind, id: i16) -> PanelFiche {
        PanelFiche {
            kind,
            id,
            x: 0,
            y: 0,
            extra_words: 25,
            image_or_w: 10,
            frame_or_h: 10,
            anim_or_state: 0,
            flags_i8: 0,
            handlers: 0,
            visible: true,
            touch: false,
            variant: 0,
            rank: 0,
            scale_flags: 0,
        }
    }

    fn synthetic_fiches() -> Vec<PanelFiche> {
        let text_indices = [
            1usize, 2, 3, 11, 13, 16, 18, 20, 22, 23, 24, 25, 47, 48, 49, 50, 51, 52, 53, 54, 55,
            56, 57, 58, 59, 60, 61, 73,
        ];
        let slot_indices = [47usize, 49, 51, 53, 55, 57, 59];
        let mut fiches = Vec::with_capacity(P11_RECORD_COUNT);
        for index in 0..P11_RECORD_COUNT {
            let mut fiche = if text_indices.contains(&index) {
                let mut f = base_fiche(FicheKind::Text, index as i16 + 1);
                f.extra_words = 11;
                f.image_or_w = 95;
                f.frame_or_h = 28;
                f
            } else {
                base_fiche(FicheKind::Image, index as i16 + 1)
            };
            if let Some(pos) = slot_indices.iter().position(|i| *i == index) {
                fiche.x = 61 + pos as i16 * 124;
                fiche.y = 397;
                fiche.visible = true;
            } else if (47..=61).contains(&index) {
                fiche.visible = index == 61;
                fiche.y = 364;
            }
            fiches.push(fiche);
        }
        fiches
    }

    fn encode_fiche(kind: i16, id: i16, x: i16, y: i16, values: &[i16]) -> Vec<u8> {
        let mut out = Vec::new();
        for word in [kind, id, x, y, values.len() as i16] {
            out.extend_from_slice(&word.to_le_bytes());
        }
        for word in values {
            out.extend_from_slice(&word.to_le_bytes());
        }
        out
    }

    fn nominal_model() -> LevelUpModel {
        LevelUpModel::new(4, 5, labels())
    }

    fn center(rect: RectF) -> (f32, f32) {
        (rect.x + rect.w * 0.5, rect.y + rect.h * 0.5)
    }

    #[test]
    fn consecutive_levels_close_once_without_bonus() {
        let tables = crate::ProgressionTables {
            curve: Some(crate::LevelCurve::from_steps(vec![5, 10]).unwrap()),
            ..Default::default()
        };
        let events = crate::level_up_events(&tables, 1, 3, 7000, 0);
        assert!(crate::level_up_events(&tables, 3, 3, 7001, 0).is_empty());
        for event in &events {
            assert_eq!(event.at_ms, 7000);
            assert!(event.reward.is_none());
            assert!(!crate::level_up_message(event, &tables).contains("VIP"));
        }
        for (w, h) in [(938., 522.), (1168., 730.), (1280., 720.), (1024., 768.)] {
            let mut labels = labels();
            labels.level_template = LocalizedText::resolved("Neu erreichte Erfahrungsstufe %i");
            let mut screens = LevelUpScreen::from_events(&events, &labels);
            for level in [2, 3] {
                let mut screen = screens.next().unwrap();
                assert_eq!(screen.model().level_before, level - 1);
                let heading = format!("Neu erreichte Erfahrungsstufe {level}");
                let draws = screen.draw(w, h);
                assert!(draws.iter().any(|d| d.text.as_ref() == Some(&heading)));
                assert!(!draws.iter().any(|d| d.kind == DrawKind::Vip));
                let (x, y) = center(button_rects(w, h).1);
                assert_eq!(screen.pointer(PointerEvent::Up, x, y, w, h).action, None);
                screen.suspend();
                assert_eq!(screen.back().action, None);
                screen.resume();
                let close = if level == 2 {
                    screen.pointer(PointerEvent::Down, x, y, w, h);
                    screen.pointer(PointerEvent::Up, x, y, w, h)
                } else {
                    screen.back()
                };
                assert_eq!(close.action, Some(Action::Close));
                assert!(screen.draw(w, h).is_empty());
                assert_eq!(screen.back().action, None);
            }
            assert!(screens.next().is_none());
        }
    }

    #[test]
    fn parse_fiches_reads_records_and_rejects_truncation() {
        let mut data = Vec::new();
        data.extend_from_slice(&encode_fiche(1, 24, 480, 319, &[0i16; 25]));
        data.extend_from_slice(&encode_fiche(7, 37, -50, -55, &[1i16; 11]));
        let fiches = parse_fiches(&data).unwrap();
        assert_eq!(fiches.len(), 2);
        assert_eq!(fiches[0].kind, FicheKind::Image);
        assert_eq!(fiches[0].id, 24);
        assert_eq!(fiches[1].kind, FicheKind::Text);
        assert_eq!(fiches[1].x, -50);
        assert!(matches!(
            parse_fiches(&data[..data.len() - 1]),
            Err(PanelDataError::TruncatedRecord)
        ));
        assert!(validate_p11(&fiches).is_err());
        let full = synthetic_fiches();
        assert!(validate_p11(&full).is_ok());
    }

    #[test]
    fn sub_dispatch_matches_the_three_static_tables() {
        assert_eq!(sub_dispatch(0), None);
        assert_eq!(sub_dispatch(1), Some(SubDispatch::Primary));
        assert_eq!(sub_dispatch(25), Some(SubDispatch::Primary));
        assert_eq!(sub_dispatch(26), None);
        assert_eq!(sub_dispatch(47), Some(SubDispatch::UnlockLabels));
        assert_eq!(sub_dispatch(61), Some(SubDispatch::UnlockLabels));
        assert_eq!(sub_dispatch(62), None);
        assert_eq!(sub_dispatch(69), Some(SubDispatch::Actions));
        assert_eq!(sub_dispatch(90), Some(SubDispatch::Actions));
        assert_eq!(sub_dispatch(91), None);
        assert_eq!(SubDispatch::Primary.original_table(), 0x165a3b4);
        assert_eq!(SubDispatch::UnlockLabels.original_table(), 0x165a418);
        assert_eq!(SubDispatch::Actions.original_table(), 0x165a974);
    }

    #[test]
    fn layout_extracts_seven_unlock_slots_from_local_records() {
        let fiches = synthetic_fiches();
        let slots = unlock_slots_for_indices(&fiches);
        assert_eq!(slots.len(), 7);
        assert_eq!(slots[0].y, 397);
        assert!(slots[0].x < slots[6].x);
        let layout = LevelUpLayout::from_fiches(&fiches);
        assert_eq!(layout.slot_count(), 7);
    }

    #[test]
    fn nominal_level_up_renders_title_level_and_continue() {
        let model = nominal_model();
        assert_eq!(model.title(), "Unlocked");
        assert_eq!(model.level_heading(), "Level 5");
        assert_eq!(model.continue_label(), "Continue");
        let screen = LevelUpScreen::with_fiches(model, &synthetic_fiches());
        let cmds = screen.draw(938.0, 522.0);
        let texts: Vec<&str> = cmds.iter().filter_map(|c| c.text.as_deref()).collect();
        assert!(texts.contains(&"Unlocked"));
        assert!(texts.contains(&"Level 5"));
        assert!(texts.contains(&"Continue"));
        assert!(cmds.iter().any(|c| c.kind == DrawKind::EmptyNotice));
        let (_, cont) = button_rects(938.0, 522.0);
        assert!(cmds
            .iter()
            .any(|c| c.target == Some(ButtonId::Continue) && c.rect == cont));
    }

    #[test]
    fn unlock_item_uses_resolved_label_from_injected_data() {
        let mut model = nominal_model();
        model.unlocks.push(UnlockItem {
            label: LocalizedText::new("test.tool.shop.key", Some("Shop".into())),
            icon: Some("test.icon.shop".into()),
        });
        let screen = LevelUpScreen::with_fiches(model, &synthetic_fiches());
        let cmds = screen.draw(938.0, 522.0);
        let labels: Vec<&str> = cmds
            .iter()
            .filter(|c| c.kind == DrawKind::UnlockLabel)
            .filter_map(|c| c.text.as_deref())
            .collect();
        assert_eq!(labels, vec!["Shop"]);
        assert!(
            cmds.iter()
                .any(|c| c.kind == DrawKind::UnlockIcon
                    && c.icon.as_deref() == Some("test.icon.shop"))
        );
        assert!(!cmds
            .iter()
            .filter_map(|c| c.text.as_deref())
            .any(|t| t.contains("test.tool.shop.key")));
    }

    struct MockShare {
        calls: Vec<u32>,
        fail: bool,
    }

    impl ShareService for MockShare {
        fn share_level(&mut self, level: u32) -> Result<(), String> {
            self.calls.push(level);
            if self.fail {
                Err("refused".into())
            } else {
                Ok(())
            }
        }
    }

    #[test]
    fn share_button_triggers_simulated_service_once_per_gesture() {
        let screen_model = nominal_model();
        let mut screen = LevelUpScreen::new(screen_model);
        let (share, _) = button_rects(938.0, 522.0);
        let (x, y) = center(share);
        let mut mock = MockShare {
            calls: Vec::new(),
            fail: false,
        };
        let down = screen.pointer_with_share(PointerEvent::Down, x, y, 938.0, 522.0, &mut mock);
        assert_eq!(down.action, None);
        assert!(mock.calls.is_empty());
        let up = screen.pointer_with_share(PointerEvent::Up, x, y, 938.0, 522.0, &mut mock);
        assert_eq!(up.action, Some(Action::Shared));
        assert_eq!(mock.calls, vec![5]);
        assert!(!screen.is_finished());
        let second = screen.pointer_with_share(PointerEvent::Up, x, y, 938.0, 522.0, &mut mock);
        assert_eq!(second.action, None);
        assert_eq!(mock.calls, vec![5]);
    }

    #[test]
    fn share_failure_keeps_panel_open_and_shows_fallback() {
        let mut screen = LevelUpScreen::new(nominal_model());
        let (share, _) = button_rects(938.0, 522.0);
        let (x, y) = center(share);
        let mut mock = MockShare {
            calls: Vec::new(),
            fail: true,
        };
        screen.pointer_with_share(PointerEvent::Down, x, y, 938.0, 522.0, &mut mock);
        let up = screen.pointer_with_share(PointerEvent::Up, x, y, 938.0, 522.0, &mut mock);
        assert_eq!(up.action, Some(Action::ShareFailed));
        assert!(screen.share_error());
        assert!(!screen.is_finished());
        let texts: Vec<String> = screen
            .draw(938.0, 522.0)
            .into_iter()
            .filter_map(|c| c.text)
            .collect();
        assert!(texts.iter().any(|t| t == "Share failed"));
        assert!(!texts.iter().any(|t| t.contains("test.share.error")));
    }

    #[test]
    fn continue_and_back_close_and_restore_window_stack() {
        let before = nominal_model();
        let mut screen = LevelUpScreen::new(before.clone());
        let mut stack = vec!["hud"];
        stack.push("levelup");
        let cont = center(button_rects(938.0, 522.0).1);
        screen.pointer(PointerEvent::Down, cont.0, cont.1, 938.0, 522.0);
        let up = screen.pointer(PointerEvent::Up, cont.0, cont.1, 938.0, 522.0);
        assert_eq!(up.action, Some(Action::Close));
        assert!(screen.is_finished());
        assert_eq!(stack.pop(), Some("levelup"));
        assert_eq!(stack, vec!["hud"]);
        assert_eq!(screen.model(), &before);
        let again = screen.pointer(PointerEvent::Down, cont.0, cont.1, 938.0, 522.0);
        assert_eq!(again.action, None);
        assert_eq!(screen.back().action, None);
    }

    #[test]
    fn empty_unlock_data_renders_readable_fallback_without_raw_key() {
        let mut model = nominal_model();
        model.labels.title = LocalizedText::new("test.title.raw", None);
        model.labels.continue_label = LocalizedText::new("test.continue.raw", None);
        model.labels.share = LocalizedText::new("test.share.raw", None);
        model.labels.empty_unlocks =
            LocalizedText::with_fallback("test.empty.raw", None, "données absentes");
        let screen = LevelUpScreen::new(model);
        let cmds = screen.draw(0.0, 0.0);
        let texts: Vec<&str> = cmds.iter().filter_map(|c| c.text.as_deref()).collect();
        assert!(!texts.iter().any(|t| t.contains("raw")));
        assert!(texts.contains(&"données absentes"));
        assert!(texts.iter().any(|t| *t == MISSING_MARK));
    }

    #[test]
    fn press_inside_release_outside_cancels_and_drag_cancels() {
        let mut screen = LevelUpScreen::new(nominal_model());
        let (_, cont) = button_rects(938.0, 522.0);
        let (x, y) = center(cont);
        screen.pointer(PointerEvent::Down, x, y, 938.0, 522.0);
        let out = screen.pointer(PointerEvent::Up, x + cont.w, y, 938.0, 522.0);
        assert_eq!(out.action, None);
        assert!(!screen.is_finished());
        screen.pointer(PointerEvent::Down, x, y, 938.0, 522.0);
        screen.pointer(
            PointerEvent::Move,
            x + DRAG_THRESHOLD + 1.0,
            y,
            938.0,
            522.0,
        );
        let up = screen.pointer(PointerEvent::Up, x, y, 938.0, 522.0);
        assert_eq!(up.action, None);
        assert!(!screen.is_finished());
    }

    #[test]
    fn interruption_suspends_without_double_activation() {
        let mut screen = LevelUpScreen::new(nominal_model());
        let (_, cont) = button_rects(938.0, 522.0);
        let (x, y) = center(cont);
        screen.pointer(PointerEvent::Down, x, y, 938.0, 522.0);
        screen.suspend();
        assert!(screen.is_suspended());
        let while_suspended = screen.pointer(PointerEvent::Up, x, y, 938.0, 522.0);
        assert_eq!(while_suspended.action, None);
        screen.resume();
        let after_resume = screen.pointer(PointerEvent::Up, x, y, 938.0, 522.0);
        assert_eq!(after_resume.action, None);
        assert!(!screen.is_finished());
        screen.pointer(PointerEvent::Down, x, y, 938.0, 522.0);
        let up = screen.pointer(PointerEvent::Up, x, y, 938.0, 522.0);
        assert_eq!(up.action, Some(Action::Close));
        assert!(screen.is_finished());
    }

    #[test]
    fn pointer_cancel_prevents_activation() {
        let mut screen = LevelUpScreen::new(nominal_model());
        let (_, cont) = button_rects(938.0, 522.0);
        let (x, y) = center(cont);
        screen.pointer(PointerEvent::Down, x, y, 938.0, 522.0);
        screen.pointer(PointerEvent::Cancel, x, y, 938.0, 522.0);
        let up = screen.pointer(PointerEvent::Up, x, y, 938.0, 522.0);
        assert_eq!(up.action, None);
        assert!(!screen.is_finished());
    }

    #[test]
    fn format_and_fallback_templates() {
        assert_eq!(format_level("Level %i", 7), "Level 7");
        assert_eq!(format_level("N %d", 3), "N 3");
        assert_eq!(format_level("N {}", 26), "N 26");
        assert_eq!(format_level("Level", 4), "Level");
        assert_eq!(LocalizedText::new("raw.key", None).display(), MISSING_MARK);
        assert_eq!(format_level(MISSING_MARK, 4), MISSING_MARK);
        let mut model = nominal_model();
        model.labels.level_template = LocalizedText::new("raw.level", None);
        assert_eq!(model.level_heading(), "Generic level 5");
        model.labels.level_generic_template = LocalizedText::new("raw.generic", None);
        assert_eq!(model.level_heading(), "Level");
        model.labels.level_number = LocalizedText::new("raw.number", None);
        assert_eq!(model.level_heading(), MISSING_MARK);
    }

    #[test]
    fn vip_summary_is_optional_and_never_invented() {
        let mut model = nominal_model();
        let screen = LevelUpScreen::new(model.clone());
        assert!(!screen
            .draw(938.0, 522.0)
            .iter()
            .any(|c| c.kind == DrawKind::Vip));
        model.vip = Some(VipSummary {
            title: LocalizedText::resolved("VIP"),
            progress: LocalizedText::resolved("Progress"),
            value: Some(3),
        });
        let screen = LevelUpScreen::new(model);
        let texts: Vec<String> = screen
            .draw(938.0, 522.0)
            .into_iter()
            .filter(|c| c.kind == DrawKind::Vip)
            .filter_map(|c| c.text)
            .collect();
        assert_eq!(texts, vec!["VIP — Progress: 3"]);
    }
}
