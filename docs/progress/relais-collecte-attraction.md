# Relais — lot `collecte-attraction`

## Fait

- `Placement::production_ms` = `21_001` `ints[0]` du modèle (`0073b5fc` →
  `+0xe8`), pour les objets fixes de `start.data` comme pour l'habitat.
- `attraction_start_ms` = instant du chargement du village (`[objet+8]`,
  `0073d19c`), lue par `0073dba0` : la production de l'attraction dure donc la
  durée de son modèle, puis la pastille `24_004` `0x2e` (image 185) s'affiche
  au-dessus d'elle, au même point que celle de l'habitat
  (`badge_pose` + `badge_point(BADGE_LABEL_HEIGHT × zoom)`).
- `Village::harvest_attraction(now_ms)` repose l'origine du minuteur.
- Test : `loading::village::tests::the_attraction_timer_starts_at_load_and_restarts_after_harvest`.
- `cargo test --locked -p reborn-app loading::` : 165 passés, 0 échec.

## Ouvert (à ne pas inventer)

1. **Le clic de récolte** : aucun gestionnaire de clic sur la pastille n'existe
   dans `village.rs` (l'habitat n'en a pas non plus) et le câblage passe par
   `main.rs`, interdit à ce lot. `harvest_attraction` est prêt à être appelé.
2. **Le gain de la récolte** : la table des gains par attraction n'a pas été
   lue (function `0070ce1c` « +gain volant » repérée, contenu non extrait).
   Aucune valeur n'est écrite en dur ; entrée UNKNOWNS proposée.
3. **La hauteur de la pastille (point 26)** : le terme `[objet+0x350]` (hauteur
   mesurée de l'étiquette de nom, métriques `0078b8e8`/`0078baac`) reste
   approché par la constante `BADGE_LABEL_HEIGHT = -90.5` : la valeur exacte
   dépend des métriques de la police de la définition et n'a pas été recalculée
   ici. Rien changé sur ce point dans ce lot.

## Correction du 31 décembre (retour propriétaire : aucune pastille sur le mur peint)

Le premier commit n'avait **pas** inclus `village.rs` : seule la documentation
était partie. Le code est réécrit et recommité ici.

- Attraction du profil neuf identifiée : **`fun_stonedrawingwall`** (type 1,
  `21_001` `ints[0] = 300002` ms ≈ **5 min 0,002 s**, sprite 200, 3 × 3), le
  « mur peint » du village de départ. Les `deco_*` ont `ints[0] = 0` (aucun
  minuteur), les autres `fun_*` des durées de 180 000 ms à 172 800 000 ms.
- Le délai à attendre avant la pastille est donc **5 minutes**, pas quelques
  secondes : `0073dba0` rend `durée du modèle / [DAT_019ac2d8+0x920]` moins le
  temps écoulé depuis `[objet+8]`.
- `24_004` (`quest::SHEET_KEY`) est chargée sans condition au chargement
  (`village.rs:1160`) ; `Projection::load` n'est appelé qu'une fois par
  session (`loading.rs:271`), donc l'origine du minuteur ne se remet pas à zéro
  à chaque image.
- Vérifié : `cargo test --locked -p reborn-app loading::village::` → 76 passés.
  Non vérifié : le rendu à l'écran (pas de `xvfb-run` sur cette machine, et
  `Projection::load` exige un contexte graphique macroquad).
