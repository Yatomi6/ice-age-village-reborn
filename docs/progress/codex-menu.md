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
