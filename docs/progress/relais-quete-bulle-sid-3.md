# Relais · lot `quete-bulle-sid-3` (bulle de quête sur Sid)

Preuves et adresses : [research/175](../../research/175-quete-bulle-sid-3.md).
Worktree `agent/quete-bulle-sid-3`, base `main` = `84acc3d`.

## Acquis

1. **Bulle trop basse — cause chiffrée.** L'aframe de l'animation 48 n'a
   aucun offset (`(0, 0)`). Le dessin `0071e6bc` (ELF `0x61e79c`–`0x61e7c4`)
   ajoute au point de l'acteur `rect.y × monde × zoom`, où `rect` est le
   rectangle 0 de l'image courante **du corps** (`0078baac`) ; le corps, lui,
   garde son `× 0,75` (`0071c050`). Sid `46_005`, frame d'arrêt 41, rect 0
   `(−17, −74, 29, 79)` → **−74 px locaux**, soit **−139 px au zoom 1,884**.
   Le client pose la bulle 139 px trop bas. Formule et test ajoutés dans
   `quest.rs` (`quest::marker_lift`).

2. **Texte de P24 lisible.** Titre (`00542d64`), corps (`00543028`) et
   bouton (`005e0050`) posent tous une ombre noire à `(+1, +1)`, alpha
   × 0,3333, avant la palette 0 (blanc). Le client ne la posait que pour le
   bouton : blanc sans ombre sur le panneau bleu clair `0xFF29ACFF`
   (28_002 frame 48). `Caption::paint` applique maintenant l'ombre à
   `Plain` et `Button` ; `Task` reste sans ombre (variante 1 de 006ce860).

## À appliquer par l'intégrateur (fichiers d'autres lots)

- `village.rs`, bulle : la poser à `[pivot[0], pivot[1] + lift]` avec
  `lift = quest::marker_lift(rect.y, world_zoom(stage, zoom))`, `rect.y`
  lu sur la frame courante du corps (`BspriteHeader::frames[frame].rects`
  ou `bounds` — `0078baac` lit le rectangle 0 de la frame ; `bounds.y`
  donne −79, même signe). Appliquer le même `pivot` relevé à l'icône, à
  `marker_rect` et au test `inside` (ils suivent déjà `pivot`).
- `village.rs`, marche : supprimer/réserver la réactivation du porteur
  (`herd.activate(offer.actor, now)`) quand `006f611c` vient de l'arrêter ;
  c'est elle qui fait repartir Sid après `00499958`. Le porteur doit
  rester arrêté pendant la fenêtre de dialogue.
- `hud.rs` : ouvrir le dialogue de la quête (`006c89b0`, déjà implémenté
  par `show_quest(Phase::Intro)`) au moment de l'offre (`006c7be0` →
  `006c89b0`) et non seulement au clic sur la bulle, si l'on suit la
  branche `006c750c`.

## Entrées `UNKNOWNS` proposées

- U038 : l'instant exact d'ouverture automatique du dialogue de quête
  (`006c750c` → `006c7be0` → `006c89b0`) et son ordre vis-à-vis de
  `004e7784` restent à dater ; le client n'ouvre P24 que sur clic.
- U038 : le lift `0071e6bc` est établi à l'assembleur mais pas encore
  mesuré sur une capture de l'original (pas de capture du 30 décembre).

## Vérification

`cargo test --locked -p reborn-app quest` : 7 tests passés (dont le nouveau
`the_bubble_is_lifted_by_the_body_rect`). `cargo test --locked -p reborn-app
story` : 3 passés. Contrôle complet `./dev check` en fin de lot.
Aucun essai graphique : pas de Xvfb sur la machine, l'appli lancée sur :0
n'a pas été pilotée jusqu'au niveau 2. Essai propriétaire requis.

```bash
cargo test --locked -p reborn-app quest
cargo test --locked -p reborn-app story
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
./dev check
```
