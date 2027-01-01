# Rachat d’animaux en P19

La [recherche 269](../../research/269-animaux-doublons.md) décrit le filtre
et le clic. La boutique recalcule les cartes selon la famille, les nids et
l’inventaire. Une pose confirmée enregistre le premier occupant. Un rachat
ajoute le compagnon à cet habitat ou réserve un nid pour son prochain petit.
Le prix et la monnaie de chaque carte suivent son offre et son effectif.

## Vérifications du 1er janvier

`bash tools/agent.sh env cargo test --locked -p reborn-app` donne 257 réussites
et 25 tests ignorés. Les tests sans cache couvrent les rangs, les remises,
les trois états du nid, l’inventaire et l’arrivée en cours.

Parcours graphiques avec Xvnc privé, `REBORN_P55_LANG=1`,
`REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh` et
`REBORN_TEST_CAPTURE=/tmp/animaux.jV2uM1vN`. Lancer chaque filtre avec
`cargo test --locked -p reborn-app <filtre> -- --ignored --nocapture`.
Pour market_locked_capture, ajouter `/locked.png` au chemin de capture.

- market_tabs_capture pose une nouvelle espèce puis rachète le compagnon
  en glands. Un seul habitat après les deux achats, deux occupants, carte
  bébé à la réouverture. Voir village-animal.png et compagnon-village.png.
- market_repurchase_with_three_members rejoue « Sauter le tuto » puis
  achète le quatrième paresseux. Le solde passe de 3 255 à 2 255 pièces.
  La nurserie contient un seul œuf et le même habitat montre les trois
  occupants et l’œuf. La carte disparaît, le compteur passe de 16/33 à
  15/32. Un second appel avec l’ancienne offre préserve les octets de la
  nurserie et le solde. Voir boutique-avant.png, boutique-apres.png,
  village-avant.png, village-apres.png et nurserie-apres.png.
- market_locked_capture, menu_capture, species_panels_and_second_nest,
  village_egg_lifecycle, probe_nursery, enlever_habitat_journey et
  debug_skip_tutorial_reaches_the_post_tutorial_village couvrent les
  parcours voisins.

Aucune nouvelle inconnue. Ce lot prévient les doublons en session.
Il ne fusionne pas d’anciens habitats. La persistance après relance,
la comparaison visuelle à l’original et l’essai propriétaire restent
à vérifier.

Après intégration, depuis la racine du dépôt principal, lancer
`REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`.
