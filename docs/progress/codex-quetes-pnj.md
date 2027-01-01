# Quêtes et porteurs après le tutoriel — 1er janvier 2027

[Sources et diagnostic](../../research/279-quetes-pnj.md) pour H et les
points 12, 14 et 16. Branche agent, sans modification des registres
partagés. Comparaison avec l'original et essai propriétaire en attente.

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

`cargo test --locked -p reborn-core village_objectives` et
`cargo test --locked -p reborn-app`. Avec DISPLAY virtuel et
REBORN_TEST_CACHE, relancer séparément les tests graphiques par
`cargo test --locked -p reborn-app FILTRE -- --ignored --nocapture`
avec les filtres `debug_skip_tutorial`, `goals_after_skip`,
`sid_bubble` et `go_to_private_cache`. Les quatre ont réussi.
REBORN_TEST_CAPTURE désigne un dossier privé existant.

## Inconnues à reporter par l'intégrateur

- U006 — le compteur et l'ouverture ordinaires sont documentés. Restent
  les variantes de notification, l'exception +11d et les acteurs 3 à 11
  de la branche g_preferSDFolder, hors village standard.
- U038 — les objectifs implémentés ici couvrent les formes unitaires
  observées, sans généralisation aux autres catégories ni aux quêtes
  spéciales. Le chemin des récompenses après les deux nouvelles quêtes
  reste à raccorder. Aucune chaîne de remplacement pour Quest_NewQuest.

## Lancement depuis la racine du worktree

```bash
REBORN_P55_LANG=1 REBORN_DEBUG_MENU=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
