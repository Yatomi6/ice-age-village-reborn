# Menu du village libre

[Sources et rappels](../../research/257-menu.md) · [Limites U061 à U064](../../UNKNOWNS.md)

En village libre, ouvrir le tiroir puis toucher le libellé 98 du bouton 91.
P12 intercepte les entrées du village. La croix et Retour arrière remontent
jusqu'au village. Les horloges continuent. La consigne Boutique conserve
l'exclusivité pendant le guidage.

- P16 donne accès au son et aux effets (46), aux notifications (35),
  à la langue (27) et aux alertes (112). Réglages de session uniquement.
  Le changement de langue couvre le menu, P0 et les quêtes pour les neuf
  langues de l'atlas latin et cyrillique.
- P25 donne accès aux quatre catégories de P26 et au contact P108.
  P34 présente les crédits. Les services externes restent inactifs.
- Seul le profil neuf est couvert. Deux boutons restent sans texte en
  français. Le gris des commandes indisponibles reste à établir.

## Contrôles dans le worktree

- `cargo test --locked -p reborn-app` donne 218 succès et 9 tests ignorés.
- `REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh` sur écran
  virtuel 1280 × 720. Pendant le guidage, Options reste bloqué et Boutique
  ouvre P19.
- `REBORN_P55_LANG=1 REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh REBORN_TEST_CAPTURE=/tmp/cmenu cargo test --locked -p reborn-app menu_capture -- --ignored`
  passe sur le cache local. Village libre préparé par le test, parcours des
  dix panneaux, treize captures privées dans /tmp/cmenu, dont quatre pour P26.
  Vérification visuelle contre les tables et les branches du binaire.
  Comparaison avec des captures de l'original et essai propriétaire encore à faire.

## Autres boutons du tiroir en village libre

[Sources et embranchements](../../research/258-tiroir.md) · [U065 à U067](../../UNKNOWNS.md)

- Boutique ouvre les animaux du niveau, avec défilement vertical et
  retournement des fiches. Seule l’adoption pour la première famille
  disponible est raccordée. Les autres catégories et le placement
  d’une nouvelle espèce restent ouverts.
- Nurserie ouvre les trois nids. Le premier permet de choisir le bébé
  en boutique. Après adoption, le compte à rebours continue dans le
  village. L’accélération demande confirmation. Après éclosion du
  deuxième bébé, la réunion montre les quatre membres et le bouton
  central revient au village. État de session uniquement.
- Inventaire vide du profil neuf, onglet Collections, glissement
  horizontal et retour. Les récompenses sont affichées sans attribution.
  Amis reste verrouillé.

Depuis ce worktree, après les consignes du tutoriel, ouvrir le tiroir
en bas à droite avec le lancement suivant.

