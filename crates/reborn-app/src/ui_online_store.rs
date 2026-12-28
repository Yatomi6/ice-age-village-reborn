//! C72-02 — Boutique en ligne P=29 (achats réels / acorns), module autonome.
//!
//! Modèle pur du parcours de consultation : aucun rendu, aucun réseau, aucun
//! paiement réel, aucune dépendance externe. Le catalogue, les libellés
//! localisés et le service de paiement sont **injectés** par l'appelant
//! (`main.rs` au lot d'intégration) ; ce module ne touche jamais au système
//! de fichiers.
//!
//! # Provenance et confiance
//!
//! - Panneau `P=29` (`0x1d`), ouvert par `497640(ui, 0x1d, 0, 1)` :
//!   `research/64-ui-panneaux.md`, `docs/progress/ui-c72.md` (confiance
//!   élevée).
//! - Boutons **18** et **22** de `P=30` (« Collections ») : le bouton 18 pose
//!   `457600()+0x294 = 0`, le bouton 22 pose `= 1`, puis ouvre `P=29` avec le
//!   cue audio `online_store` (`research/73-panneau-p30.md` §7.2 et §10,
//!   confiance élevée sur le mécanisme).
//! - `4ce0c4(ui, mode)` pose `ui+0xab0 = mode`, place `ui+0x7f0` sur la liste
//!   `ui+0x2f8` (mode 0) ou `ui+0x310` (mode 1) puis ouvre `P=29` : deux
//!   catalogues distincts, un par mode/onglet (`research/73-panneau-p30.md`
//!   §7.2, confiance élevée sur le mécanisme, **moyenne** sur la sémantique
//!   « argent réel » / « acorns publicitaires »).
//! - Bloc `P=29` de l'asset `19` : **70 fiches** (41 images, 29 textes
//!   relues en lecture seule au cache local). La grille d'offres occupe
//!   **12 emplacements** (4 lignes × 3 colonnes) : fiches `29..40` = boutons
//!   d'offre (type 1, `handlers = 1`, `visible = 0` à l'ouverture), fiches
//!   `41..52` = libellés texte (type 7, rectangle `x,y,w,h`). La table de
//!   sous-dispatch `0x1659f0c` (29 entrées, `w25 = 0x29..0x45`) ne route que
//!   ces 12 libellés et 4 textes d'en-tête (`57, 60, 66, 69`) ; les autres
//!   entrées pointent l'épilogue (`docs/progress/ui-c72.md`, élevée).
//! - Le champ `0x294` est restauré à la fermeture de la boutique pour rendre
//!   `P=30` dans son état d'origine (exigence de la fiche C72-02 ; le
//!   mécanisme exact côté original n'a pas été relu → confiance moyenne).
//! - Aucune clé `.LANG`, aucun prix, aucun libellé propriétaire n'est codé
//!   ici : tout arrive par `StoreCatalog` / `StoreLabels` (cache local en
//!   lecture seule côté appelant, données synthétiques dans les tests).
//! - Le seuil de glissement `DRAG_THRESHOLD` est une convention client
//!   (comme `ui_reborn::DRAG_THRESHOLD`), **aucune constante originale**.

/// Identifiant de panneau `P=29` (`0x1d`), boutique en ligne.
pub const PANEL_ONLINE_STORE: u8 = 29;
/// Panneau précédent (`P=30`, « Collections »), restauré à la fermeture.
pub const PANEL_COLLECTIONS: u8 = 30;
/// Champ `457600()+0x294` : onglet d'entrée transmis par les boutons 18/22.
pub const ENTRY_FLAG_ID: &str = "457600()+0x294";
/// Cue audio posé à l'ouverture par les boutons 18/22 (research/73 §10).
pub const AUDIO_CUE_ONLINE_STORE: &str = "online_store";

/// Grille d'offres : 4 lignes × 3 colonnes = 12 emplacements (fiches 29..40).
pub const GRID_ROWS: usize = 4;
pub const GRID_COLS: usize = 3;
pub const GRID_SLOTS: usize = GRID_ROWS * GRID_COLS;

/// Nombre de fiches du bloc `P=29` de l'asset 19 (41 images, 29 textes).
pub const PANEL_FICHE_COUNT: usize = 70;

/// Seuil de glissement avant annulation d'un appui (px logiques). Convention
/// client, aucune constante originale (confiance basse).
pub const DRAG_THRESHOLD: f32 = 10.0;

/// Deux modes/onglets de la boutique, transmis par `ui+0xab0`.
///
/// La correspondance mode 0 → achat en argent réel et mode 1 → acorns via
/// offres/publicités est une hypothèse de **confiance moyenne** (clés et
/// appelants de `research/73-panneau-p30.md`) : seul l'index brut `0`/`1`
/// est certain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoreTab {
    /// Mode 0 (`457600()+0x294 = 0`, bouton 18 de P=30).
    RealMoney,
    /// Mode 1 (`457600()+0x294 = 1`, bouton 22 de P=30).
    FreeAcorns,
}

impl StoreTab {
    pub const ALL: [StoreTab; 2] = [StoreTab::RealMoney, StoreTab::FreeAcorns];

    /// Convertit la valeur brute du champ `0x294` (0 ou 1 seulement).
    pub fn from_mode_flag(raw: i32) -> Option<StoreTab> {
        match raw {
            0 => Some(StoreTab::RealMoney),
            1 => Some(StoreTab::FreeAcorns),
            _ => None,
        }
    }

    /// Valeur écrite dans `457600()+0x294` par le bouton d'origine.
    pub fn mode_flag(self) -> i32 {
        match self {
            StoreTab::RealMoney => 0,
            StoreTab::FreeAcorns => 1,
        }
    }

    pub fn index(self) -> usize {
        match self {
            StoreTab::RealMoney => 0,
            StoreTab::FreeAcorns => 1,
        }
    }

    pub fn from_index(index: usize) -> Option<StoreTab> {
        StoreTab::ALL.get(index).copied()
    }

    /// Devise traitée par cet onglet. La séparation est structurelle : une
    /// offre de l'onglet argent réel ne peut jamais être payée en acorns et
    /// réciproquement.
    pub fn currency(self) -> Currency {
        match self {
            StoreTab::RealMoney => Currency::RealMoney,
            StoreTab::FreeAcorns => Currency::Acorns,
        }
    }
}

/// Devises distinctes de la boutique. Aucun montant numérique n'est inventé
/// ici : les prix restent des libellés injectés par le cache local.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Currency {
    /// Argent réel (onglet mode 0, `RealMoney`).
    RealMoney,
    /// Acorns publicitaires (onglet mode 1, `FreeAcorns`).
    Acorns,
}

// =====================================================================
// Décodage de la grille d'offres depuis les fiches (format asset 19)
// =====================================================================

/// Rectangle d'un emplacement d'offre, en coordonnées logiques du panneau.
/// Les valeurs proviennent des fiches texte 41..52 (champs `+0x04/+0x06`
/// `x/y` et `+0x0a/+0x0c` `w/h` pour un type 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GridCell {
    pub slot: usize,
    pub row: usize,
    pub col: usize,
    pub x: i16,
    pub y: i16,
    pub w: i16,
    pub h: i16,
}

impl GridCell {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        let left = f32::from(self.x);
        let top = f32::from(self.y);
        let right = left + f32::from(self.w);
        let bottom = top + f32::from(self.h);
        x >= left && x <= right && y >= top && y <= bottom
    }
}

/// Disposition décodée des 12 emplacements d'offres.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GridLayout {
    cells: Vec<GridCell>,
}

impl GridLayout {
    /// Construit une disposition à partir de cellules déjà décodées, ou
    /// `None` si la forme n'est pas 4×3 complète et sans doublon.
    pub fn from_cells(mut cells: Vec<GridCell>) -> Option<GridLayout> {
        if cells.len() != GRID_SLOTS {
            return None;
        }
        cells.sort_by_key(|c| (c.row, c.col));
        let mut seen = [false; GRID_SLOTS];
        for (i, cell) in cells.iter().enumerate() {
            if cell.row >= GRID_ROWS || cell.col >= GRID_COLS {
                return None;
            }
            if cell.slot != i {
                return None;
            }
            if seen[cell.slot] {
                return None;
            }
            seen[cell.slot] = true;
        }
        Some(GridLayout { cells })
    }

    pub fn empty() -> GridLayout {
        GridLayout { cells: Vec::new() }
    }

    pub fn cells(&self) -> &[GridCell] {
        &self.cells
    }

    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// Emplacement contenant le point `(x, y)` (bornes incluses).
    pub fn hit(&self, x: f32, y: f32) -> Option<usize> {
        self.cells.iter().find(|c| c.contains(x, y)).map(|c| c.slot)
    }

    pub fn cell(&self, slot: usize) -> Option<&GridCell> {
        self.cells.iter().find(|c| c.slot == slot)
    }
}

/// Erreurs de décodage des fiches de panneau.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecodeError {
    /// Suite de fiches tronquée ou longueur incohérente.
    Truncated,
    /// Aucune fiche bouton d'offre trouvée.
    NoOffers,
    /// Nombre d'emplacements d'offre différent de 12.
    SlotCount(usize),
    /// Le libellé associé à un bouton d'offre est introuvable.
    MissingLabel(usize),
    /// La forme de la grille n'est pas exactement 4 lignes × 3 colonnes.
    GridShape,
}

/// Une fiche brute : `kind`, `id`, `x`, `y` puis `k` mots `i16`.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Fiche {
    kind: i16,
    id: i16,
    x: i16,
    y: i16,
    words: Vec<i16>,
}

