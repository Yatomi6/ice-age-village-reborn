# Relais · lot `quete-dialogue-sid-2` — P24 ne s'ouvre plus trop tôt, dialogue non sourcé

Preuves et adresses : [research/189](../../research/189-quete-dialogue-sid-2.md).
Worktree `agent/quete-dialogue-sid-2`, base `main` = `f5184ec`.

## Ce que demandait le propriétaire (essai du 30 décembre)

Au retour au village : une fenêtre de dialogue de Sid qui dit de cliquer, pas le
panneau P24. P24 **uniquement** au clic de la bulle. Sid reste immobile.

## Acquis du lot

1. **Le retour au village n'ouvre plus rien.** L'appel
   `show_quest(quest::OFFER_PHASE)` de `hud.rs` (champ `quest_intro` supprimé)
   est retiré : plus de panneau P24 automatique. L'ancrage caméra sur Sid
   (`focus_story_actor`, `006f611c` → `00499958`) et la bulle posée restent.
2. **Le clic de la bulle est la seule entrée de P24.** La décision est isolée
   dans `clicked_panel_phase(bubble_hit, story_actor)` (`hud.rs`) : elle exige
   un clic dans le rectangle de la bulle **et** la file P55 finie sur Sid.
3. **Phase du panneau au clic : `Phase::Intro`** (`quest::CLICK_PHASE`),
   c'est-à-dire la présentation (titre, texte d'introduction, bouton
   d'acceptation, `19_024.bin`) ; l'acceptation mène aux tâches
   (`QuestAction::AcceptIntro`, `19_008.bin`), déjà en place. Motif : le
   troisième argument de `006c89b0` (`0` depuis `006c7be0`, `1` depuis
   `0071f160`) **n'est pas lu** dans les 519 lignes de son corps — les deux
   appelants ouvrent le même panneau, dont la fiche suit l'état de la quête.
   La lecture « argument 0 → Intro, argument 1 → Tasks » de 182 tombe.
   `quest::OFFER_PHASE` est supprimée.
4. **Le dialogue de Sid n'est pas écrit.** Aucune clé `.LANG` (FR ni EN) ne
   parle de cliquer sur la quête ; `TutorialsTutorial_Quest_QuestGiver` existe
   dans les `.LANG` et dans `libiceage.so` mais n'est citée par aucune des
   20 233 fonctions décompilées ni pointée dans le `.so`. Écran et déclencheur
   ne sont donc pas sourçables : rien n'a été inventé (entrée `UNKNOWNS`
   ci-dessous).
5. **Sid reste immobile** : `resumed_actor` de `village.rs` n'a pas été touché.

## Zones touchées (fichiers partagés)

- `hud.rs` : `draw` — suppression du bloc d'ouverture automatique du panneau
  (l. ~556-568), commentaire du retour au village réécrit ; `release_at` —
  calcul `story_actor` / `bubble` puis `clicked_panel_phase` (l. ~1193-1210) ;
  nouveau `clicked_panel_phase` avant `mod tests` (l. ~1296) ; champ
  `quest_intro` supprimé (l. 141-146 et 493) ; nouveau test
  `the_quest_panel_opens_on_the_bubble_click_only`.
- `quest.rs` : `OFFER_PHASE` supprimée, `CLICK_PHASE = Phase::Intro`
  (l. 131-142), test `the_bubble_click_opens_the_intro_phase`.
- `intro.rs` : **non modifié**.

## Entrées `UNKNOWNS` à ajouter (U038)

- **U038 — fenêtre de dialogue de Sid avant P24 (bloquant pour le propriétaire).**
  Le propriétaire attend au retour au village une réplique de Sid disant de
  cliquer sur la quête. Non sourcé : aucune valeur des `22.pak_*.bin` (FR ou EN)
  ne mentionne le clic sur la quête ; `Quest_Hint_Breeding1` =
  « ASTUCE : Chaque famille est composée 2 parents et 2 enfants. » n'en parle
  pas ; `TutorialsTutorial_Quest_QuestGiver` (FR : « Viens ! Qu'on connecte nos
  cerveaux brillants pour savoir par quoi commencer ! ») est présent dans les
  `.LANG` et dans `libiceage.so` (0x1759948) mais n'est cité par aucune
  fonction décompilée et n'a aucun pointeur dans le `.so` : l'écran qui
  l'affiche et son déclencheur restent inconnus. Pistes : `00685b04`
  (dispatch des bulles tuto, textes lus par nom d'animation, cas 0xe =
  `ani_sloth2`), `006f8930` (panneaux tuto, cas 1 → `006f9fc8`), et
  `panels/19_055.bin` (P55, cas 55 de `005e1844`). Chiffré : 0 clé candidate
  confirmée sur 1 attendue ; 2 fonctions de dispatch identifiées, aucune ne
  charge la réplique.
- **U038 (rappel)** — le troisième argument de `006c89b0` (`param_3`) n'est pas
  lu : la sémantique des deux appels (`006c7be0` avec `0`, `0071f160` avec `1`)
  reste à établir. Le client ne s'en sert plus : une seule entrée, le clic.

## Vérification

`cargo test --locked -p reborn-app quest` : 13 passés, 1 ignoré.
`cargo test --locked -p reborn-app story` : 3 passés.
`cargo test --locked -p reborn-app` : 143 passés, 1 ignoré.
Aucun essai graphique (pas de Xvfb) : la séquence « retour au village sans
panneau, puis clic sur la bulle → présentation » reste à juger à l'écran.
Essai propriétaire requis. `./dev check` passé en fin de lot.

```bash
cargo test --locked -p reborn-app quest
cargo test --locked -p reborn-app story
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
./dev check
```
