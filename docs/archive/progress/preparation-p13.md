# C32 — Préparation de l'implémentation du panneau P=13 Boutique

Note de transmission de la tâche C32 (worktree `agent/preparation-p13`,
branche `agent/preparation-p13`). Source détaillée et sourcée :
[research/72-p13-preparation.md](../../../research/72-p13-preparation.md).

## Résultat

Livré : `research/72-p13-preparation.md` (8 sections, 435 lignes) :

1. **Faits C21 sur P=13** reportés sans extrapolation (entrée `560a84`,
   corps 250 instructions / 2 bras, ouverture `497640(ui,0x0d)` par le
   callback HUD i=83 `4945ec`, fermeture `4bcc38` cas `0x0d` →
   `552ddc(ui,0)`, aperçu hors FDE `61cda4` : `MessagePlace`, `ani_sloth`,
   `deco_sign`, API `683f84`/`664c70`/`664c94`/`4db290`,
   `6e1844`/`6e17c8`, constantes `w23/w24` non interprétées) + cadre
   commun C23/C27 (boucle `55e500`, fiches `4c135c`, repère 640,
   archive `19`, sons, états de bouton), chaque fait avec sa confiance.
2. **Existant client : `ui_shop.rs` et son câblage** (lignes `main.rs`
   relevées le jour même) : conforme (data-driven 21_002/21_001, `.LANG`,
   sons, achat PC-11, déblocages), provisoire (toute la géométrie en %,
   onglets par préfixe, grille 3×2, modale de confirmation, dessins vectoriels),
   manquant (flux d'achat original, aperçu `61cda4`, lien IAP/VIP,
   `MessagePlace`) ; liste des 6 tests `ui_shop`, 6 tests `main.rs` et des
   tests transverses à préserver.
3. **Cache local (lecture seule, rien écrit, rien commité)** :
   `21_002.bin` présent (621 enregistrements), `21_001.bin` (768 éléments),
   les 31 tables `21_0xx` présentes ; `ani_sloth` (sprite `46_008.bin`,
   anim 4) et `deco_sign` (`66_001.bin`, anim 1) présents et résolus ;
   `MessagePlace` = clé `.LANG` présente (section 8) ; les 28 blobs de
   sprites des articles de `21_002` sont tous disponibles
   (`~/iav-cache/{textures,meta}` pour 10, `~/iav-extracted` sous forme
   `NN.pak_MMM.bin` pour les 18 autres) ; aucun sprite d'interface de la
   boutique identifié (dépend de C31). Scripts d'inventaire éphémères hors
   dépôt : `~/tmp/c32/{cache_inv.py,lang_keys.py}`.
4. **Clés `.LANG`** : noms et sections seulement (jamais le texte) —
   les 9 `Mainstore_category_*` présentes sections 0…8 (ordre repris par
   le client), `Market*` utiles présentes, `MarketHatch_*` plutôt P=19,
   `MessageHUD_Tools_Shop`/`MessageHUD_Tools_Customize`,
   `MessageInventory_Title`/`MessageCollection_Title`/`…ItemLocked`,
   78 clés `MessageIAP_*`/`IOS_IAPL_*`/`Android_IAP*` (P=90/P=41) ;
   **absentes** : `MainMiscSell`, `MessageCashConfirm` (le client compense
   avec `MessageCoppa_Confirm` + `MessageCashConfirmYes/Cancel`).
5. **Écarts ↔ 1:1 et inconnues** : tableau de 12 sujets (fiches/positions,
   onglets, grille, aperçu, achat, prix, verrous, sprites UI, textes) tout
   ce qui dépend de C31 est marqué « attendu de C31 » avec sa confiance ;
   9 points à vérifier à l'écran (ordre réel des onglets vs sections,
   pagination, bouton d'achat, compteur `X/Y Unlocked`, états appuyés,
   sons, lien IAP/VIP, 3ᵉ devise de la barre de soldes du panneau).
6. **Recommandation** : transformer `ui_shop.rs` en module P=13 (option 1,
   moins de conflits `main.rs`) en extrayant inventaire (P=21)/collections
   (P=30) quand ils seront décodés ; 4 lots (L1 données → L2 dessin →
   L3 interaction → L4 textes/tests) après intégration de C31 et C28 ;
   table de 8 risques de conflit (dont `main.rs`/C28, touche `P`,
   `all_views_reachable_and_actions_bound`, 3 zones HUD vers Shop) ;
   7 familles de tests ciblés. Aucune valeur de layout inventée.