impl Fiche {
    /// Lit un champ `i16` à l'offset octet documenté (`research/68` §3).
    fn field(&self, byte_offset: usize) -> i16 {
        let idx = byte_offset / 2;
        if idx < 5 {
            return match idx {
                0 => self.kind,
                1 => self.id,
                2 => self.x,
                3 => self.y,
                _ => self.words.len() as i16,
            };
        }
        self.words.get(idx - 5).copied().unwrap_or(0)
    }
}

/// Décode la suite de fiches d'un bloc de panneau (tableau d'`i16` LE :
/// `kind, id, x, y, k` puis `k` mots ; longueur `10 + 2k` octets).
fn decode_fiches(data: &[u8]) -> Result<Vec<Fiche>, DecodeError> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while pos + 10 <= data.len() {
        let word = |o: usize| i16::from_le_bytes([data[pos + o], data[pos + o + 1]]);
        let kind = word(0);
        let id = word(2);
        let x = word(4);
        let y = word(6);
        let k = word(8);
        if k < 0 {
            return Err(DecodeError::Truncated);
        }
        let len = 10 + 2 * k as usize;
        if pos + len > data.len() {
            return Err(DecodeError::Truncated);
        }
        let words: Vec<i16> = (0..k as usize)
            .map(|i| i16::from_le_bytes([data[pos + 10 + i * 2], data[pos + 10 + i * 2 + 1]]))
            .collect();
        out.push(Fiche {
            kind,
            id,
            x,
            y,
            words,
        });
        pos += len;
    }
    if pos != data.len() {
        return Err(DecodeError::Truncated);
    }
    Ok(out)
}

/// Décode la grille d'offres `P=29` à partir des fiches du bloc de panneau.
///
/// Méthode structurelle (aucune donnée de jeu codée en dur) :
/// 1. les boutons d'offre sont les fiches type 1 avec `handlers > 0`
///    (`+0x12`) et `visible == 0` (`+0x14`) — 12 fiches `29..40` dans
///    l'asset réel ;
/// 2. chaque bouton est apparié au rectangle du libellé type 7 (`+0x0e != 0`)
///    qui contient son ancre ;
/// 3. les rectangles distincts donnent 4 lignes × 3 colonnes, numérotées
///    `slot = row * 3 + col` de haut en bas puis de gauche à droite.
pub fn decode_offer_grid(data: &[u8]) -> Result<GridLayout, DecodeError> {
    let fiches = decode_fiches(data)?;
    let buttons: Vec<&Fiche> = fiches
        .iter()
        .filter(|f| f.kind == 1 && f.field(0x12) > 0 && f.field(0x14) == 0)
        .collect();
    if buttons.is_empty() {
        return Err(DecodeError::NoOffers);
    }
    if buttons.len() != GRID_SLOTS {
        return Err(DecodeError::SlotCount(buttons.len()));
    }
    let labels: Vec<&Fiche> = fiches
        .iter()
        .filter(|f| f.kind == 7 && f.field(0x0e) != 0 && f.field(0x0a) > 0 && f.field(0x0c) > 0)
        .collect();

    let mut rects: Vec<(i16, i16, i16, i16)> = Vec::new();
    for (bi, button) in buttons.iter().enumerate() {
        let anchor_x = button.x;
        let anchor_y = button.y;
        let label = labels.iter().find(|l| {
            let left = l.x;
            let top = l.y;
            let right = l.x.saturating_add(l.field(0x0a));
            let bottom = l.y.saturating_add(l.field(0x0c));
            anchor_x >= left && anchor_x <= right && anchor_y >= top && anchor_y <= bottom
        });
        let Some(label) = label else {
            return Err(DecodeError::MissingLabel(bi));
        };
        rects.push((label.x, label.y, label.field(0x0a), label.field(0x0c)));
    }

    let mut ys: Vec<i16> = rects.iter().map(|r| r.1).collect();
    ys.sort_unstable();
    ys.dedup();
    let mut xs: Vec<i16> = rects.iter().map(|r| r.0).collect();
    xs.sort_unstable();
    xs.dedup();
    if ys.len() != GRID_ROWS || xs.len() != GRID_COLS {
        return Err(DecodeError::GridShape);
    }

    let mut cells = Vec::with_capacity(GRID_SLOTS);
    for (x, y, w, h) in rects {
        let row = ys
            .iter()
            .position(|&v| v == y)
            .ok_or(DecodeError::GridShape)?;
        let col = xs
            .iter()
            .position(|&v| v == x)
            .ok_or(DecodeError::GridShape)?;
        cells.push(GridCell {
            slot: row * GRID_COLS + col,
            row,
            col,
            x,
            y,
            w,
            h,
        });
    }
    GridLayout::from_cells(cells).ok_or(DecodeError::GridShape)
}

// =====================================================================
// Données injectées (catalogue, libellés)
// =====================================================================

/// Origine du catalogue : données de jeu (cache local, lecture seule) ou
/// données synthétiques de test. Aucune valeur n'est inventée dans le moteur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatalogSource {
    /// Chargé depuis le cache local en lecture seule (données de jeu).
    GameCache,
    /// Jeu synthétique de test uniquement.
    SyntheticTest,
    /// Catalogue indisponible (cache absent ou non lisible).
    Unavailable,
}

impl CatalogSource {
    pub fn is_synthetic(self) -> bool {
        self == CatalogSource::SyntheticTest
    }

    pub fn is_game_data(self) -> bool {
        self == CatalogSource::GameCache
    }
}

/// Une offre de la boutique. Le libellé et le prix sont **injectés** par
/// l'appelant (déjà résolus depuis `.LANG` / tables locales) ; le modèle ne
/// contient aucune clé brute et n'affiche jamais de clé en repli.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoreOffer {
    /// Identifiant stable de l'offre (clé de catalogue, pas un libellé).
    pub id: String,
    /// Libellé localisé résolu (`None` = libellé absent, à ne pas inventer).
    pub label: Option<String>,
    /// Prix ou action localisés (`None` = non fourni, jamais inventé).
    pub price: Option<String>,
    /// Offre achetable (`false` = grisée/indisponible).
    pub available: bool,
    /// Devise déclarée par l'offre, si le catalogue la précise. `None`
    /// signifie « devise de l'onglet actif » (séparation par défaut).
    pub currency: Option<Currency>,
}

impl StoreOffer {
    pub fn new(id: impl Into<String>) -> StoreOffer {
        StoreOffer {
            id: id.into(),
            label: None,
            price: None,
            available: true,
            currency: None,
        }
    }

    pub fn with_currency(mut self, currency: Currency) -> StoreOffer {
        self.currency = Some(currency);
        self
    }

    /// Devise effective de l'offre dans un onglet donné : la devise déclarée
    /// si présente, sinon celle de l'onglet.
    pub fn resolved_currency(&self, tab: StoreTab) -> Currency {
        self.currency.unwrap_or(tab.currency())
    }

    pub fn with_label(mut self, label: impl Into<String>) -> StoreOffer {
        self.label = Some(label.into());
        self
    }

    pub fn with_price(mut self, price: impl Into<String>) -> StoreOffer {
        self.price = Some(price.into());
        self
    }

    pub fn unavailable(mut self) -> StoreOffer {
        self.available = false;
        self
    }
}

/// Catalogue des deux onglets. Chaque onglet expose au plus `GRID_SLOTS`
/// offres dans la grille (les suivantes seraient hors grille).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoreCatalog {
    source: CatalogSource,
    tabs: [Vec<StoreOffer>; 2],
}

impl StoreCatalog {
    pub fn new(
        source: CatalogSource,
        real_money: Vec<StoreOffer>,
        free_acorns: Vec<StoreOffer>,
    ) -> StoreCatalog {
        StoreCatalog {
            source,
            tabs: [real_money, free_acorns],
        }
    }

    /// Catalogue vide de test (source synthétique, aucune offre).
    pub fn empty_synthetic() -> StoreCatalog {
        StoreCatalog::new(CatalogSource::SyntheticTest, Vec::new(), Vec::new())
    }

    /// Catalogue indisponible (cache absent / non lisible).
    pub fn unavailable() -> StoreCatalog {
        StoreCatalog {
            source: CatalogSource::Unavailable,
            tabs: [Vec::new(), Vec::new()],
        }
    }

    pub fn source(&self) -> CatalogSource {
        self.source
    }

    pub fn is_unavailable(&self) -> bool {
        self.source == CatalogSource::Unavailable
    }

    pub fn offers(&self, tab: StoreTab) -> &[StoreOffer] {
        self.tabs.get(tab.index()).map(Vec::as_slice).unwrap_or(&[])
    }

    /// Offres réellement affichables dans la grille (12 emplacements max).
    pub fn visible_offers(&self, tab: StoreTab) -> &[StoreOffer] {
        let offers = self.offers(tab);
        &offers[..offers.len().min(GRID_SLOTS)]
    }

    pub fn is_empty(&self, tab: StoreTab) -> bool {
        self.visible_offers(tab).is_empty()
    }
}

/// Libellés localisés injectés par l'appelant. Chaque champ est optionnel :
/// un libellé absent reste vide à l'écran, jamais remplacé par une clé brute.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StoreLabels {
    pub empty_catalog: Option<String>,
    pub unavailable: Option<String>,
    pub confirmation: Option<String>,
    pub pending: Option<String>,
    pub complete: Option<String>,
    pub cancelled: Option<String>,
    pub refused: Option<String>,
    pub network_error: Option<String>,
    pub store_error: Option<String>,
}

// =====================================================================
// Service de paiement simulé (aucun achat réel, aucun réseau)
// =====================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaymentError {
    /// Service en échec simulé (hors ligne).
    NoNetwork,
    /// Catalogue ou boutique indisponible.
    StoreUnavailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaymentOutcome {
    /// Session de paiement simulée terminée (aucune monnaie créditée ici).
    Complete,
    /// Session annulée par l'utilisateur ou le service simulé.
    Cancelled,
    /// Refus explicite du service simulé (devise, offre ou fournisseur).
    Refused(PaymentRefusal),
    /// Échec explicite (réseau ou boutique).
    Failed(PaymentError),
}

