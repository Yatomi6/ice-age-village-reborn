# C6 — VIP, IAP, bonus quotidien et événements (PC-03, PC-07)

Remise du 27 décembre 2026, branche `agent/vip-evenements`, base `e3c2199`.

## Résultat

- `crates/reborn-formats/src/daily_bonus.rs` (nouveau) : codec du fichier
  original `IceAgeDailyBonus` (64 octets, round-trip chiffré, récompenses
  observées 500/590/690/790 non mappées aux jours), 3 tests. Aucun champ
  numérique non décodé n'est figé.
- `crates/reborn-core/src/vip.rs` (nouveau) : progression et paliers VIP
  (`21_022`/`21_025`), avantages (`21_023`/`21_024`, `ENHANCEMENT` ignoré),
  4 états IAP distincts (`IapState`), état du bonus quotidien persitable
  (`DailyBonusState`, cycle 5 jours), correspondances événements
  (`21_014`/`21_017`/`21_016`), 6 tests. `lib.rs` des deux crates : ajout du
  module uniquement.
- `crates/reborn-app/src/ui_vip.rs` (nouveau) : écran Reborn complet avec le
  kit `ui_reborn` — 4 onglets (VIP, IAP, Quotidien, Événements), niveaux,
  paliers, jauge et avantages VIP localisés, packs IAP pièces/glands (grille
  2×3) et modale à 4 états (`Buying`/`Cancelled`/`Complete`/`ConnectionFailed`),
  bonus quotidien réclamé/non réclamé (coche, montant `?`, restauration),
  événements localisés (thèmes + projets), survol/appui/focus, hitbox
  minimale 44 px (`MIN_HITBOX`), molette sur listes (`VISIBLE_ROWS = 5`),
  fermeture, aucune monnaie créditée, aucun identifiant brut. Sidecar local
  `IceAgeDailyBonus.reborn.json` écrit via `transaction::Batch`. 6 tests.
- `crates/reborn-app/src/main.rs` (câblage minimal additif, commit dédié) :
  `mod ui_vip;`, chargement `VipData`/`VipScreen`, molette VIP/Événements,
  bras de rendu `Panel::Vip | Panel::Events`, bras de clic
  `ui_vip::on_click`, masquage de `controls` pour ces panneaux. Aucun
  reformatage ni réordonnancement.
- Documentation : `research/54-vip-evenements.md` (nouveau, faits sourcés et
  niveaux de confiance), mise à jour de `docs/validation/09-vip-iap-evenements.md`.

## Décisions et points « à confirmer »

- Points VIP = `Game::acorns` (clés `VIP_Level_Progress`,
  `VIP_BuyAcornsIncreaseLevel`) ; compteur exact solde/acheté **à confirmer**.
- Bonus quotidien : côté original non décodé, écriture dans un sidecar local
  atomique ; le fichier original reste lu en lecture seule. Règle de série et
  remise à zéro **à confirmer** ; montant du jour affiché `?`.
- IAP : aucun paiement réel, aucun crédit ; quantités/prix des packs **à
  confirmer** (non affichés).
- Événements : correspondances `21_014` → titres `.LANG` existants
  (confiance moyenne) ; `21_017` compté, récompenses **à confirmer**.
- `Info` boutique : `ui_shop.rs` (interdit) utilise déjà une description
  localisée (`MainItem_World`) ; rien à modifier.

## Commandes et tests

- `bash tools/agent.sh env cargo test -p reborn-formats --locked` : réussi
  (70 tests dont 3 `daily_bonus`).
- `bash tools/agent.sh env cargo test -p reborn-core --locked` : réussi
  (dont 6 `vip`).
- `bash tools/agent.sh env cargo test -p reborn-app --locked` : réussi
  (89 tests dont 6 `ui_vip`).
- `rustfmt --edition 2021 crates/reborn-app/src/ui_vip.rs` : appliqué au seul
  fichier `ui_vip.rs`.
- `bash tools/agent.sh env ./dev agent check` : réussi (build, tests,
  Clippy ; 118 tests Python OK ; avertissements Clippy préexistants hors
  lot C6).

## Remise

- Commits : `da631a8` (formats), `7edd284` (core), `b9e823b` (UI),
  `07d2097` (câblage `main.rs`, commit dédié), `d064f95` (docs), plus cette
  note.
- `./dev agent finish` a été exécuté mais refusé par `tools/infra/agents.py` :
  `5 shared path(s)` sur `crates/reborn-app/src/main.rs` avec `main` et les
  branches concurrentes `agent/hud-original-adb`, `agent/menu-pause`,
  `agent/mesure-hud`, `agent/refonte-ui-captures` (chevauchement attendu par
  la fiche C6 : C17 et C5 touchent aussi `main.rs`). L'outil exige zéro
  chemin partagé ; aucune modification de `tools/` n'est autorisée. Branche
  propre, `bash tools/check.sh` (via `./dev agent check`) réussi ; remise à
  l'intégrateur après revue du diff `main.rs`.

## Limites

- **Non vérifié à l'écran** : aucun lancement du client Linux ni capture
  Reborn n'ont été faits pour C6 ; le rendu (positions, tailles de texte,
  modale IAP, coche du bonus) reste à contrôler visuellement sur un profil
  hors dépôt.
- Aucune capture originale du bonus quotidien ni des événements ; gabarits
  #24/#22 réutilisés.
- Champs numériques non décodés laissés « à confirmer » (voir ci-dessus).
- Les sons spécifiques (`sfx_ui_gold_vip_cue`, `sfx_ui_daily_bonus`,
  `sfx_ui_commevent_win`) ne sont pas déclenchés par C6 : seuls les sons
  génériques de sélection/retour du clic sont joués par `main.rs`.
