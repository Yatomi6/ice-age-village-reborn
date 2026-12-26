# C9 — Socle UI Reborn et HUD du village

- **Branche** : `agent/hud-reborn`
- **Base** : `ec758c0` (C1/R12 intégrées sur `main`)
- **Périmètre** : `crates/reborn-app/src/ui_reborn.rs`,
  `crates/reborn-app/src/main.rs`, `crates/reborn-app/src/scene_ui.rs`.

## Résultat

- Ajout d'un module UI avec palette, métriques, layout en pourcentage, helpers
  panneau/bouton/onglet/grille/toast/focus et tests géométriques.
- HUD du village branché : niveau, nom du profil, VIP, avatar, monnaies,
  boutons `+`, GOALS/STUFF, raccourcis d'action, zoom, plein écran et jauge XP.
- Les contrôles de scène partagent le layout : clic, survol, appui, curseur et
  focus F6/Entrée. Les raccourcis existants restent inchangés.
- Les libellés affichés proviennent de `format_lang`; les clés absentes sont
  masquées plutôt que remplacées par des identifiants ou du texte technique.
  L'indicateur de collecte garde ses données de jeu et réagit au survol.
- Aucun chiffre ni règle de gameplay ajouté : les compteurs et la jauge XP
  viennent des données existantes. Les couleurs et positions suivent
  `docs/design/ui-reborn.md` et les captures hors dépôt.

## Vérifications exécutées

- `bash tools/agent.sh env cargo test -p reborn-app --locked` — 55 tests passés.
- `bash tools/agent.sh env ./dev agent check` — OK, dont 53 tests d'outillage.

## Limites

- Pas de cache utilisateur requis pour les tests.
- Pas de validation visuelle en exécution : les captures de référence restent
  hors dépôt et aucune n'a été copiée.
