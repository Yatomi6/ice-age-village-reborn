# R14 — Compléments de spécification UI Reborn (écrans secondaires)

## Résultat

- `docs/design/ui-reborn-ecrans.md` (nouveau) : compléments pour boutique,
  inventaire/collections, nurserie/élevage, carte/social, mini-jeux et
  résultat, pause/options/langue/aide, VIP/IAP/bonus quotidien, statut/nom/
  dialogue et popups de contexte. Chaque écran donne : zones en % de la zone
  utile (mesures sur captures 1168×730), tailles relatives, tokens de palette
  repris de `docs/design/ui-reborn.md`, hiérarchie/z-order, états
  (normal/actif/verrouillé capturés ; survol/appui/focus/inactif en décision
  de design), clavier/souris. Ce qui n'est pas couvert par les captures est
  marqué « à confirmer » ; aucune valeur de gameplay n'est inventée, seuls des
  exemples visibles servent d'unités de mise en page.
- Captures utilisées (lecture seule, hors dépôt) : #2, #4, #6–#9, #10–#13,
  #14–#19, #22–#24, #26–#28 dans
  `/home/yatomi/code/perso/ice-age-village-reborn/screenshots/`.
- Écrans sans capture, notés « à confirmer » : détail/confirmation d'achat
  boutique, détail de collection, panneau social complet, écran de résultat,
  pause/options/langue/aide/crédits, bonus quotidien/événements, statut et nom
  du village, états interactifs.

## Méthode et commandes

- `git status -sb` : branche `agent/spec-ui-ecrans` propre au départ.
- `./dev agent conflicts --mine` : 0 chemin partagé.
- Mesures : `magick` (conversion RGB brute) + scripts Python locaux hors dépôt
  (seuils de couleur et composantes connexes, échantillonnage 3 px) pour
  borner panneaux, cartes et boutons ; inspection visuelle des captures clés
  via des aperçus redimensionnés dans `/tmp` (non conservés dans le dépôt).
- Aucune capture copiée dans le dépôt ; aucun fichier hors périmètre modifié.

## Tests

- `bash tools/agent.sh env ./dev agent check` : exécuté, vert (tests Rust et
  tests Python OK ; changement documentaire uniquement, aucune crate ni outil
  touché).

## Limites

- Une seule résolution (1168 × 730) et un seul jeu de captures : pas de
  transitions, sons, états survol/appui/focus, ni plusieurs langues.
- Positions mesurées à ±2 px ; les zones « moyenne » sont estimées à l'œil.
  Le canvas de référence (938×522 vs 1168×730) reste à arbitrer.
- Les écrans absents et tous les états interactifs restent des décisions de
  design explicitement marquées « à confirmer », à valider sur capture dédiée
  avant comparaison pixel à pixel.
- Aucune valeur de gameplay, durée, coût ou seuil n'a été inventé ; ils
  restent portés par les tables locales et la sauvegarde.

## Prochaine action

Arbitrer le canvas de référence, puis capturer les écrans manquants (options,
statut/nom du village, social, bonus quotidien, résultat de mini-jeu, détail
d'achat) et les états survol/appui/focus pour lever les « à confirmer ».
