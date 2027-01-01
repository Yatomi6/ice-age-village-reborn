# Achats et naissances hors tutoriel

Le parcours et les adresses sont dans la [recherche 267](../../research/267-achats-bebes.md).
Le clic de P6 passe par la sélection du village. Le titre reste le nom
localisé de l’espèce. Le libellé de bébé appartient au bouton, et P30
utilise le gabarit de la langue. La naissance libère le nid concerné
et le petit rejoint son habitat après P54.

## Vérifications

- `cargo test --locked -p reborn-app` sans cache, 241 réussites et 20 tests ignorés.
- Tests graphiques séparés sur écran virtuel avec le cache local et
  `REBORN_TEST_CAPTURE` dans `/tmp/achats-bebes-266/`, hors dépôt.
- `probe_nursery` contrôle le clic, le débit unique et la suite du tutoriel
  puis le nouvel achat en jeu libre. Voir p6.png, p30.png, p54.png et p54-naissance.png.
- `species_panels_and_second_nest` ouvre les fiches par modèle, vérifie
  les offres, achète le compagnon puis un bébé d’une seconde espèce
  avec des glands. Le premier œuf reste en place. Voir p30-nid2.png.
- `market_tabs_capture` et `market_locked_capture` vérifient les sections,
  les achats et les verrous. Comparer onglet-0.png et p19-adulte.png.
  Ces tests isolent la boutique et ne valident pas le fond du village.
- `menu_capture` et `enlever_habitat_journey` couvrent aussi les menus,
  le rangement et la repose de l’habitat.

## À transmettre à l’intégrateur

U077 peut être réévaluée avec les planches complètes AuroraX du cache.
U078 reste ouverte pour les huit modèles sans offre de 21_002.
Leur fiche ne porte aucun prix et tout achat est refusé. Pas de nouvelle
entrée au registre partagé. Les effectifs en jeu libre sont suivis en
mémoire par espèce. Deux habitats de même espèce ne sont pas distingués.
La persistance après relance n’est pas validée par ces parcours.

La référence privée /tmp/ref-eclosion.png était absente. La comparaison
avec l’original et l’essai du propriétaire restent à faire après intégration.

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