/// Motif de refus d'une demande de paiement simulée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaymentRefusal {
    /// Un fournisseur non simulé n'est jamais accepté.
    NonSimulatedProvider,
    /// Devise de l'offre différente de celle de l'onglet actif.
    CurrencyMismatch,
    /// Offre indisponible au moment de la confirmation.
    OfferUnavailable,
    /// Boutique indisponible au moment de la confirmation.
    StoreUnavailable,
}

/// Contrat du service de paiement. Les implémentations sont **exclusivement
/// simulées** : aucun appel réseau ni facturation réelle n'est autorisé.
pub trait PaymentService {
    /// Résultat de la session de paiement simulée pour une offre.
    fn purchase(&mut self, offer: &StoreOffer, now_ms: u64) -> PaymentOutcome;

    /// Relecture du catalogue (cache local en lecture seule) : succès ou
    /// erreur réseau simulée.
    fn refresh(&mut self, now_ms: u64) -> Result<(), PaymentError>;

    /// Vrai pour un service simulé (toujours vrai dans ce module).
    fn is_simulated(&self) -> bool {
        true
    }
}

/// Service de paiement simulé déterministe, scriptable pour les tests.
#[derive(Clone, Debug)]
pub struct SimulatedPaymentService {
    scripted: std::collections::VecDeque<PaymentOutcome>,
    default_outcome: PaymentOutcome,
    refresh_scripted: std::collections::VecDeque<Result<(), PaymentError>>,
    default_refresh: Result<(), PaymentError>,
    purchases: u32,
    refreshes: u32,
}

impl SimulatedPaymentService {
    pub fn new(default_outcome: PaymentOutcome) -> SimulatedPaymentService {
        SimulatedPaymentService {
            scripted: std::collections::VecDeque::new(),
            default_outcome,
            refresh_scripted: std::collections::VecDeque::new(),
            default_refresh: Ok(()),
            purchases: 0,
            refreshes: 0,
        }
    }

    pub fn succeeding() -> SimulatedPaymentService {
        SimulatedPaymentService::new(PaymentOutcome::Complete)
    }

    pub fn offline() -> SimulatedPaymentService {
        let mut service =
            SimulatedPaymentService::new(PaymentOutcome::Failed(PaymentError::NoNetwork));
        service.default_refresh = Err(PaymentError::NoNetwork);
        service
    }

    pub fn with_outcomes(mut self, outcomes: impl IntoIterator<Item = PaymentOutcome>) -> Self {
        self.scripted.extend(outcomes);
        self
    }

    pub fn with_refreshes(
        mut self,
        refreshes: impl IntoIterator<Item = Result<(), PaymentError>>,
    ) -> Self {
        self.refresh_scripted.extend(refreshes);
        self
    }

    pub fn purchase_calls(&self) -> u32 {
        self.purchases
    }

    pub fn refresh_calls(&self) -> u32 {
        self.refreshes
    }
}

impl PaymentService for SimulatedPaymentService {
    fn purchase(&mut self, _offer: &StoreOffer, _now_ms: u64) -> PaymentOutcome {
        self.purchases += 1;
        self.scripted.pop_front().unwrap_or(self.default_outcome)
    }

    fn refresh(&mut self, _now_ms: u64) -> Result<(), PaymentError> {
        self.refreshes += 1;
        self.refresh_scripted
            .pop_front()
            .unwrap_or(self.default_refresh)
    }
}

// =====================================================================
// Modèle du panneau (ouverture, onglet actif, grille, saisie, fermeture)
// =====================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Closed,
    Open,
}

/// Événement de pointeur (souris ou tactile) en coordonnées logiques du
/// panneau. Un seul pointeur est capturé à la fois ; `pointer` identifie le
/// doigt pour ignorer un second contact (pas de double activation).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PointerEvent {
    Down { pointer: u8, x: f32, y: f32 },
    Move { pointer: u8, x: f32, y: f32 },
    Up { pointer: u8, x: f32, y: f32 },
    Cancel,
}

