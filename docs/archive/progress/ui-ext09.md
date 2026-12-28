# EXT09 — Événements et bonus journaliers

Base fca2305f5644895d267887532e9fce4677b396e7, branche
agent/ui-lot-ext02-ext03-ext09. Fichiers de cette fiche :
`crates/reborn-app/src/ui_vip.rs` et cette note.

## Constat et correctif

- Défilement des listes : `on_wheel` ajoutait le pas à `screen.scroll` brut
  avant de borner, alors que `draw` affiche déjà `scroll.min(max_start)`. Si la
  liste événements raccourcit (langue moins fournie, thèmes masqués), la
  première molette vers le haut restait sans effet. Nouveau helper pur
  `scroll_by(scroll, delta, count)` qui repart de la position réellement
  affichée puis borne ; `on_wheel` l'utilise (entrée : molette sur VIP/Events,
  `main.rs` ligne 4474 ; origine : lignes affichées de `timed_rows`).
- Échéances : `timed_rows` n'affiche le décompte `HH:MM:SS` que si la fenêtre
  fournie par `EventCalendar` contient `now` (demi-ouverte `[start, end)`),
  horloge injectée ; avant/après échéance le titre localisé reste stable et
  le catalogue ne change pas de taille pendant le défilement.
- Bonus quotidien : `proposed_claim` / `save_claim` refusent une seconde
  récompense le même jour UTC et après un retour d'horloge ; une écriture
  refusée laisse l'état inchangé et la récompense réclamable, la persistance
  précède la mise à jour mémoire.

## Tests ajoutés / cités

- `wheel_scroll_clamps_from_the_displayed_start` : borne après liste
  raccourcie, bornes haute/basse, titre allemand long conservé dans le
  modèle d'événement.
- `daily_reward_is_claimable_once_and_not_lost_on_refusal` : refus d'écriture
  sans perte, réclamation unique, bord de minuit `day + D - 1` / `day + D`.
- `layout_respects_hitbox_and_stays_inside_panel` (étendu) : 938×522,
  1168×730, 1280×720, 1024×768 et 1920×800.
- Tests existants cités : `events_use_localized_titles_and_skip_unknown_themes`
  (horloge avant, pendant, après échéance), `midnight_and_rollback`,
  `concurrent_deadlines`, `daily_state_roundtrips_through_atomic_sidecar`.

## Commandes et limites

- `bash tools/agent.sh env cargo test --locked -p reborn-app` : 316 réussis,
  0 échec, 1 ignoré (suite complète de la crate après les trois fiches).
- Données synthétiques sans cache ; aucune capture ni donnée propriétaire.
- Limites : aucune fenêtre LiveOps réelle dans les tables locales (dates
  fournies par le serveur) ; `main.rs` non modifié (`calendar` déjà injecté
  lignes 3773-3775). Les récompenses chiffrées du bonus quotidien restent
  non décodées (`?`), l'état `daily_claimed_once` reste local à l'écran.
- Prochain contrôle : parcours Événements avec fenêtre LiveOps de test et
  réclamation quotidienne sur deux jours consécutifs dans un profil isolé.
