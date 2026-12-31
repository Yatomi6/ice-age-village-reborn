# Relais · `quete-clic-bulle-fleche` — clic sur la bulle, flèche, position

## Fait
- **Clic sur la bulle pendant la réplique** (`hud.rs::release_at`) : la réplique s'avance,
  puis si le relâchement tombe dans `quest_rect` le clic poursuit le chemin `0071f160`
  déjà en place (`clicked_panel_phase` → `show_quest` → P24) ; ailleurs il reste consommé.
  Source : `0071f160` / `0071eae8`, aucun garde sur la réplique (research/223 §1).
- **Flèches vertes retirées** : `draw_widget` ne peint plus la flèche `28_000` anim 0
  (`UI+0x1758`), `draw_quest_arrow`, `quest_arrow_origin` et `QUEST_ARROW_TIP_RATIO`
  (mesure ± 8 px) supprimés avec leur test ; l'appel dans `hud.rs::draw` est retiré.
- **Position** : `QUEST_REPLY_CENTER_Y = 239` (mesure de la capture du 30 décembre :
  cadre y 50..439, bleu 84..411 sur 662, ramené à l'unité 640) remplace l'ancrage
  vertical ; bornage `clamp` conservé.
- Non cassé : P24 hors réplique, panneau 0xb, barre du HUD, pan `guide_to_habitat`,
  marche après la réplique, achat du bébé.
- `cargo test --locked -p reborn-app quest` : 15 passés, 0 échec.

## Corrections du 31 décembre (retours du propriétaire)
- Un clic **hors** de la bulle de quête ne referme plus la réplique de Sid (`release_at`
  absorbe le clic) ; seul le clic sur la bulle referme et ouvre P24.
- La **flèche verte** (`28_000` anim 0) est de nouveau peinte sur les **dialogues normaux** ;
  la réplique de quête est le seul cas sans flèche verte (elle porte l'orange).
- **Disque vide** de la frame 60 du bas de bulle (`00619f8c`, « avec disque », research/78)
  absent de la capture de référence : pas de frame sans disque identifiée → reste ouvert,
  candidates `28_002` frames 67 / 68 (511 × 111).

## Retours du 31 décembre (capture de notre client)
- **Flèche orange au-dessus** de la bulle de quête : la cible est le centre du bord haut de
  la bulle (`QUEST_POINTER_TIP_RATIO` supprimé), test mis à jour.
- **Portrait de Sid à côté** de sa fenêtre : bord droit du portrait sur le bord gauche de la
  bulle, centré verticalement (mesure : portrait 22..399, panneau 400..1299).
- **Disque du bas de bulle** : toujours là (module 154 de la frame 60 de `28_002`) ; aucune
  frame 511 × 61 sans disque identifiée (candidates 26 / 69 / 70 = autres largeurs) →
  ouvert, voir research/223 §7.
- Vérification à l'écran non refaite (pas de capture xvfb dans ce lot).

## Agencement refait sur la capture de l'original (31 décembre, 1914 × 1048)
- Bulle centrée en `(0,480 · w ; 0,355 · 640)`, **échelle 1,0** (la 1,33 de `HD` rendait la
  bulle 1,33 × trop large : 680 au lieu de 509 mesuré).
- Portrait centré en `(0,124 · w ; 0,372 · 640)`, à gauche de la fenêtre (anneau 173).
- Texte centré sur la bulle.
- `QUEST_REPLY_CENTER_Y = 227` (0,355 × 640).
- Les autres dialogues gardent `HD`, l'ancrage des lignes et leur flèche verte.
- Disque du bas de bulle : toujours ouvert (module 154 de la frame 60 de `28_002`).

## Taille du panneau + flèche (retour du 31 décembre)
- Largeur du panneau = **0,436 · w** (mesure de l'original) : `k = 0,436 · w / 511`, au lieu
  de la constante 1,0.
- **Limite basse** du panneau : `haut de la bulle de quête − 63 − 45` (hauteur de la flèche
  et jour mesurés) pour qu'il ne recouvre jamais la flèche orange.
- Cause de la superposition restante : la **bulle de quête de la scène** (`village.rs`, hors
  lot) est à ≈ 299 unités alors que l'original la met à 421 — à reprendre côté village.

## Diagnostic caméra (retour du propriétaire, 31 décembre)
- Source : `00499958` — l'ancre de caméra lève de `DAT_0198695c >> 2 = 160`
  (`quest::FOCUS_LIFT`), ce qui pose l'acteur à `y = 480` sur 640 (bas de l'écran).
- Chez nous cette ancre n'est jamais posée : `village.rs::focus_story_actor` sort quand
  `passage.last_zoom` est nul, et `Passage::begin` n'est appelé **que dans les tests**.
  La vue reste centrée sur l'acteur (≈ 320) : bulle de quête à ≈ 299 au lieu de 421.
- **Corrigé (hud.rs)** : `Passage::begin` est bien appelé en production (`loading.rs:384`) ;
  le défaut était l'**ordre** — `focus_story_actor` partait avant `begin`. L'ancre n'est
  maintenant posée qu'une fois le zoom du passage établi (échelle 2,2) : acteur à 480/640.

## Reste à faire
- ~~Flèche orange~~ **résolu** : c'est la flèche de pointage du tutoriel (`POINTERS`,
  animations 50/52 de la planche des boutons P0, `01673110`) — `draw_quest_pointer`
  la pose sur la bulle, point désigné à 70 % de sa hauteur (`QUEST_POINTER_TIP_RATIO`),
  test `fleche_de_quete_tests::la_pointe_de_la_fleche_orange_tombe_dans_la_bulle`.
- Test déterministe « clic sur la bulle pendant la réplique ouvre P24 » à ajouter.
- Vérification à l'écran non faite dans ce lot (capture xvfb-run) : comparer la hauteur
  de la réplique à `~/Pictures/Screenshots/screenshot-2026-12-30_21-10-22-waydroid.png`.
