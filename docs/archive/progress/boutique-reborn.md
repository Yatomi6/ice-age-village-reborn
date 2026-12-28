# C10 — Boutique, inventaire et collections en UI Reborn

- **Branche** : `agent/boutique-reborn`
- **Base** : `e0d78b7` (C9 et R14 intégrées)
- **Périmètre** : `crates/reborn-app/src/ui_shop.rs` (nouveau),
  `crates/reborn-app/src/main.rs`, `crates/reborn-app/src/scene_ui.rs`,
  `docs/progress/boutique-reborn.md`.

## Résultat

### Boutique (`P`, onglet HUD STUFF)

- Nouvel écran `ui_shop::draw_shop` : titre `MessageHUD_Tools_Shop`, colonne
  d'onglets latéraux bleus (4 visibles, chevrons haut/bas, compteur composé
  `X/Y Unlocked` avec `MarketUnlocked`), panneau orange, grille 3×2.
- Prix formatés avec séparateur de milliers (`scene_ui::counter`, ex.
  `35,000`) et icône monnaie ; plus aucun marqueur textuel `[verrou]`.
- Badge de déblocage : cadenas + `MarketItemUnlockLevel` (« Level %i » /
  « Niveau %i ») pour les fiches bloquées par le niveau (`21_002`/`21_018`).
- Fiche détail (`I` ou pastille `i`) : nom `element_label` et description
  `MainItem_World` formatés via `format_lang`, jamais d'identifiant technique ;
  bouton `MainMiscBuy` actif seulement si l'achat est possible.
- Confirmation d'achat (PC-11) : premier clic/appui arme la confirmation
  (modale verte au gabarit #24, `MessageCoppa_Confirm`, boutons
  `MessageCashConfirmCancel` / `MessageCashConfirmYes`, X), second appui
  déclenche `attempt_buy` ; tout changement d'onglet/sélection ou `Échap`
  annule. La logique d'achat `attempt_buy` reste unique (aucun achat implicite
  au clic monde).
- Molette et barre de défilement des fiches ; raccourcis conservés
  (`←`/`→` onglet, `↑`/`↓` objet, `I` détail, `Entrée` confirmation/achat,
  `Échap` retour, `P` panneau).

### Inventaire et collections (`O`, onglet HUD COLLECTION)

- Écran unique avec onglets horizontaux `MessageInventory_Title` /
  `MessageCollection_Title` (clic souris, `Tab` au clavier).
- Inventaire : grille 4×2 des éléments en stock (`IceAgeInventory` →
  `Simulation::stock`), nom localisé `element_label`, quantité `xN`, bouton
  vert `MainLottery_Button_Place` ; `Placer`/`Entrée` appelle
  `Session::place_from_stock` au curseur de placement et déclenche les
  événements de collection comme `attempt_buy`.
- Collections : liste des 32 entrées `21_012` (nom localisé, coche verte ou
  cadenas en icônes, plus de `[x]` / `[ ]`), détail de la collection
  (nom + description `.LANG`, progression `n/total` avec barre, cartes
  d'animaux avec icône d'état), barre `MarketCollectionReward_Reward` avec
  récompense pièces + glands (`counter` pour les milliers).
- Ancienne barre de contrôles texte (`scene_ui::Controls::draw`) masquée sur
  Boutique et Collections : l'UI Reborn porte désormais boutons, libellés et
  focus.

## Provenance et confiance

- Géométrie et palette : `docs/design/ui-reborn.md` §2/§4/§5 et
  `docs/design/ui-reborn-ecrans.md` §1–§2 (mesures des captures 1168×730,
  confiance élevée pour les zones ; modale détail/confirmation = décision de
  design à confirmer, gabarit #24 pour la confirmation).
- Clés `.LANG` : `docs/design/ui-reborn-libelles.md` (R13, branche
  `agent/libelles-ui-reborn`, non intégrée ici) et `research/54` ; aucune clé
  inventée. Compteur `X/Y Unlocked` et `xN` composés (R13 §4, à confirmer).
- Aucune valeur de gameplay ajoutée : prix, déblocages, stocks, récompenses et
  progression viennent des tables/sauvegardes chargées (`21_002`, `21_012`,
  `IceAgeInventory`, `IceAgeCollections`).

## Vérifications exécutées

```bash
bash tools/agent.sh env cargo test -p reborn-app --locked
# 60 tests passés, 0 échec (dont 5 nouveaux tests ui_shop : layout boutique et
# inventaire/collections en 1280×720 et 938×522, libellés .LANG, prix avec
# séparateur de milliers, défilement).

bash tools/agent.sh env ./dev agent check
# exit 0 : guard, liens, build workspace, tests workspace (60 reborn-app + CI),
# clippy, 53 tests d'outillage Python.
```

Clippy `reborn-app` : 2 avertissements préexistants dans `main.rs`
(`unnecessary_unwrap`, `collapsible_if`) déjà signalés par C1 ; aucune alerte
dans le nouveau module.

## Limites

- Pas de vérification visuelle en exécution (pas de cache utilisateur ni de
  capture client dans cette session) : le rendu est couvert par les tests de
  layout/pourcentages et la revue de code. Les illustrations d'objets ne sont
  pas encore dessinées dans les cartes (données sprite non branchées dans
  `ui_shop`).
- Le flux souris complet (modale, confirmation, pose depuis l'inventaire) est
  câblé et compilé, mais n'a pas été exercé en jeu.
- `IceAgeInventory` absent des profils testés : l'onglet inventaire reste vide
  tant qu'aucun objet n'est rangé (`Z`) ou chargé.

## Prochaine vérification

Lancer le client avec un profil de test isolé, ouvrir `P` puis `O` en
1280×720 et 938×522 : vérifier onglets, prix à milliers, badge de niveau,
détail (`I`), double `Entrée`/confirmation, défilement molette, `Placer` sur
un objet rangé, et l'absence de `[x]` et d'identifiants `ani_*`/`deco_*`.
