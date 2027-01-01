# Achats et naissances hors tutoriel

Le parcours et les adresses sont dans la [recherche 267](../../research/267-achats-bebes.md).
Le clic de P6 passe par la sélection du village. Le titre reste le nom
localisé de l’espèce. Le libellé de bébé appartient au bouton, et P30
utilise le gabarit de la langue. La naissance libère le nid concerné
et le petit rejoint son habitat après P54.

## Vérifications

- `cargo test --locked -p reborn-app` sans cache, 241 réussites et 21 tests ignorés.
- Tests graphiques séparés sur écran virtuel avec le cache local et
  `REBORN_TEST_CAPTURE` dans `/tmp/birth267/`, hors dépôt.
- `probe_nursery` contrôle le clic, le débit unique et la suite du tutoriel
  puis le nouvel achat en jeu libre. Voir p6.png, p30.png, p54.png et p54-naissance.png.
- `species_panels_and_second_nest` ouvre les fiches par modèle, vérifie
  les offres, achète le compagnon puis un bébé d’une seconde espèce
  avec des glands. Le premier œuf reste en place. Voir p30-nid2.png.
- `market_tabs_capture` et `market_locked_capture` vérifient les sections,
  les achats et les verrous. Comparer onglet-0.png et p19-famille-complete.png.
  Ces tests isolent la boutique et ne valident pas le fond du village.
- `menu_capture` et `enlever_habitat_journey` couvrent aussi les menus,
  le rangement et la repose de l’habitat.

## Retour du propriétaire

Le catalogue ordinaire exclut les familles de quatre membres, même à
niveau et onglet inchangés. Le prix, la pose et la monnaie de la carte
suivante restent ceux de son offre. Vérification avec une puis deux
familles complètes dans `market_tabs_capture`.

Le test `village_egg_lifecycle` utilise les deux durées lues dans
21_001. Le profil de contrôle donne 29 999 ms puis 129 600 000 ms.
L’horloge est avancée jusqu’à la limite exacte, puis une milliseconde
après. La pastille change et le nombre d’occupants reste à deux.
Sur une autre branche du test, le premier petit arrive avec le zoom et
les cœurs. Le deuxième œuf est accéléré puis ouvert par le relâchement
sur sa pastille dans LoadingScreen. Le test `harvest_journey` vérifie
aussi le ramassage ordinaire. Captures dans le même dossier privé,
incubation.png, pret.png, expire.png, fendu.png et naissance-2000.png.

`cargo test --locked -p reborn-core egg_deadlines` contrôle les deux
échéances et le recalage de départ après accélération sans cache.
Les animations sont documentées dans la recherche 267. L’action de
récupération du bébé après expiration reste hors de ce lot. Le bouton
de P30 montre le libellé original, sans paiement ni récupération.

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
