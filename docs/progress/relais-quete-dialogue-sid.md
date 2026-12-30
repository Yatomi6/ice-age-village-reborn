# Relais · lot `quete-dialogue-sid` (Sid immobile et fenêtre de dialogue)

Preuves et adresses : [research/182](../../research/182-quete-dialogue-sid.md).
Worktree `agent/quete-dialogue-sid`, base `main` = `ec41aab`.

## Séquence demandée par le propriétaire

Niveau 2 → retour au village → dialogue (file P55) → retour au village, caméra
sur Sid qui a la bulle → fenêtre de dialogue de Sid qui dit de cliquer sur la
quête.

Une première tentative ouvrait la fenêtre dès l'offre (`006c7be0` lu seul) :
**revertée** (`c031a99`), elle contredisait la séquence et faisait disparaître
la bulle.

## Acquis

1. **La fenêtre s'ouvre au retour au village.** Dans `draw` (`hud.rs`), quand
   la file P55 est finie (`second.actor() == Some(0)`, `story_actor`), après
   l'ancrage caméra sur Sid déjà en place (`focus_story_actor`, `006f611c` →
   `00499958`, `008699d4`), `show_quest(quest::OFFER_PHASE)` ouvre la
   présentation, une seule fois par quête (`quest_intro`). Source : `006c9af0`
   pose `+0x52` sur la définition (dump l. 447552), `006c7be0` la relit et
   entre dans `006c89b0(gestionnaire, +0x344, 0, 0)`.
2. **La bulle reste posée.** `006c89b0` n'efface que `+0x52` de la définition
   (dump l. 364 et 407 de son corps) : `show_quest` ne remet plus
   `quest_offer`/`quest_rect` à zéro.
3. **Le clic sur la bulle** garde son entrée, avec l'autre phase (`0071f160` →
   argument `1`) : `quest::OFFER_PHASE = Intro`, `quest::CLICK_PHASE = Tasks`
   (`quest.rs`, l. ~135).
4. **Sid reste arrêté.** `006cc798` → `006cd254` ne réactive le porteur que
   sur un passage de `+310` de nul à non nul : `village.rs` garde `offer_posed`
   et n'active qu'à la transition (`resumed_actor`). L'arrêt de `00499958`
   tient tant que l'offre est posée.
5. **Texte** : `Panel::load` (`Phase::Intro`) lit `def.loc_title`
   (`Quest_Title_Breeding1`) et `def.loc_intro` (`Quest_Intro_Breeding1`) dans
   `21_003` par `lang.get`, langue du profil : « A den is not a home until
   it's filled with the sounds of a screaming child. So let's get a baby
   sloth! ». Rien en dur.
6. **Ordre** inchangé : `close_panel` → `open_quests` → `after_level_panel_close`
   → `SecondScreen::open` (004d1858).

## Zones touchées (fichiers partagés)

- `hud.rs` : `quest_panel` en `RefCell` + champ `quest_intro` (l. 111-116,
  453-457), `draw` : crochet d'ouverture après l'ancrage caméra (l. ~508),
  dessin du panneau (l. ~545), `show_quest` passé en `&self` (l. ~955),
  `release_at` : test de zone puis phase (l. ~1075) et clic bulle (l. ~1105).
- `quest.rs` : constantes `OFFER_PHASE`/`CLICK_PHASE` + un test.
- `village.rs` : champ `offer_posed`, `resumed_actor`, activation du porteur
  dans `draw` (l. ~1520), un test.

## Entrées `UNKNOWNS` à ajouter (U038)

- La reprise de marche après fermeture (`01984190`) reste non datée : le
  porteur demeure arrêté tant que l'offre est posée, comme `006cc798`.
- L'instant exact où `0052e4cc` reprend son tick après la file P55 (attente de
  1000 ms puis zoom de 1000 ms, `00504e98`) n'est pas mesuré.

## Vérification

`cargo test --locked -p reborn-app quest` : 9 passés.
`cargo test --locked -p reborn-app village` : 60 passés (dont
`the_carrier_is_resumed_once_and_stays_stopped_under_the_bubble`).
`cargo test --locked -p reborn-app story` : 3 passés.
Aucun essai graphique (pas de Xvfb) : la séquence caméra sur Sid puis fenêtre
reste à juger à l'écran. Essai propriétaire requis.

```bash
cargo test --locked -p reborn-app quest
cargo test --locked -p reborn-app village
cargo test --locked -p reborn-app story
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
./dev check
```
