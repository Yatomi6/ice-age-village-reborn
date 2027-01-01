# Quêtes et porteurs après le tutoriel — 1er janvier 2027

[Sources et diagnostic](../../research/279-quetes-pnj.md) pour H et les
points 12, 14 et 16. Branche agent, sans modification des registres
partagés. Comparaison avec l'original et essai propriétaire en attente.

## Sous-tranche P8 et GO — 1er janvier 2027

- `research/281-quetes-go.md` documente les gardes de `006cddc0`, le clic de
  `006cd734`, les routes `0050bf6c` / `006d048c`, ainsi que les sources P8.
- `quest.rs` choisit les fiches 15/16/17, dessine la coche de la fiche 14,
  calcule le hit-test GO par tâche et ouvre le catalogue ou le cadrage caméra
  seulement à partir des données `21_001` / `21_004` et du village chargé.
- Après GO kind 4/11/12/29/30/48, `004d1404` installe le pointeur orange 52
  suivi de la cible; le test privé vérifie l'ancre après le pan et exporte
  `/tmp/quest-go-arrow-after.png` (capture isolée du marqueur). La propagation
  complète de l'invalidation `UI+0x188a` et les kinds spéciaux 44/45/50/51
  restent hors de cette tranche.
- Le pointeur mémorise maintenant sa quête et sa tâche; le HUD le retire dès
  que `QuestLog::is_task_done` confirme l'objectif. Le test privé reproduit
  l'ancien maintien de la flèche et passe avec cette invalidation ciblée.
- La taille signalée pour la paroi peinte n'a pas été modifiée : GO ne
  change que le cadrage, et l'échelle objet `004c78b8` reste à vérifier
  ligne-à-ligne et contre une capture originale ([107] et [281]). Aucun facteur
  n'est ajouté; une entrée U098 est à intégrer au registre partagé.
- Le garde initial `DAT_019b2b90` est zéro en `.bss` de l'ELF ARM64, sans
  écriture dans le dump; le chemin standard autorise donc le marqueur au boot.
- Le test privé `go_to_placement_private_cache` vérifie les GO kind 4/29,
  le hit-test, le déplacement de caméra et l'événement de complétion.
  Captures privées : `/tmp/quest-go-placement-fr.png`,
  `/tmp/quest-go-p8-fr.png`, `/tmp/quest-go-p8-done-fr.png`.
- `on_village_placed`, les événements d'entité et le kind 38 d'incrément
  parcourent toutes les quêtes commencées ; le kind 38 n'est émis qu'à la pose
  confirmée depuis un inventaire non vide.
- Le Skip (fiches 21/22, `MainSkip` / `Quest_SkipBTN`, `006d03fc`), les
  transitions kind 2 `UP8_HomeTree1_Task1` / `Decoration2_Task1` /
  `UP1Decoration2_Task1`, P19 catégorie 10 et les destinations collection/
  sociales restent dans U038 ; aucune destination de remplacement n'est
  inventée. Aucune entrée `UNKNOWNS.md` n'est ajoutée ici, ce registre étant
  réservé à l'intégrateur.

## Parcours vérifiés

- Avec le cache privé et un écran Xvnc 1280 × 720, le bouton Objectifs
  porte un 1 pendant la réplique de Sid. Un relâchement sur sa bulle
  ouvre P24. Accepter ouvre P8 et le bandeau glisse jusqu'au bas du cadre.
- F1, Progression, Sauter le tuto, puis fermer le menu. Le compteur
  indique 2. Sid et Manny ont chacun une bulle. Les deux rangs du tiroir
  ouvrent la présentation puis les tâches de la bonne quête.
- Après injection de l'événement de famille complète dans le test, le
  journal retire CompleteFamily1 et propose KungFuScrat1. L'essai manuel
  ne couvre pas un second élevage complet ni le parcours du mini-jeu.
- Captures privées hors Git dans `/tmp/pnj.XOQQ4uOv`, notamment
  `sid.png`, `indice-debut.png`, `indice-fin.png`, `village.png`,
  `onglet-test.png`, `intro-1.png` et `taches-1.png`.

## Contrôles

- `cargo test --locked -p reborn-core` : 139 tests unitaires et 12 tests
  d'intégration réussis.
- `cargo test --locked -p reborn-app` : 314 réussis, 32 ignorés (fixtures
  graphiques/cache privé).
- `rustfmt --edition 2021 --config skip_children=true --check` sur
  `quest.rs`, `hud.rs`, `village.rs`, `movement.rs` et les formats : réussi.
  `loading.rs` et `reborn-core::quests` conservent un écart rustfmt antérieur ;
  aucun reformatage global n'a été appliqué.
- Avec `REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh`, les tests graphiques
  `go_to_private_cache` et `go_to_placement_private_cache` ont réussi et
  écrit leurs captures dans `/tmp`.
- `./dev check` est réservé à la vérification unique après les commits ; son
  résultat figure dans la réponse finale. La comparaison originale et l'essai
  propriétaire restent en attente.

## Inconnues à reporter par l'intégrateur

- U006 — le compteur et l'ouverture ordinaires sont documentés. Restent
  les variantes de notification, l'exception +11d et les acteurs 3 à 11
  de la branche g_preferSDFolder, hors village standard.
- U038 — la sous-tranche P8/GO est implémentée pour les routes P19 simples et
  les cibles kind 4/29. Restent le Skip et son coût, P19 catégorie 10, P21,
  collections, services sociaux, récompenses, l'invalidation complète du
  pointeur `UI+0x188a`, les kinds spéciaux 44/45/50/51 et `Quest_NewQuest`.

## Lancement depuis la racine du worktree

```bash
REBORN_P55_LANG=1 REBORN_DEBUG_MENU=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