/// Résultat d'un événement de pointeur. L'activation (relâchement dans la
/// même cible, sous le seuil de glissement) est rendue à l'appelant, qui
/// décide d'appeler `activate` (même séparation que `ui_reborn::Navigation`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerOutcome {
    Ignored,
    Pressed { slot: usize },
    Activated { slot: usize },
    Cancelled,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StoreNotice {
    PurchaseConfirmation {
        offer_id: String,
    },
    PurchasePending {
        offer_id: String,
    },
    PurchaseComplete {
        offer_id: String,
    },
    PurchaseCancelled {
        offer_id: String,
    },
    PurchaseRefused {
        offer_id: String,
        reason: PaymentRefusal,
    },
    PurchaseFailed {
        offer_id: String,
        error: PaymentError,
    },
    PurchaseInterrupted {
        offer_id: String,
    },
    RefreshFailed(PaymentError),
    EmptyCatalog,
    CatalogUnavailable,
    OfferUnavailable {
        offer_id: String,
    },
    NothingToPurchase,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmptyReason {
    EmptyCatalog,
    Unavailable,
}

/// État vide/indisponible prêt à afficher : le texte vient toujours d'un
/// libellé injecté ; `None` signifie « ne rien afficher », jamais une clé brute.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EmptyState<'a> {
    pub reason: EmptyReason,
    pub text: Option<&'a str>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StoreEvent {
    /// Panneau ouvert depuis P=30 : onglet actif + cue audio.
    Opened {
        panel: u8,
        tab: StoreTab,
        cue: &'static str,
        previous_panel: u8,
    },
    TabChanged {
        tab: StoreTab,
    },
    ConfirmationRequested {
        offer_id: String,
        currency: Currency,
    },
    ConfirmationCancelled {
        offer_id: String,
    },
    PurchaseStarted {
        offer_id: String,
        simulated: bool,
        transaction_id: u64,
    },
    PurchaseFinished {
        offer_id: String,
        outcome: PaymentOutcome,
        transaction_id: u64,
    },
    PurchaseRefused {
        offer_id: String,
        reason: PaymentRefusal,
    },
    /// Résultat d'une transaction inconnue, tardive, dupliquée ou hors ordre.
    StaleResultIgnored {
        transaction_id: u64,
    },
    NothingToConfirm,
    DoubleActivationIgnored {
        offer_id: String,
    },
    OfferUnavailable {
        offer_id: String,
    },
    NothingToPurchase,
    RefreshFinished(Result<(), PaymentError>),
    /// Panneau fermé : retour à P=30 avec `0x294` restauré.
    Closed {
        panel: u8,
        previous_panel: u8,
        restored_flag: i32,
    },
    Ignored,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PendingConfirmation {
    offer_id: String,
    currency: Currency,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PendingPurchase {
    transaction_id: u64,
    offer_id: String,
    currency: Currency,
    started_ms: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct PressCapture {
    pointer: u8,
    slot: usize,
    x: f32,
    y: f32,
}

/// Modèle pur du parcours de consultation de la boutique en ligne `P=29`.
///
/// Le service de paiement est générique (`S: PaymentService`) et toujours
/// simulé : aucune monnaie n'est créditée et aucun appel réseau n'est fait.
pub struct OnlineStore<S: PaymentService> {
    service: S,
    catalog: StoreCatalog,
    labels: StoreLabels,
    layout: GridLayout,
    phase: Phase,
    active_tab: StoreTab,
    previous_flag: i32,
    previous_panel: u8,
    pressed: Option<PressCapture>,
    confirmation: Option<PendingConfirmation>,
    pending: Option<PendingPurchase>,
    notice: Option<StoreNotice>,
    next_transaction_id: u64,
    applied_outcomes: u32,
}

impl<S: PaymentService> OnlineStore<S> {
    pub fn new(
        service: S,
        catalog: StoreCatalog,
        labels: StoreLabels,
        layout: GridLayout,
    ) -> OnlineStore<S> {
        OnlineStore {
            service,
            catalog,
            labels,
            layout,
            phase: Phase::Closed,
            active_tab: StoreTab::RealMoney,
            previous_flag: 0,
            previous_panel: PANEL_COLLECTIONS,
            pressed: None,
            confirmation: None,
            pending: None,
            notice: None,
            next_transaction_id: 1,
            applied_outcomes: 0,
        }
    }

    pub fn panel_id(&self) -> u8 {
        PANEL_ONLINE_STORE
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn is_open(&self) -> bool {
        self.phase == Phase::Open
    }

    pub fn active_tab(&self) -> StoreTab {
        self.active_tab
    }

    pub fn previous_panel(&self) -> u8 {
        self.previous_panel
    }

    pub fn saved_flag(&self) -> i32 {
        self.previous_flag
    }

    pub fn catalog(&self) -> &StoreCatalog {
        &self.catalog
    }

    pub fn labels(&self) -> &StoreLabels {
        &self.labels
    }

    pub fn layout(&self) -> &GridLayout {
        &self.layout
    }

    pub fn service(&self) -> &S {
        &self.service
    }

    pub fn is_simulated(&self) -> bool {
        self.service.is_simulated()
    }

    pub fn pending_offer(&self) -> Option<&str> {
        self.pending.as_ref().map(|p| p.offer_id.as_str())
    }

    pub fn pending_started_ms(&self) -> Option<u64> {
        self.pending.as_ref().map(|p| p.started_ms)
    }

    pub fn pending_transaction_id(&self) -> Option<u64> {
        self.pending.as_ref().map(|p| p.transaction_id)
    }

    pub fn pending_currency(&self) -> Option<Currency> {
        self.pending.as_ref().map(|p| p.currency)
    }

    pub fn confirmation_offer(&self) -> Option<&str> {
        self.confirmation.as_ref().map(|c| c.offer_id.as_str())
    }

    /// Nombre de résultats effectivement appliqués à la transaction en cours.
    /// Un résultat tardif, dupliqué ou hors ordre n'incrémente jamais ce
    /// compteur (aucun crédit appliqué).
    pub fn applied_outcomes(&self) -> u32 {
        self.applied_outcomes
    }

    /// Offres affichées dans la grille de l'onglet actif (12 au plus).
    pub fn visible_offers(&self) -> &[StoreOffer] {
        self.catalog.visible_offers(self.active_tab)
    }

    pub fn notice(&self) -> Option<&StoreNotice> {
        self.notice.as_ref()
    }

    /// Texte localisé du message courant, ou `None` si absent (jamais de clé
    /// brute). Le libellé est fourni par l'appelant via `StoreLabels`.
    pub fn notice_text(&self) -> Option<&str> {
        match self.notice.as_ref()? {
            StoreNotice::PurchaseConfirmation { .. } => self.labels.confirmation.as_deref(),
            StoreNotice::PurchasePending { .. } => self.labels.pending.as_deref(),
            StoreNotice::PurchaseComplete { .. } => self.labels.complete.as_deref(),
            StoreNotice::PurchaseCancelled { .. } | StoreNotice::PurchaseInterrupted { .. } => {
                self.labels.cancelled.as_deref()
            }
            StoreNotice::PurchaseRefused { .. } => self.labels.refused.as_deref(),
            StoreNotice::PurchaseFailed {
                error: PaymentError::NoNetwork,
                ..
            }
            | StoreNotice::RefreshFailed(PaymentError::NoNetwork) => {
                self.labels.network_error.as_deref()
            }
            StoreNotice::PurchaseFailed {
                error: PaymentError::StoreUnavailable,
                ..
            }
            | StoreNotice::RefreshFailed(PaymentError::StoreUnavailable)
            | StoreNotice::OfferUnavailable { .. } => self.labels.store_error.as_deref(),
            StoreNotice::EmptyCatalog => self.labels.empty_catalog.as_deref(),
            StoreNotice::CatalogUnavailable => self.labels.unavailable.as_deref(),
            StoreNotice::NothingToPurchase => None,
        }
    }

    /// État vide ou indisponible du panneau ouvert (sinon `None`).
    pub fn empty_state(&self) -> Option<EmptyState<'_>> {
        if self.phase != Phase::Open {
            return None;
        }
        if self.catalog.is_unavailable() {
            return Some(EmptyState {
                reason: EmptyReason::Unavailable,
                text: self.labels.unavailable.as_deref(),
            });
        }
        if self.visible_offers().is_empty() {
            return Some(EmptyState {
                reason: EmptyReason::EmptyCatalog,
                text: self.labels.empty_catalog.as_deref(),
            });
        }
        None
    }

    fn notice_for_tab(&self) -> Option<StoreNotice> {
        if self.catalog.is_unavailable() {
            Some(StoreNotice::CatalogUnavailable)
        } else if self.catalog.is_empty(self.active_tab) {
            Some(StoreNotice::EmptyCatalog)
        } else {
            None
        }
    }

    /// Ouverture depuis `P=30` (boutons 18/22) : mémorise la valeur courante
    /// de `457600()+0x294`, applique la valeur du bouton, active l'onglet
    /// correspondant et rend le cue audio `online_store`.
    pub fn open_from_collections(&mut self, mode: StoreTab, mode_flag: &mut i32) -> StoreEvent {
        self.previous_flag = *mode_flag;
        self.previous_panel = PANEL_COLLECTIONS;
        *mode_flag = mode.mode_flag();
        self.active_tab = mode;
        self.phase = Phase::Open;
        self.pressed = None;
        self.confirmation = None;
        self.pending = None;
        self.notice = self.notice_for_tab();
        StoreEvent::Opened {
            panel: PANEL_ONLINE_STORE,
            tab: mode,
            cue: AUDIO_CUE_ONLINE_STORE,
            previous_panel: PANEL_COLLECTIONS,
        }
    }

    /// Fermeture : restaure `457600()+0x294` et rend la main à `P=30`. Une
    /// session de paiement encore en attente est interrompue proprement.
    pub fn close(&mut self, mode_flag: &mut i32) -> StoreEvent {
        if self.phase != Phase::Open {
            return StoreEvent::Ignored;
        }
        if let Some(pending) = self.pending.take() {
            self.notice = Some(StoreNotice::PurchaseInterrupted {
                offer_id: pending.offer_id,
            });
        } else if let Some(confirmation) = self.confirmation.take() {
            self.notice = Some(StoreNotice::PurchaseCancelled {
                offer_id: confirmation.offer_id,
            });
        }
        *mode_flag = self.previous_flag;
        self.phase = Phase::Closed;
        self.pressed = None;
        StoreEvent::Closed {
            panel: PANEL_ONLINE_STORE,
            previous_panel: self.previous_panel,
            restored_flag: *mode_flag,
        }
    }

    /// Change l'onglet actif (bloqué si la boutique est fermée ou si une
    /// session de paiement est en attente).
    pub fn select_tab(&mut self, tab: StoreTab) -> StoreEvent {
        if self.phase != Phase::Open || self.pending.is_some() || self.confirmation.is_some() {
            return StoreEvent::Ignored;
        }
        self.active_tab = tab;
        self.pressed = None;
        self.notice = self.notice_for_tab();
        StoreEvent::TabChanged { tab }
    }

    /// Saisie souris/tactile : capture unique, annulation sur relâchement
    /// hors cible, glissement au-delà du seuil ou annulation système.
    pub fn pointer(&mut self, event: PointerEvent) -> PointerOutcome {
        if self.phase != Phase::Open {
            return PointerOutcome::Ignored;
        }
        match event {
            PointerEvent::Down { pointer, x, y } => {
                if self.pressed.is_some()
                    || self.pending.is_some()
                    || self.confirmation.is_some()
                {
                    return PointerOutcome::Ignored;
                }
                let Some(slot) = self.layout.hit(x, y) else {
                    return PointerOutcome::Ignored;
                };
                self.pressed = Some(PressCapture {
                    pointer,
                    slot,
                    x,
                    y,
                });
                PointerOutcome::Pressed { slot }
            }
            PointerEvent::Move { pointer, x, y } => {
                let Some(cap) = self.pressed else {
                    return PointerOutcome::Ignored;
                };
                if cap.pointer != pointer {
                    return PointerOutcome::Ignored;
                }
                let dx = x - cap.x;
                let dy = y - cap.y;
                if dx * dx + dy * dy > DRAG_THRESHOLD * DRAG_THRESHOLD {
                    self.pressed = None;
                    return PointerOutcome::Cancelled;
                }
                PointerOutcome::Ignored
            }
            PointerEvent::Up { pointer, x, y } => {
                let Some(cap) = self.pressed else {
                    return PointerOutcome::Ignored;
                };
                if cap.pointer != pointer {
                    return PointerOutcome::Ignored;
                }
                self.pressed = None;
                if self.layout.hit(x, y) == Some(cap.slot) {
                    PointerOutcome::Activated { slot: cap.slot }
                } else {
                    PointerOutcome::Cancelled
                }
            }
            PointerEvent::Cancel => {
                if self.pressed.take().is_some() {
                    PointerOutcome::Cancelled
                } else {
                    PointerOutcome::Ignored
                }
            }
        }
    }

    /// Première étape : demande la confirmation d'une offre. Vérifie la
    /// disponibilité, la séparation des devises et l'absence de session ou de
    /// confirmation en cours. Aucun appel au service de paiement.
    pub fn request_confirmation(&mut self, slot: usize) -> StoreEvent {
        if self.phase != Phase::Open {
            return StoreEvent::Ignored;
        }
        if let Some(pending) = &self.pending {
            return StoreEvent::DoubleActivationIgnored {
                offer_id: pending.offer_id.clone(),
            };
        }
        if let Some(confirmation) = &self.confirmation {
            return StoreEvent::DoubleActivationIgnored {
                offer_id: confirmation.offer_id.clone(),
            };
        }
        let Some(offer) = self.visible_offers().get(slot).cloned() else {
            self.notice = Some(StoreNotice::NothingToPurchase);
            return StoreEvent::NothingToPurchase;
        };
        if !offer.available {
            self.notice = Some(StoreNotice::OfferUnavailable {
                offer_id: offer.id.clone(),
            });
            return StoreEvent::OfferUnavailable { offer_id: offer.id };
        }
        let currency = offer.resolved_currency(self.active_tab);
        if currency != self.active_tab.currency() {
            let reason = PaymentRefusal::CurrencyMismatch;
            self.notice = Some(StoreNotice::PurchaseRefused {
                offer_id: offer.id.clone(),
                reason,
            });
            return StoreEvent::PurchaseRefused {
                offer_id: offer.id,
                reason,
            };
        }
        self.confirmation = Some(PendingConfirmation {
            offer_id: offer.id.clone(),
            currency,
        });
        self.notice = Some(StoreNotice::PurchaseConfirmation {
            offer_id: offer.id.clone(),
        });
        StoreEvent::ConfirmationRequested {
            offer_id: offer.id,
            currency,
        }
    }

    /// Deuxième étape : confirme la demande et démarre une transaction
    /// **simulée** avec un identifiant de transaction unique. Une double
    /// confirmation est ignorée et ne rappelle jamais le service.
    pub fn confirm_purchase(&mut self, now_ms: u64) -> StoreEvent {
        if self.phase != Phase::Open {
            return StoreEvent::Ignored;
        }
        if let Some(pending) = &self.pending {
            return StoreEvent::DoubleActivationIgnored {
                offer_id: pending.offer_id.clone(),
            };
        }
        let Some(confirmation) = self.confirmation.take() else {
            return StoreEvent::NothingToConfirm;
        };
        if !self.service.is_simulated() {
            let reason = PaymentRefusal::NonSimulatedProvider;
            self.notice = Some(StoreNotice::PurchaseRefused {
                offer_id: confirmation.offer_id.clone(),
                reason,
            });
            return StoreEvent::PurchaseRefused {
                offer_id: confirmation.offer_id,
                reason,
            };
        }
        let transaction_id = self.next_transaction_id;
        self.next_transaction_id += 1;
        self.pending = Some(PendingPurchase {
            transaction_id,
            offer_id: confirmation.offer_id.clone(),
            currency: confirmation.currency,
            started_ms: now_ms,
        });
        self.notice = Some(StoreNotice::PurchasePending {
            offer_id: confirmation.offer_id.clone(),
        });
        StoreEvent::PurchaseStarted {
            offer_id: confirmation.offer_id,
            simulated: true,
            transaction_id,
        }
    }

    /// Annule la confirmation affichée, sans contacter le service.
    pub fn cancel_confirmation(&mut self) -> StoreEvent {
        if self.phase != Phase::Open {
            return StoreEvent::Ignored;
        }
        let Some(confirmation) = self.confirmation.take() else {
            return StoreEvent::Ignored;
        };
        self.notice = Some(StoreNotice::PurchaseCancelled {
            offer_id: confirmation.offer_id.clone(),
        });
        StoreEvent::ConfirmationCancelled {
            offer_id: confirmation.offer_id,
        }
    }

    /// Raccourci compatible : demande la confirmation puis la valide dans la
    /// même image. Une double activation pendant la session est ignorée.
    pub fn activate(&mut self, slot: usize, now_ms: u64) -> StoreEvent {
        match self.request_confirmation(slot) {
            StoreEvent::ConfirmationRequested { .. } => self.confirm_purchase(now_ms),
            other => other,
        }
    }

    /// Annule la transaction en attente côté utilisateur. Le résultat
    /// éventuel qui arriverait ensuite sera ignoré comme tardif.
    pub fn cancel_purchase(&mut self) -> StoreEvent {
        let Some(pending) = self.pending.take() else {
            return StoreEvent::Ignored;
        };
        self.notice = Some(StoreNotice::PurchaseCancelled {
            offer_id: pending.offer_id.clone(),
        });
        StoreEvent::PurchaseFinished {
            offer_id: pending.offer_id,
            outcome: PaymentOutcome::Cancelled,
            transaction_id: pending.transaction_id,
        }
    }

    /// Résout la transaction en attente via le service simulé, puis applique
    /// le résultat par identifiant de transaction. Aucune monnaie n'est
    /// créditée et aucun achat réel n'est fait.
    pub fn poll_purchase(&mut self, now_ms: u64) -> StoreEvent {
        let Some(pending) = self.pending.clone() else {
            return StoreEvent::Ignored;
        };
        if !self.service.is_simulated() {
            self.pending = None;
            let reason = PaymentRefusal::NonSimulatedProvider;
            self.notice = Some(StoreNotice::PurchaseRefused {
                offer_id: pending.offer_id.clone(),
                reason,
            });
            return StoreEvent::PurchaseRefused {
                offer_id: pending.offer_id,
                reason,
            };
        }
        let offer = self
            .catalog
            .offers(self.active_tab)
            .iter()
            .find(|o| o.id == pending.offer_id)
            .cloned();
        let outcome = match offer {
            Some(offer) => self.service.purchase(&offer, now_ms),
            None => PaymentOutcome::Cancelled,
        };
        self.apply_outcome(pending.transaction_id, outcome)
    }

    /// Applique un résultat de fournisseur uniquement s'il correspond à la
    /// transaction en attente. Un résultat tardif (après fermeture ou
    /// annulation), dupliqué ou hors ordre est rejeté sans crédit.
    pub fn apply_outcome(&mut self, transaction_id: u64, outcome: PaymentOutcome) -> StoreEvent {
        let matches = self
            .pending
            .as_ref()
            .map(|p| p.transaction_id == transaction_id)
            .unwrap_or(false);
        if !matches {
            return StoreEvent::StaleResultIgnored { transaction_id };
        }
        let pending = self.pending.take().expect("transaction vérifiée");
        self.applied_outcomes += 1;
        self.notice = Some(match outcome {
            PaymentOutcome::Complete => StoreNotice::PurchaseComplete {
                offer_id: pending.offer_id.clone(),
            },
            PaymentOutcome::Cancelled => StoreNotice::PurchaseCancelled {
                offer_id: pending.offer_id.clone(),
            },
            PaymentOutcome::Refused(reason) => StoreNotice::PurchaseRefused {
                offer_id: pending.offer_id.clone(),
                reason,
            },
            PaymentOutcome::Failed(error) => StoreNotice::PurchaseFailed {
                offer_id: pending.offer_id.clone(),
                error,
            },
        });
        StoreEvent::PurchaseFinished {
            offer_id: pending.offer_id,
            outcome,
            transaction_id,
        }
    }

    /// Actualise le catalogue (relecture cache local, en lecture seule) via
    /// le service simulé. En cas d'échec réseau, le catalogue courant est
    /// conservé et un message d'erreur explicite est posé.
    pub fn refresh(&mut self, reloaded: StoreCatalog, now_ms: u64) -> StoreEvent {
        if self.phase != Phase::Open {
            return StoreEvent::Ignored;
        }
        match self.service.refresh(now_ms) {
            Ok(()) => {
                self.catalog = reloaded;
                self.notice = self.notice_for_tab();
                StoreEvent::RefreshFinished(Ok(()))
            }
            Err(error) => {
                self.notice = Some(StoreNotice::RefreshFailed(error));
                StoreEvent::RefreshFinished(Err(error))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // -------- utilitaires de test (données synthétiques uniquement) --------

    const TEST_XS: [i16; 3] = [36, 324, 614];
    const TEST_YS: [i16; 4] = [-110, 126, 359, 595];
    const TEST_W: i16 = 290;
    const TEST_H: i16 = 235;

    fn synthetic_layout() -> GridLayout {
        let mut cells = Vec::new();
        for (row, y) in TEST_YS.iter().enumerate() {
            for (col, x) in TEST_XS.iter().enumerate() {
                cells.push(GridCell {
                    slot: row * GRID_COLS + col,
                    row,
                    col,
                    x: *x,
                    y: *y,
                    w: TEST_W,
                    h: TEST_H,
                });
            }
        }
        GridLayout::from_cells(cells).expect("grille 4x3")
    }

    fn push_record(out: &mut Vec<u8>, kind: i16, id: i16, x: i16, y: i16, words: &[i16]) {
        for v in [kind, id, x, y, words.len() as i16] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        for w in words {
            out.extend_from_slice(&w.to_le_bytes());
        }
    }

    /// Fiches synthétiques de même structure que le bloc P=29 : 12 boutons
    /// d'offre (type 1, handlers>0, visible=0) + 12 libellés texte (type 7).
    fn synthetic_fiches() -> Vec<u8> {
        let mut out = Vec::new();
        for (row, y) in TEST_YS.iter().enumerate() {
            for (col, x) in TEST_XS.iter().enumerate() {
                let id = (row * GRID_COLS + col) as i16;
                // bouton d'offre ancré dans le rectangle de son libellé
                push_record(&mut out, 1, id, x + 148, y + 124, &[0, 0, -1, 0, 1, 0, 0]);
            }
        }
        for (row, y) in TEST_YS.iter().enumerate() {
            for (col, x) in TEST_XS.iter().enumerate() {
                let id = (row * GRID_COLS + col) as i16;
                push_record(&mut out, 7, id, *x, *y, &[TEST_W, TEST_H, 1, 0, 0, 0, 106]);
            }
        }
        out
    }

    fn synthetic_labels() -> StoreLabels {
        StoreLabels {
            empty_catalog: Some("Aucune offre disponible".into()),
            unavailable: Some("Boutique indisponible".into()),
            confirmation: Some("Confirmer cet achat simule".into()),
            pending: Some("Connexion simulee en cours".into()),
            complete: Some("Achat simule termine".into()),
            cancelled: Some("Achat simule annule".into()),
            refused: Some("Achat simule refuse".into()),
            network_error: Some("Reseau indisponible (simulation)".into()),
            store_error: Some("Boutique momentanement indisponible".into()),
        }
    }

    fn offer(id: &str) -> StoreOffer {
        StoreOffer::new(id)
            .with_label(format!("Offre {id}"))
            .with_price("prix-test".to_string())
    }

    fn catalog_with(tab0: usize, tab1: usize) -> StoreCatalog {
        let tab0_offers = (0..tab0).map(|i| offer(&format!("t0-{i}"))).collect();
        let tab1_offers = (0..tab1).map(|i| offer(&format!("t1-{i}"))).collect();
        StoreCatalog::new(CatalogSource::SyntheticTest, tab0_offers, tab1_offers)
    }

    fn store(
        service: SimulatedPaymentService,
        catalog: StoreCatalog,
    ) -> OnlineStore<SimulatedPaymentService> {
        OnlineStore::new(service, catalog, synthetic_labels(), synthetic_layout())
    }

    fn center(slot: usize) -> (f32, f32) {
        let row = slot / GRID_COLS;
        let col = slot % GRID_COLS;
        (
            f32::from(TEST_XS[col]) + f32::from(TEST_W) / 2.0,
            f32::from(TEST_YS[row]) + f32::from(TEST_H) / 2.0,
        )
    }

    // -------- décodage de la grille --------

    #[test]
    fn decode_grid_from_synthetic_panel_fiches() {
        let layout = decode_offer_grid(&synthetic_fiches()).expect("grille décodée");
        assert_eq!(layout.cells().len(), GRID_SLOTS);
        for (row, y) in TEST_YS.iter().enumerate() {
            for (col, x) in TEST_XS.iter().enumerate() {
                let slot = row * GRID_COLS + col;
                let cell = layout.cell(slot).expect("cellule");
                assert_eq!((cell.row, cell.col), (row, col));
                assert_eq!((cell.x, cell.y, cell.w, cell.h), (*x, *y, TEST_W, TEST_H));
            }
        }
        let (cx, cy) = center(5);
        assert_eq!(layout.hit(cx, cy), Some(5));
        assert_eq!(layout.hit(0.0, 0.0), None);
    }

    #[test]
    fn decode_grid_errors_are_explicit() {
        // bloc trop court : suite tronquée
        let mut truncated = synthetic_fiches();
        truncated.truncate(12);
        assert_eq!(decode_offer_grid(&truncated), Err(DecodeError::Truncated));
        // aucune fiche bouton d'offre
        assert_eq!(decode_offer_grid(&[]), Err(DecodeError::NoOffers));
        // nombre d'emplacements incorrect
        let mut one_button = Vec::new();
        push_record(&mut one_button, 1, 0, 10, 10, &[0, 0, -1, 0, 1, 0, 0]);
        assert_eq!(
            decode_offer_grid(&one_button),
            Err(DecodeError::SlotCount(1))
        );
    }

    // -------- recette 1 : ouverture mode 0 (bouton 18 de P=30) --------

    #[test]
    fn open_mode_0_from_collections_activates_first_tab_with_cue() {
        let mut store = store(SimulatedPaymentService::succeeding(), catalog_with(3, 3));
        let mut flag = 3; // état posé par l'ouverture HUD de P=30
        let event = store.open_from_collections(StoreTab::RealMoney, &mut flag);
        assert_eq!(
            event,
            StoreEvent::Opened {
                panel: PANEL_ONLINE_STORE,
                tab: StoreTab::RealMoney,
                cue: AUDIO_CUE_ONLINE_STORE,
                previous_panel: PANEL_COLLECTIONS,
            }
        );
        assert_eq!(flag, 0, "bouton 18 pose 457600()+0x294 = 0");
        assert_eq!(store.panel_id(), 29);
        assert!(store.is_open());
        assert_eq!(store.active_tab(), StoreTab::RealMoney);
        assert_eq!(store.active_tab().index(), 0);
        assert_eq!(store.previous_panel(), PANEL_COLLECTIONS);
        assert_eq!(store.visible_offers().len(), 3);
        assert_eq!(store.empty_state(), None);
    }

    // -------- recette 2 : ouverture mode 1 (bouton 22 de P=30) --------

    #[test]
    fn open_mode_1_from_collections_activates_second_tab() {
        let mut store = store(SimulatedPaymentService::succeeding(), catalog_with(3, 2));
        let mut flag = 3;
        let event = store.open_from_collections(StoreTab::FreeAcorns, &mut flag);
        assert_eq!(
            event,
            StoreEvent::Opened {
                panel: PANEL_ONLINE_STORE,
                tab: StoreTab::FreeAcorns,
                cue: AUDIO_CUE_ONLINE_STORE,
                previous_panel: PANEL_COLLECTIONS,
            }
        );
        assert_eq!(flag, 1, "bouton 22 pose 457600()+0x294 = 1");
        assert_eq!(store.active_tab(), StoreTab::FreeAcorns);
        assert_eq!(store.active_tab().index(), 1);
        assert_eq!(store.visible_offers().len(), 2);
        assert_eq!(StoreTab::from_mode_flag(0), Some(StoreTab::RealMoney));
        assert_eq!(StoreTab::from_mode_flag(1), Some(StoreTab::FreeAcorns));
        assert_eq!(StoreTab::from_mode_flag(3), None);
    }

    // -------- recette 3 : offre IAP avec paiement simulé --------

    #[test]
    fn offer_click_uses_simulated_payment_and_never_credits() {
        let mut store = store(SimulatedPaymentService::succeeding(), catalog_with(2, 0));
        let mut flag = 3;
        store.open_from_collections(StoreTab::RealMoney, &mut flag);
        assert_eq!(
            store.pending_offer(),
            None,
            "aucune session de paiement initiale"
        );
        assert!(store.is_simulated());

        let event = store.activate(0, 1_000);
        assert_eq!(
            event,
            StoreEvent::PurchaseStarted {
                offer_id: "t0-0".into(),
                simulated: true,
                transaction_id: 1,
            }
        );
        assert_eq!(store.pending_offer(), Some("t0-0"));
        assert_eq!(store.pending_started_ms(), Some(1_000));
        assert_eq!(store.pending_transaction_id(), Some(1));
        assert_eq!(store.pending_currency(), Some(Currency::RealMoney));
        assert_eq!(
            store.notice(),
            Some(&StoreNotice::PurchasePending {
                offer_id: "t0-0".into()
            })
        );
        assert_eq!(
            store.service().purchase_calls(),
            0,
            "aucun achat réel engagé"
        );
        assert_eq!(store.notice_text(), Some("Connexion simulee en cours"));

        let resolved = store.poll_purchase(1_200);
        assert_eq!(
            resolved,
            StoreEvent::PurchaseFinished {
                offer_id: "t0-0".into(),
                outcome: PaymentOutcome::Complete,
                transaction_id: 1,
            }
        );
        assert_eq!(store.service().purchase_calls(), 1);
        assert_eq!(
            store.notice(),
            Some(&StoreNotice::PurchaseComplete {
                offer_id: "t0-0".into()
            })
        );
        assert_eq!(store.notice_text(), Some("Achat simule termine"));
        assert_eq!(store.pending_offer(), None);
        // le modèle ne crédite aucune monnaie : seule la notice change
        assert_eq!(store.visible_offers().len(), 2);
    }

    #[test]
    fn unavailable_offer_is_rejected_without_purchase() {
        let mut catalog = catalog_with(1, 0);
        catalog.tabs[0][0] = catalog.tabs[0][0].clone().unavailable();
        let mut store = store(SimulatedPaymentService::succeeding(), catalog);
        let mut flag = 3;
        store.open_from_collections(StoreTab::RealMoney, &mut flag);
        assert_eq!(
            store.activate(0, 500),
            StoreEvent::OfferUnavailable {
                offer_id: "t0-0".into()
            }
        );
        assert_eq!(store.pending_offer(), None);
        assert_eq!(store.service().purchase_calls(), 0);
        assert_eq!(
            store.notice_text(),
            Some("Boutique momentanement indisponible")
        );
    }

    // -------- recette 4 : erreur réseau simulée --------

    #[test]
    fn network_error_is_explicit_and_does_not_crash() {
        let mut store = store(SimulatedPaymentService::offline(), catalog_with(2, 0));
        let mut flag = 3;
        store.open_from_collections(StoreTab::RealMoney, &mut flag);

        store.activate(0, 100);
        let event = store.poll_purchase(150);
        assert_eq!(
            event,
            StoreEvent::PurchaseFinished {
                offer_id: "t0-0".into(),
                outcome: PaymentOutcome::Failed(PaymentError::NoNetwork),
                transaction_id: 1,
            }
        );
        assert_eq!(
            store.notice(),
            Some(&StoreNotice::PurchaseFailed {
                offer_id: "t0-0".into(),
                error: PaymentError::NoNetwork,
            })
        );
        assert_eq!(
            store.notice_text(),
            Some("Reseau indisponible (simulation)")
        );
        assert!(store.is_open(), "pas de crash : le panneau reste ouvert");

        // actualisation en échec : le catalogue courant est conservé
        let reloaded = catalog_with(5, 0);
        let refresh = store.refresh(reloaded, 200);
        assert_eq!(
            refresh,
            StoreEvent::RefreshFinished(Err(PaymentError::NoNetwork))
        );
        assert_eq!(
            store.notice(),
            Some(&StoreNotice::RefreshFailed(PaymentError::NoNetwork))
        );
        assert_eq!(
            store.notice_text(),
            Some("Reseau indisponible (simulation)")
        );
        assert_eq!(
            store.visible_offers().len(),
            2,
            "catalogue conservé après échec"
        );
        assert_eq!(store.service().refresh_calls(), 1);
    }

    #[test]
    fn refresh_success_reloads_catalogue_and_empty_state() {
        let mut store = store(SimulatedPaymentService::succeeding(), catalog_with(1, 0));
        let mut flag = 3;
        store.open_from_collections(StoreTab::RealMoney, &mut flag);
        let event = store.refresh(StoreCatalog::empty_synthetic(), 100);
        assert_eq!(event, StoreEvent::RefreshFinished(Ok(())));
        assert_eq!(
            store.empty_state(),
            Some(EmptyState {
                reason: EmptyReason::EmptyCatalog,
                text: Some("Aucune offre disponible"),
            })
        );
    }

    // -------- recette 5 : annulation / retour à P=30 --------

    #[test]
    fn close_restores_collections_flag_and_previous_panel() {
        let mut store = store(SimulatedPaymentService::succeeding(), catalog_with(2, 2));
        let mut flag = 3;
        store.open_from_collections(StoreTab::RealMoney, &mut flag);
        assert_eq!(flag, 0);
        assert_eq!(store.saved_flag(), 3);

        let event = store.close(&mut flag);
        assert_eq!(
            event,
            StoreEvent::Closed {
                panel: PANEL_ONLINE_STORE,
                previous_panel: PANEL_COLLECTIONS,
                restored_flag: 3,
            }
        );
        assert_eq!(flag, 3, "état 0x294 restauré");
        assert!(!store.is_open());
        assert_eq!(store.phase(), Phase::Closed);
        assert_eq!(store.close(&mut flag), StoreEvent::Ignored);
        assert_eq!(flag, 3);
    }

    #[test]
    fn close_during_payment_interrupts_session() {
        let mut store = store(SimulatedPaymentService::succeeding(), catalog_with(1, 0));
        let mut flag = 3;
        store.open_from_collections(StoreTab::RealMoney, &mut flag);
        store.activate(0, 10);
        assert_eq!(store.pending_offer(), Some("t0-0"));
        let event = store.close(&mut flag);
        assert_eq!(
            event,
            StoreEvent::Closed {
                panel: PANEL_ONLINE_STORE,
                previous_panel: PANEL_COLLECTIONS,
                restored_flag: 3,
            }
        );
        assert_eq!(store.pending_offer(), None, "session interrompue");
        assert_eq!(
            store.notice(),
            Some(&StoreNotice::PurchaseInterrupted {
                offer_id: "t0-0".into()
            })
        );
        assert_eq!(store.poll_purchase(20), StoreEvent::Ignored);
        assert_eq!(store.service().purchase_calls(), 0);
        assert_eq!(flag, 3);
    }

    // -------- recette 6 : catalogue vide / indisponible --------

    #[test]
    fn empty_or_unavailable_catalogue_shows_readable_state_without_raw_key() {
        // catalogue vide de test : message injecté, jamais une clé brute
        let mut store = store(
            SimulatedPaymentService::succeeding(),
            StoreCatalog::empty_synthetic(),
        );
        let mut flag = 3;
        store.open_from_collections(StoreTab::RealMoney, &mut flag);
        let empty = store.empty_state().expect("état vide");
        assert_eq!(empty.reason, EmptyReason::EmptyCatalog);
        assert_eq!(empty.text, Some("Aucune offre disponible"));
        assert_eq!(store.notice(), Some(&StoreNotice::EmptyCatalog));
        assert_eq!(store.notice_text(), Some("Aucune offre disponible"));

        // libellé non fourni : état vide lisible sans texte ni clé
        let mut no_labels = OnlineStore::new(
            SimulatedPaymentService::succeeding(),
            StoreCatalog::empty_synthetic(),
            StoreLabels::default(),
            synthetic_layout(),
        );
        let mut flag = 3;
        no_labels.open_from_collections(StoreTab::FreeAcorns, &mut flag);
        let empty = no_labels.empty_state().expect("état vide sans libellé");
        assert_eq!(empty.reason, EmptyReason::EmptyCatalog);
        assert_eq!(empty.text, None);
        assert_eq!(no_labels.notice_text(), None);

        // catalogue indisponible
        let mut unavailable = OnlineStore::new(
            SimulatedPaymentService::offline(),
            StoreCatalog::unavailable(),
            synthetic_labels(),
            synthetic_layout(),
        );
        let mut flag = 3;
        unavailable.open_from_collections(StoreTab::RealMoney, &mut flag);
        let state = unavailable.empty_state().expect("état indisponible");
        assert_eq!(state.reason, EmptyReason::Unavailable);
        assert_eq!(state.text, Some("Boutique indisponible"));
        assert_eq!(unavailable.notice(), Some(&StoreNotice::CatalogUnavailable));
    }

    // -------- souris et tactile --------

    #[test]
    fn pointer_press_release_outside_cancels_without_action() {
        let mut store = store(SimulatedPaymentService::succeeding(), catalog_with(2, 0));
        let mut flag = 3;
        store.open_from_collections(StoreTab::RealMoney, &mut flag);
        let (cx, cy) = center(0);
        assert_eq!(
            store.pointer(PointerEvent::Down {
                pointer: 1,
                x: cx,
                y: cy,
            }),
            PointerOutcome::Pressed { slot: 0 }
        );
        assert_eq!(
            store.pointer(PointerEvent::Up {
                pointer: 1,
                x: 0.0,
                y: 0.0,
            }),
            PointerOutcome::Cancelled
        );
        assert_eq!(store.pending_offer(), None);
        assert_eq!(store.service().purchase_calls(), 0);

        // appui puis glissement au-delà du seuil : annulé aussi
        store.pointer(PointerEvent::Down {
            pointer: 1,
            x: cx,
            y: cy,
        });
        assert_eq!(
            store.pointer(PointerEvent::Move {
                pointer: 1,
                x: cx + DRAG_THRESHOLD + 1.0,
                y: cy,
            }),
            PointerOutcome::Cancelled
        );
        assert_eq!(
            store.pointer(PointerEvent::Up {
                pointer: 1,
                x: cx,
                y: cy,
            }),
            PointerOutcome::Ignored
        );
    }

    #[test]
    fn double_activation_and_multitouch_are_ignored() {
        let mut store = store(SimulatedPaymentService::succeeding(), catalog_with(1, 0));
        let mut flag = 3;
        store.open_from_collections(StoreTab::RealMoney, &mut flag);
        let (cx, cy) = center(0);
        store.pointer(PointerEvent::Down {
            pointer: 1,
            x: cx,
            y: cy,
        });
        // second doigt pendant la capture : ignoré
        assert_eq!(
            store.pointer(PointerEvent::Down {
                pointer: 2,
                x: cx,
                y: cy,
            }),
            PointerOutcome::Ignored
        );
        assert_eq!(
            store.pointer(PointerEvent::Up {
                pointer: 2,
                x: cx,
                y: cy,
            }),
            PointerOutcome::Ignored
        );
        assert_eq!(
            store.pointer(PointerEvent::Up {
                pointer: 1,
                x: cx,
                y: cy,
            }),
            PointerOutcome::Activated { slot: 0 }
        );
        // double relâchement : aucune seconde activation
        assert_eq!(
            store.pointer(PointerEvent::Up {
                pointer: 1,
                x: cx,
                y: cy,
            }),
            PointerOutcome::Ignored
        );

        assert_eq!(
            store.activate(0, 1),
            StoreEvent::PurchaseStarted {
                offer_id: "t0-0".into(),
                simulated: true,
                transaction_id: 1,
            }
        );
        // double activation pendant la session : ignorée
        assert_eq!(
            store.activate(0, 2),
            StoreEvent::DoubleActivationIgnored {
                offer_id: "t0-0".into()
            }
        );
        // nouvel appui pendant la session : ignoré
        assert_eq!(
            store.pointer(PointerEvent::Down {
                pointer: 1,
                x: cx,
                y: cy,
            }),
            PointerOutcome::Ignored
        );
        store.poll_purchase(3);
        assert_eq!(store.service().purchase_calls(), 1);
    }

    #[test]
    fn pointer_cancel_aborts_capture() {
        let mut store = store(SimulatedPaymentService::succeeding(), catalog_with(1, 0));
        let mut flag = 3;
        store.open_from_collections(StoreTab::RealMoney, &mut flag);
        let (cx, cy) = center(0);
        store.pointer(PointerEvent::Down {
            pointer: 1,
            x: cx,
            y: cy,
        });
        assert_eq!(
            store.pointer(PointerEvent::Cancel),
            PointerOutcome::Cancelled
        );
        assert_eq!(
            store.pointer(PointerEvent::Up {
                pointer: 1,
                x: cx,
                y: cy,
            }),
            PointerOutcome::Ignored
        );
        // pointeur ignoré boutique fermée
        let mut flag = 3;
        store.close(&mut flag);
        assert_eq!(
            store.pointer(PointerEvent::Down {
                pointer: 1,
                x: cx,
                y: cy,
            }),
            PointerOutcome::Ignored
        );
    }

    // -------- onglets et grille --------

    #[test]
    fn grid_is_truncated_to_twelve_and_tab_switch_is_guarded() {
        let mut store = store(SimulatedPaymentService::succeeding(), catalog_with(15, 14));
        let mut flag = 3;
        store.open_from_collections(StoreTab::RealMoney, &mut flag);
        assert_eq!(store.visible_offers().len(), GRID_SLOTS);
        assert_eq!(
            store.select_tab(StoreTab::FreeAcorns),
            StoreEvent::TabChanged {
                tab: StoreTab::FreeAcorns
            }
        );
        assert_eq!(store.active_tab(), StoreTab::FreeAcorns);
        assert_eq!(store.visible_offers().len(), GRID_SLOTS);
        // changement d'onglet bloqué pendant une session de paiement
        store.activate(0, 1);
        assert_eq!(store.select_tab(StoreTab::RealMoney), StoreEvent::Ignored);
        assert_eq!(store.active_tab(), StoreTab::FreeAcorns);
        let mut flag = 3;
        store.close(&mut flag);
        assert_eq!(store.select_tab(StoreTab::RealMoney), StoreEvent::Ignored);
    }

    #[test]
    fn catalog_source_distinguishes_game_and_test_data() {
        let game = StoreCatalog::new(CatalogSource::GameCache, vec![offer("g")], vec![]);
        assert!(game.source().is_game_data());
        assert!(!game.source().is_synthetic());
        let test = catalog_with(1, 0);
        assert!(test.source().is_synthetic());
        let none = StoreCatalog::unavailable();
        assert!(none.is_unavailable());
        assert_eq!(PANEL_FICHE_COUNT, 70);
        assert_eq!(ENTRY_FLAG_ID, "457600()+0x294");
    }

    #[test]
    fn currencies_are_separated_between_tabs() {
        assert_eq!(StoreTab::RealMoney.currency(), Currency::RealMoney);
        assert_eq!(StoreTab::FreeAcorns.currency(), Currency::Acorns);

        let mut catalog = catalog_with(1, 1);
        catalog.tabs[0][0] = catalog.tabs[0][0]
            .clone()
            .with_currency(Currency::Acorns);
        let mut store = store(SimulatedPaymentService::succeeding(), catalog);
        let mut flag = 3;
        store.open_from_collections(StoreTab::RealMoney, &mut flag);

        assert_eq!(
            store.request_confirmation(0),
            StoreEvent::PurchaseRefused {
                offer_id: "t0-0".into(),
                reason: PaymentRefusal::CurrencyMismatch,
            }
        );
        assert_eq!(store.confirmation_offer(), None);
        assert_eq!(store.pending_offer(), None);
        assert_eq!(store.service().purchase_calls(), 0);
        assert_eq!(store.notice_text(), Some("Achat simule refuse"));

        assert_eq!(
            store.select_tab(StoreTab::FreeAcorns),
            StoreEvent::TabChanged {
                tab: StoreTab::FreeAcorns
            }
        );
        let event = store.activate(0, 100);
        assert_eq!(
            event,
            StoreEvent::PurchaseStarted {
                offer_id: "t1-0".into(),
                simulated: true,
                transaction_id: 1,
            }
        );
        assert_eq!(store.pending_currency(), Some(Currency::Acorns));
        assert_eq!(
            store.poll_purchase(120),
            StoreEvent::PurchaseFinished {
                offer_id: "t1-0".into(),
                outcome: PaymentOutcome::Complete,
                transaction_id: 1,
            }
        );
    }

    #[test]
    fn confirmation_requires_validation_and_cancels_cleanly() {
        let mut store = store(SimulatedPaymentService::succeeding(), catalog_with(2, 0));
        let mut flag = 3;
        store.open_from_collections(StoreTab::RealMoney, &mut flag);

        assert_eq!(
            store.request_confirmation(0),
            StoreEvent::ConfirmationRequested {
                offer_id: "t0-0".into(),
                currency: Currency::RealMoney,
            }
        );
        assert_eq!(store.confirmation_offer(), Some("t0-0"));
        assert_eq!(store.service().purchase_calls(), 0);
        assert_eq!(store.notice_text(), Some("Confirmer cet achat simule"));

        assert_eq!(
            store.confirm_purchase(100),
            StoreEvent::PurchaseStarted {
                offer_id: "t0-0".into(),
                simulated: true,
                transaction_id: 1,
            }
        );
        assert_eq!(
            store.confirm_purchase(101),
            StoreEvent::DoubleActivationIgnored {
                offer_id: "t0-0".into()
            }
        );
        assert_eq!(store.service().purchase_calls(), 0);
        assert_eq!(
            store.poll_purchase(120),
            StoreEvent::PurchaseFinished {
                offer_id: "t0-0".into(),
                outcome: PaymentOutcome::Complete,
                transaction_id: 1,
            }
        );
        assert_eq!(store.service().purchase_calls(), 1);

        // une confirmation annulée ne contacte jamais le service
        assert_eq!(
            store.request_confirmation(1),
            StoreEvent::ConfirmationRequested {
                offer_id: "t0-1".into(),
                currency: Currency::RealMoney,
            }
        );
        assert_eq!(
            store.cancel_confirmation(),
            StoreEvent::ConfirmationCancelled {
                offer_id: "t0-1".into()
            }
        );
        assert_eq!(store.confirmation_offer(), None);
        assert_eq!(store.confirm_purchase(130), StoreEvent::NothingToConfirm);
        assert_eq!(store.service().purchase_calls(), 1);
        assert_eq!(store.notice_text(), Some("Achat simule annule"));
    }

    #[test]
    fn refused_outcome_is_explicit_and_keeps_panel_open() {
        let service = SimulatedPaymentService::succeeding()
            .with_outcomes([PaymentOutcome::Refused(PaymentRefusal::OfferUnavailable)]);
        let mut store = store(service, catalog_with(1, 0));
        let mut flag = 3;
        store.open_from_collections(StoreTab::RealMoney, &mut flag);
        store.activate(0, 10);
        assert_eq!(
            store.poll_purchase(20),
            StoreEvent::PurchaseFinished {
                offer_id: "t0-0".into(),
                outcome: PaymentOutcome::Refused(PaymentRefusal::OfferUnavailable),
                transaction_id: 1,
            }
        );
        assert_eq!(
            store.notice(),
            Some(&StoreNotice::PurchaseRefused {
                offer_id: "t0-0".into(),
                reason: PaymentRefusal::OfferUnavailable,
            })
        );
        assert_eq!(store.notice_text(), Some("Achat simule refuse"));
        assert_eq!(store.pending_offer(), None);
        assert_eq!(store.applied_outcomes(), 1);
        assert!(store.is_open());
    }

    #[test]
    fn stale_duplicate_and_out_of_order_results_never_apply() {
        let mut store = store(SimulatedPaymentService::succeeding(), catalog_with(2, 0));
        let mut flag = 3;
        store.open_from_collections(StoreTab::RealMoney, &mut flag);

        // transaction 1 annulée, puis transaction 2 ouverte
        store.activate(0, 10);
        assert_eq!(
            store.cancel_purchase(),
            StoreEvent::PurchaseFinished {
                offer_id: "t0-0".into(),
                outcome: PaymentOutcome::Cancelled,
                transaction_id: 1,
            }
        );
        assert_eq!(
            store.activate(1, 20),
            StoreEvent::PurchaseStarted {
                offer_id: "t0-1".into(),
                simulated: true,
                transaction_id: 2,
            }
        );

        // résultat tardif de la transaction 1 : ignoré, la 2 reste en attente
        assert_eq!(
            store.apply_outcome(1, PaymentOutcome::Complete),
            StoreEvent::StaleResultIgnored { transaction_id: 1 }
        );
        assert_eq!(store.pending_offer(), Some("t0-1"));
        assert_eq!(store.applied_outcomes(), 0);
        assert_eq!(
            store.notice(),
            Some(&StoreNotice::PurchasePending {
                offer_id: "t0-1".into()
            })
        );

        // résultat valide de la transaction 2
        assert_eq!(
            store.apply_outcome(2, PaymentOutcome::Complete),
            StoreEvent::PurchaseFinished {
                offer_id: "t0-1".into(),
                outcome: PaymentOutcome::Complete,
                transaction_id: 2,
            }
        );
        assert_eq!(store.applied_outcomes(), 1);

        // livraison en double du même résultat : aucun second crédit
        assert_eq!(
            store.apply_outcome(2, PaymentOutcome::Complete),
            StoreEvent::StaleResultIgnored { transaction_id: 2 }
        );
        assert_eq!(store.applied_outcomes(), 1);
        assert_eq!(
            store.notice(),
            Some(&StoreNotice::PurchaseComplete {
                offer_id: "t0-1".into()
            })
        );

        // résultat tardif après fermeture : ignoré
        store.activate(0, 30);
        store.close(&mut flag);
        assert_eq!(
            store.apply_outcome(3, PaymentOutcome::Complete),
            StoreEvent::StaleResultIgnored { transaction_id: 3 }
        );
        assert_eq!(store.applied_outcomes(), 1);
        assert_eq!(
            store.notice(),
            Some(&StoreNotice::PurchaseInterrupted {
                offer_id: "t0-0".into()
            })
        );
    }

    struct RealProvider {
        purchases: u32,
    }

    impl PaymentService for RealProvider {
        fn purchase(&mut self, _offer: &StoreOffer, _now_ms: u64) -> PaymentOutcome {
            self.purchases += 1;
            PaymentOutcome::Complete
        }

        fn refresh(&mut self, _now_ms: u64) -> Result<(), PaymentError> {
            Ok(())
        }

        fn is_simulated(&self) -> bool {
            false
        }
    }

    #[test]
    fn non_simulated_provider_is_rejected_before_any_call() {
        let mut store = OnlineStore::new(
            RealProvider { purchases: 0 },
            catalog_with(1, 0),
            synthetic_labels(),
            synthetic_layout(),
        );
        let mut flag = 3;
        store.open_from_collections(StoreTab::RealMoney, &mut flag);
        assert!(!store.is_simulated());
        assert_eq!(
            store.request_confirmation(0),
            StoreEvent::ConfirmationRequested {
                offer_id: "t0-0".into(),
                currency: Currency::RealMoney,
            }
        );
        assert_eq!(
            store.confirm_purchase(10),
            StoreEvent::PurchaseRefused {
                offer_id: "t0-0".into(),
                reason: PaymentRefusal::NonSimulatedProvider,
            }
        );
        assert_eq!(store.pending_offer(), None);
        assert_eq!(store.service().purchases, 0);
        assert_eq!(store.notice_text(), Some("Achat simule refuse"));
    }

    #[test]
    fn long_localized_labels_are_preserved_verbatim() {
        let long = "Confirmation d’achat simulé : vérifiez l’offre et la devise avant de continuer, aucun débit réel ne sera effectué.";
        let mut labels = synthetic_labels();
        labels.confirmation = Some(long.to_string());
        let mut store = OnlineStore::new(
            SimulatedPaymentService::succeeding(),
            catalog_with(1, 0),
            labels,
            synthetic_layout(),
        );
        let mut flag = 3;
        store.open_from_collections(StoreTab::RealMoney, &mut flag);
        store.request_confirmation(0);
        assert_eq!(store.notice_text(), Some(long));
    }

    #[test]
    fn double_close_and_unknown_slot_are_safe() {
        let mut store = store(SimulatedPaymentService::succeeding(), catalog_with(1, 0));
        let mut flag = 3;
        store.open_from_collections(StoreTab::RealMoney, &mut flag);
        assert_eq!(store.activate(11, 0), StoreEvent::NothingToPurchase);
        assert_eq!(store.poll_purchase(0), StoreEvent::Ignored);
        let mut flag = 3;
        store.close(&mut flag);
        assert_eq!(store.activate(0, 0), StoreEvent::Ignored);
        assert_eq!(
            store.refresh(StoreCatalog::empty_synthetic(), 0),
            StoreEvent::Ignored
        );
    }
}

// === FIN PARTIE 3 ===