```bash
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

`cargo test --locked -p reborn-app` donne 219 succès et 9 ignorés.
Deux tests privés relancés sur écran virtuel 1280 × 720 passent.
`menu_capture` prépare un village libre de niveau 2 avec trois membres,
contrôle le verrou social, les fiches du marché, le manque de glands,
l’adoption, l’annulation, la réouverture, les débits, la navigation
entre onglets, l’éclosion, la réunion et la fermeture.
`probe_nursery_opens_with_first_egg_and_charges_once` couvre le premier
œuf guidé. Captures privées dans /tmp/cmenu, dont tiroir-3001.png
pour le manque de glands et tiroir-3004.png pour la réunion. Comparaison
directe aux captures de l’original et essai propriétaire encore attendus.

## Catalogue et pose dans le village libre

[Sources et filtrage du catalogue](../../research/259-boutique-libre.md).
Depuis le tiroir après le tutoriel, ouvrir la boutique, cliquer ou
faire glisser la colonne des sections et faire glisser la grille.
Les cartes futures portent le niveau requis. La police du profil
français est 1_006 pour les catégories, titres et prix. Le bouton de prix
d’une attraction ou décoration disponible ouvre la pose. La croix annule
et la coche valide la case et le débit. Les changements restent en mémoire.

Sur écran virtuel 1280 × 720, le test privé de niveau 2 parcourt
Animaux (24 sur 41), Attractions (10 sur 17), Décorations (17 sur 46),
Spécial et Nouveautés. Amis reste inaccessible. Le plafond de la table
est 20 sur ce profil. Les 27 aperçus des deux catégories de construction
sont testés, avec achat, double confirmation, refus sans fonds et
annulation sur la première carte de chacune. Captures de début et fin
de liste et de pose dans /tmp/cmenu, hors dépôt. La comparaison directe
avec l’original et l’essai du propriétaire restent à faire.

- `cargo test --locked -p reborn-core shop::` donne 4 succès.
- `cargo test --locked -p reborn-app` donne 219 succès et 9 ignorés.
- Les tests privés `menu_capture` et
  `probe_nursery_opens_with_first_egg_and_charges_once` passent séparément.
- U065 et U068 restent ouverts, notamment pour l'achat d'autres familles,
  les articles spéciaux et la persistance. L’adoption de la première famille
  conserve son parcours par le nid libre.

## Récolte et niveaux dans le village libre

[Sources de la production, de P11 et des suites](../../research/260-recolte-niveaux.md).
Après le guidage de la nurserie, attendre l'indicateur de production
de l'habitat. Cliquer sur la pièce. Elle rebondit et une pomme reste
affichée sur la pastille, même quand la pièce a rejoint le solde.
Cliquer sur la pomme pour nourrir les animaux, faire apparaître
l'étoile et relancer le minuteur. Chaque gain se ramasse au clic
ou automatiquement après cinq secondes puis rejoint la barre. Vérifier le pourcentage
temporaire, le retour du nom et la reprise de production. Une montée
ouvre P11. Continuer donne la main à la suite de niveau si elle existe,
avec une seconde d'attente aux niveaux 4 et 6. Le guidage du niveau 2
conserve le passage par la quête. Amis reste verrouillé.

- `cargo test --locked -p reborn-app` donne 222 succès et 11 ignorés.
- Sur écran virtuel 1280 × 720, avec le cache privé, exécution séparée
  par `cargo test --locked -p reborn-app <nom> -- --ignored`.
  Les quatre tests passent. `harvest_journey` avance le temps de
  production, vérifie le crédit manuel et automatique, le redémarrage,
  le franchissement du seuil par une étoile et le refus du double crédit.
  `level_journey` injecte l'XP pour passer de 2 à 30, vérifie les clics,
  le délai et la longueur de chaque dialogue pris en charge.
  `menu_capture` et `probe_nursery_opens_with_first_egg_and_charges_once`
  couvrent le tiroir et le parcours de la nurserie.
- Captures privées dans /tmp/cmenu. Comparer gain-0-24 et zoom-0
  pour la pièce, gain-1-24 et zoom-1 pour l'étoile, à temps identique
  et zooms 1 et 1,6. La pastille et les gains gardent leur taille
  écran. Le test compare aussi pixel par pixel les gains isolés aux
  zooms 1 et 2, caméra centrée et temps identique. Il rejette un clic
  extérieur à la taille réduite au zoom 2. Les captures niveau et suite
  couvrent les panneaux et dialogues. Le parcours
  accéléré ne valide pas toutes les quêtes d'une partie complète.
  Comparaison directe avec l'original et essai propriétaire encore attendus.
  Voir U069 et U070. Les cases dont le cache ne permet pas de résoudre
  la frame restent sans image. Aucun tutoriel conditionné à un service
  non vérifié n'est forcé par le seul niveau.

## Attractions et accélération des tests

[Sources du panneau P7](../../research/261-production-attractions.md).
Cliquer sur une attraction en cours de production. Vérifier en bas du
panneau les pièces par cycle avec le bonus des décorations et le temps
restant, puis le passage à l’état prêt. Les deux valeurs sont propres à
l'objet sélectionné. Une décoration ne reçoit pas cette ligne.

`REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh --xp 10`
multiplie les gains d'XP crédités par dix pour cette session. Remplacer
10 par un entier strictement positif. Sans option, les gains restent
inchangés. Cette option de test ne change pas les données des fiches,
les pièces, les seuils ou la sortie guidée vers le niveau 2. Comme dans
[260](../../research/260-recolte-niveaux.md), le compteur repart à zéro
au franchissement du seuil, sans report du surplus.

- `cargo test --locked -p reborn-app` donne 223 succès et 12 ignorés.
- `python3 -m unittest discover -s tools -p 'test_infra_game_args.py'`
  donne trois succès. Lancement vérifié avec et sans option sur écran
  virtuel, refus de zéro contrôlé avant le démarrage.
- Les cinq parcours privés passent séparément. Aux quatre précédents
  s'ajoute `attraction_panel_journey`, avec vérification du rendement
  par rapport à la récolte, décompte, échéance, fermeture et décoration.
  `level_journey` vérifie aussi le gain multiplié et le passage au niveau
  3. Captures dans /tmp/cmenu, attraction-cours, attraction-fin, xp1 et
  xp10. Comparaison avec l'original et essai propriétaire encore attendus.
