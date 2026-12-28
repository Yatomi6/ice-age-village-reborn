# EXT02 — Pause, aide et crédits

Base fca2305f5644895d267887532e9fce4677b396e7, branche
agent/ui-lot-ext02-ext03-ext09. Fichiers de cette fiche :
`crates/reborn-app/src/ui_menu.rs` et cette note.

## Constat et correctif

Le dessin compact de P=12 filtrait les lignes 27…37 dans l'ordre visuel
(5, 6, 2, 3, 4, 7, 10, 11, 12, 13) depuis `visible_rows` / `draw`, mais
`MenuState::visible_actions` parcourait encore les fiches bouton 0…13.
Le clavier visitait donc 2, 3, 4 avant 5, 6, à rebours de l'ordre affiché
(entrée, appelant : `main.rs` `Panel::Help`, `select_next`/`select_prev`
lignes 4900-4911 ; fonction `visible_actions`, origine tableau de fiches
décodé C23 §6/§8, confiance élevée sur l'ordre visuel).

Correctif : une seule fonction `visible_rows(&MenuState)` fournit l'ordre
canonique (texte → bouton apparié, filtré par `button_visible`) au dessin et
à `visible_actions` (fermeture 0 en tête, puis lignes visibles). Masquer une
entrée sans traduction retire sa ligne et sa cible clavier ; changer de langue
la restitue à sa place et `sync_language` efface le focus devenu invalide.

## Tests ajoutés

- `visible_rows_and_keyboard_order_follow_display` : ordre visuel = ordre
  clavier, entrée sans traduction masquée puis restaurée après changement de
  langue, perte de focus sur sélection masquée, cycle clavier suivant l'ordre
  affiché.
- `menu_geometry_stays_inside_required_viewports` : panneau, boutons et
  hitboxes dans 938×522, 1168×730, 1280×720 et 1024×768, sans chevauchement.
- `long_page_back_restores_scroll_offset` : retour depuis une page longue vers
  l'aide, offset de lecture conservé (lecture synthétique, aucune capture).
- Test existant adapté `keyboard_cycles_visible_actions_and_skips_hidden`
  (nouvel ordre visuel).

## Commandes et limites

- `bash tools/agent.sh env cargo test --locked -p reborn-app` : 316 réussis,
  0 échec, 1 ignoré (suite complète de la crate après les trois fiches).
- Aucun test avec cache utilisateur ; libellés synthétiques uniquement.
- Limites : aucune mesure de capture ; `main.rs` non modifié (branchement
  `Panel::Help` et `select_next`/`select_prev` déjà présents). Les coordonnées
  de repli restent celles de 938×522 (défaut client, confiance basse).
- Prochain contrôle : vérification visuelle par l'intégrateur après fusion,
  langue longue et retour depuis le guide dans un profil isolé.
