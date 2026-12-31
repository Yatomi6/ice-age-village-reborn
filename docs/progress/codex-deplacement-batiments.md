# Déplacement des bâtiments et décorations

Branche agent/codex-deplacement-batiments, 1er janvier 2027.
[Sources et branchements](../../research/254-deplacement-batiments.md).
Tranche ouverte, comparaison avec l’original et essai propriétaire en attente.

## Parcours reproduit

Deux parcours du client sur Xvnc 1280 × 720, avec le cache privé et
la langue 1, sans écriture de profil. Captures dans /tmp uniquement.

- P55, tiroir, boutique, achat du premier habitat. Faire glisser le terrain
  pour modifier la proposition ou toucher une autre case. La croix reste
  grisée. Valider et sélectionner l’habitat à sa nouvelle position.
- Compagnon, niveau 2, répliques, quête, nurserie, accélération, éclosion,
  récompense et fermeture du panneau du nom.
- Village libre, toucher l’empreinte au sol, puis Déplacer. Essais de la
  croix rouge sur l’habitat et de la coche sur l’habitat, la paroi peinte,
  un sapin et une route. Les occupants suivent l’habitat. Les raccords
  changent après confirmation de la route. Le bouton de rotation de la
  route est grisé. Le rangement reste hors périmètre.
- Après les captures, mutualisation du test de clic, validation des fiches
  chargées et correction du bord supérieur de la barre. Ces derniers
  ajustements ont été testés par la suite Rust, sans nouvelle capture.

Tests en cours de travail avec `cargo test --locked -p reborn-app`,
205 réussites, 8 ignorés. Les tests de grille, de projection et de
profondeur fonctionnent sans cache. Vérification finale par `./dev check`
seul, car la commande agent finish exécute aussi tools/check.sh.

## Flèches, rotation et zoom

[Sources et adaptation Linux](../../research/255-fleches-rotation-zoom.md).
Nouveau parcours sur Xvnc 1280 × 720, captures privées sous /tmp.
Les quatre flèches suivent les côtés de l’empreinte pendant la pose.
Contrôle à la molette aux deux limites du zoom et en village libre.
Le bouton bleu retourne le premier habitat avec son occupant, puis la
paroi peinte en village libre. Les deux orientations sont conservées
après validation dans la session. La rotation reste désactivée sur route.

La molette change la hauteur visible d’une rangée de grille par cran.
Le pincement a été testé par calcul, sans appareil tactile.
`cargo test --locked -p reborn-app` donne 209 réussites et 8 tests ignorés.
DEP-SAVE concerne aussi l’orientation.

## Clic, glissement, sélection et récolte

[Sources et traitement des entrées](../../research/256-selection-village.md).
Deux parcours du tutoriel et du village libre sur Xvnc 1280 × 720.
Captures privées dans /tmp, aucune écriture de profil.

- Glissement à gauche et vers le bas en H3, terrain fixe, losange de
  pose bleu et flèches. Rotation par appui et levée sans délai. Coche
  acceptée avec un écart de sept pixels horizontaux. En déplacement
  libre, rotation puis annulation par la croix avec de légers écarts.
- P6 et P7, contour bleu pendant la sélection. Contrôle du changement
  de frame à l’appui sur les croix et les boutons de fiche. Enlever
  reste sans action de rangement. Correction vérifiée sur P7 après
  exclusion des icônes du contrôle des variantes de boutons.
- Après le tutoriel, clic sur le corps de l’habitat prêt, solde passé
  de 3 140 à 3 195, pastille retirée et aucune fiche. Au clic suivant
  P6 montre le nouveau décompte. Sur le second parcours, clic sur
  la pastille, solde passé de 3 139 à 3 193. Une fois les deux
  productions prêtes, clic sur la paroi peinte, solde à 3 423 et
  pastille toujours visible sur l’habitat.
- Après ces essais, séparation de la disponibilité et du dessin de la
  pastille, extraction et tests des calculs de pointage.
  `cargo test --locked -p reborn-app` donne 212 réussites et 8 tests
  ignorés. Les 11 tests ciblés de simulation du moteur passent aussi.

La récolte couvre le profil jouable actuel, sans VIP, jusqu’au premier
bébé. Les boutons de guidage du tutoriel gardent la priorité. Les
modifications restent en mémoire, voir DEP-SAVE.

## UNKNOWNS à intégrer

Le registre racine est réservé à l’intégrateur. Ces entrées sont ouvertes.

| Repère | Question et impact | Preuve recherchée |
|---|---|---|
| DEP-CAM | Fréquence du rappel du marché, limites du panoramique libre et défilement automatique en bord de vue. Le client suit le centre au glissement et le point touché au clic. | Trace de 004d1da8, 00532094, 006e4084 et 0052f2b8 en pose. |
| DEP-PRISE | Condition de la prise directe hors fiches, états bloquant la sélection et variantes de panneaux. Le client couvre les types 0, 1 et 2 du profil chargé par P6/P7. P7 est partiel, notamment pour le bonus. | Origine de w21 en 004ad064, drapeaux 0073d204/254, variantes P86 et rendu 0056ee60. |
| DEP-SAVE | Comment identifier durablement les objets de start.data et ceux nouvellement achetés dans IceAgeMap sans écraser un village distinct ? Le déplacement reste en mémoire, même avec REBORN_SAVE_ON=1. | Comparer deux sauvegardes privées avant et après 004dca2c, relier la reprise de carte et les objets de la scène. |

## Lancer depuis le worktree

```bash
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
