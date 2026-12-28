# EXT10 — Offres et fenêtres de paiement simulées

- **Tâche** : EXT10, branche `agent/ui-ext10`.
- **Base Git** : `226a0a4bf179edf4ebd4335f410d20eef574fc32`.
- **Périmètre écrit** : `crates/reborn-app/src/ui_online_store.rs` et cette note.
  Aucun autre fichier modifié (`main.rs`, manifestes, CI, board, PROGRESS.md et
  fiches existantes intacts). Aucun appel réseau, aucun paiement réel, aucune
  donnée propriétaire.

## 1. Décisions et implémentation

Le module existant `ui_online_store.rs` (C72-02) couvrait l'ouverture, la grille
4×3, l'annulation, le retour et l'erreur réseau. EXT10 le complète pour couvrir
le parcours de paiement simulé complet sans jamais créditer de monnaie :

| Besoin EXT10 | Ajout dans `ui_online_store.rs` | Confiance |
|---|---|---|
| Séparation des devises | `Currency { RealMoney, Acorns }`, `StoreTab::currency()`, `StoreOffer::currency` optionnel + `resolved_currency(tab)`. Une offre dont la devise diffère de l'onglet rend `PurchaseRefused { reason: CurrencyMismatch }` sans confirmation ni appel au service. | élevée (modèle structurel, aucune valeur de jeu codée) |
| Provider simulé uniquement | Garde `is_simulated()` avant `confirm_purchase` et `poll_purchase`. Un fournisseur non simulé rend `PurchaseRefused { reason: NonSimulatedProvider }` avec zéro appel `purchase`. Seule implémentation fournie : `SimulatedPaymentService`. | élevée (garde locale) |
| Confirmation explicite | `request_confirmation(slot) -> ConfirmationRequested { offer_id, currency }`, `confirm_purchase(now_ms) -> PurchaseStarted { offer_id, simulated: true, transaction_id }`, `cancel_confirmation() -> ConfirmationCancelled`. `activate()` reste le raccourci demande + validation (compatibilité C72-02). | élevée (convention client) |
| Attente / refus / annulation / restauration | Notices `PurchaseConfirmation`, `PurchasePending`, `PurchaseRefused`, `PurchaseCancelled`, `PurchaseInterrupted` ; libellés optionnels `confirmation` et `refused` ajoutés à `StoreLabels` (jamais de clé brute). Restauration du champ `457600()+0x294` et de `P=30` conservée ; une confirmation ouverte est annulée proprement à la fermeture. | élevée (mécanisme déjà documenté C72-02) |
| Indisponibilité | `CatalogUnavailable` / `EmptyCatalog` / `OfferUnavailable` déjà présents ; refus `PaymentOutcome::Refused(PaymentRefusal::OfferUnavailable | StoreUnavailable)` ajouté au modèle. | élevée |
| Résultat tardif / en double / hors ordre sans crédit | Identifiant de transaction monotone (`next_transaction_id`), `PendingPurchase { transaction_id, currency, ... }`, `cancel_purchase()`, et `apply_outcome(transaction_id, outcome)`. Seul un résultat de la transaction en attente est appliqué ; sinon `StaleResultIgnored { transaction_id }` sans modifier la notice ni `applied_outcomes()`. `poll_purchase` passe par `apply_outcome`. | élevée (test déterministe) |

Les prix et libellés restent des chaînes injectées (`StoreOffer.price`,
`StoreLabels`) ; aucune valeur `.LANG` ni aucun prix propriétaire n'est copié.

## 2. Tests ajoutés (jeux synthétiques, sans cache)

`cargo test --locked -p reborn-app ui_online_store` : **23 passed, 0 failed**.

Nouveaux tests EXT10 :
- `currencies_are_separated_between_tabs` — refus d'une offre acorns dans
  l'onglet argent réel, paiement acorns valide dans l'onglet mode 1.
- `confirmation_requires_validation_and_cancels_cleanly` — confirmation,
  double validation ignorée, annulation sans appel service.