## Commandes exécutées

- `git status -sb`, `bash tools/agent.sh env ./dev agent conflicts --mine`
  → 1 chevauchement déclaré avec `agent/menu-pause` sur `main.rs` (C26) ;
  sans impact : aucun fichier Rust modifié.
- Lectures (`read`/`grep`) : `docs/prompts/c32-preparation-p13.md`,
  `AGENTS.md`, `docs/orchestration.md`, `docs/prompts/worker.md`,
  `docs/progress/tasks/c32-preparation-p13.md`, `docs/progress/board.md`,
  `research/{64,66,67,68}.md`, `research/24-economy.md` (21_002),
  `research/54-formatage-lang.md`, `docs/design/ui-reborn-ecrans.md` §1/§9,
  `docs/design/ui-reborn-libelles.md` §3.2, `research/65-ui-socle.md`,
  code : `ui_shop.rs` (intégral), `ui_reborn.rs` (intégral),
  `scene_ui.rs`, `main.rs`, `ui_hud.rs`, `textures.rs`, `reborn-formats`
  (`lang.rs`, `tables.rs`, `shop.rs`), `reborn-render` (`scenes/mod.rs`).
- Cache en lecture seule : `ls` `~/iav-cache/{tables,textures,meta,lang}`,
  `~/iav-extracted` ; scripts Python `~/tmp/c32/cache_inv.py` (lecture
  `21_001`/`21_002`, règle `sprite_archive`) et `~/tmp/c32/lang_keys.py`
  (noms de clés + section `.LANG`, jamais les valeurs).

## Limites

- `research/71-panneau-p13.md` (C31) n'existait pas au moment de la rédaction :
  aucune position/taille/atlas de P=13 n'est avancé ; tout ce qui en dépend
  est listé §6 de la note. La préparation devra être reconciliée avec le
  dossier C31 dès qu'il sera intégré.
- Aucun pseudocode, aucun dump binaire, aucun texte `.LANG` recopié : les
  sorties brutes sont dans `~/tmp/c32/` (hors dépôt) ; le cache n'a pas été
  écrit.
- L'association section `.LANG` ↔ ordre d'onglet à l'écran est une
  hypothèse (M) : c'est l'un des 9 points à vérifier à l'écran listés §6.
- Aucun code modifié (crates/, tools/ghidra/, tests) : la note est
  documentaire ; `cargo` n'a pas été lancé (aucun changement à vérifier).
- **`./dev agent finish` bloqué par un chevauchement d'ancienne branche** :
  la vue de coordination signale `agent/menu-pause <> agent/preparation-p13`
  sur `crates/reborn-app/src/main.rs` (« 1 shared path(s) ; Coordinate
  overlapping files before handoff »). Conformément au prompt C32, le lot
  est tout de même remis : **worktree propre** (`git status -sb` vide) et
  **`./dev agent check` vert** (exit 0). Le chevauchement est **que
  déclaratif** : la branche `agent/menu-pause` (WIP C5 du 27 déc., base
  ancienne) avait modifié `main.rs` ; cette tâche C32 **n'a modifié**
  **aucun fichier Rust** — les 2 commits ne touchent que
  `research/72-p13-preparation.md` et `docs/progress/preparation-p13.md`.
  Aucune action de l'intégrateur n'est requise pour `main.rs` au titre de
  C32 ; le vrai conflit `main.rs` en cours est celui de C28, à traiter par
  l'orchestrateur au passage de C28.
- Le blocage de `finish` est noté ici ; la remise reste bloquée uniquement
  par ce contrôle conservateur de chevauchement, pas par un contenu.

## Prochaine vérification

- Après intégration de C31 : relire `research/71-panneau-p13.md`, réconcilier
  la note 72 (supprimer les points marqués « attendu de C31 » devenus résolus),
  puis démarrer le lot L1 (extraction du bloc de fiches P=13 hors dépôt).
- Après intégration de C28 : relire les risques `main.rs` de la note
  (§7.3) avant tout câblage.