- `refused_outcome_is_explicit_and_keeps_panel_open` — `Refused(OfferUnavailable)`,
  notice lisible, panneau ouvert, `applied_outcomes() == 1`.
- `stale_duplicate_and_out_of_order_results_never_apply` — résultat tardif après
  annulation, résultat de tx 1 pendant tx 2, doublon de tx 2, résultat tardif
  après fermeture : tous `StaleResultIgnored`, aucun crédit.
- `non_simulated_provider_is_rejected_before_any_call` — fournisseur non simulé
  refusé, zéro appel `purchase`.
- `long_localized_labels_are_preserved_verbatim` — libellé long conservé tel
  quel (langue longue, accents).

Couverture déjà présente réutilisée : attente/erreur réseau, annulation et
retour avec `0x294` restauré, catalogue vide/indisponible, souris/tactile
(appui, relâchement hors cible, glissement, multitouch, double activation).

## 3. Commandes réellement exécutées

```bash
git status -sb
./dev agent conflicts --mine        # 0 shared path(s)
bash tools/agent.sh env cargo test --locked -p reborn-app ui_online_store
# -> 23 passed; 0 failed (308 filtered out)
bash tools/agent.sh env cargo test --locked -p reborn-app
# -> 330 passed; 0 failed; 1 ignored
./dev agent check                   # -> rc=0 (143 tests Python OK)
```

## 4. Branchement attendu dans `main.rs` (intégrateur)

`main.rs` déclare déjà `mod ui_online_store;` (ligne 33) mais n'appelle encore
aucune fonction du module. Pour rendre EXT10 accessible par le parcours réel :

1. **Ouverture** depuis `P=30` (boutons 18/22) :
   `OnlineStore::open_from_collections(&mut self, StoreTab::RealMoney|FreeAcorns, &mut flag) -> StoreEvent::Opened { panel: 29, tab, cue: "online_store", previous_panel: 30 }`.
2. **Sélection** d'un emplacement : `layout.hit(x, y)` puis
   `request_confirmation(slot) -> StoreEvent::ConfirmationRequested { offer_id, currency }`
   (afficher `notice_text()`), puis `confirm_purchase(now) -> PurchaseStarted { offer_id, simulated: true, transaction_id }`
   ou `cancel_confirmation() -> ConfirmationCancelled`. Le raccourci
   `activate(slot, now)` reste disponible.
3. **Résolution** : `poll_purchase(now)` ou `apply_outcome(transaction_id, outcome)`
   pour un service asynchrone simulé ; `close(&mut flag)` sur fermeture / Échap.
4. **Devises** : construire `StoreOffer::new(id).with_price(...).with_currency(StoreTab::… .currency())`
   ou laisser `None` pour hériter de l'onglet.
5. **Test de bout en bout attendu** après branchement : ouverture bouton 18 →
   confirmation → `PurchaseStarted { simulated: true, transaction_id }` →
   `poll_purchase` → `PurchaseComplete` ; service hors ligne → `PurchaseFailed(NoNetwork)` ;
   résultat dupliqué/tardif → `StaleResultIgnored` ; retour → `Closed` avec
   `0x294` restauré ; aucune monnaie créditée.

## 5. Limites et prochaines vérifications

- **Intégration non faite** (interdiction d'écrire `main.rs`) : le module est
  compilé et testé, mais n'est pas encore atteignable par le parcours réel du
  client. Le lot d'intégration orchestrateur reste à faire (`./dev build`,
  `./dev smoke`, profil temporaire).
- Les dimensions 938×522, 1168×730, 1280×720, 1024×768 ne concernent pas le
  modèle logique (grille 4×3 inchangée) ; aucune géométrie n'a été modifiée.
  Le rendu et les hitboxes écran restent à vérifier au branchement.
- `StoreUnavailable` (refus et erreur) est exposé par le modèle et testé via
  `OfferUnavailable` ; aucune table de jeu ne le déclenche encore dans le
  client tant que le catalogue local n'est pas branché.
- Aucune comparaison de captures, aucun Ghidra, aucune facturation réelle.
