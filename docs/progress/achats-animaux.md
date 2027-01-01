# Lot `achats-animaux` — acheter en P19 : Animaux, Spécial, Amis

Problème **D** de [problemes-2027-01-01.md](problemes-2027-01-01.md) :
« il n'est pas possible d'acheter d'animaux, ni de spécial, ni ami sur
lequel on ne peut même pas aller ». Décodage et mesures :
[262](../../research/262-achats-animaux.md).

## Ce qui bloquait

1. `Market::section_at` écartait l'identifiant `10` (Amis) dans les
   deux branches : l'onglet était dessiné mais le clic ne menait nulle
   part. Rien, dans `004cff30`, ne conditionne cet onglet.
2. `reborn_core::shop::market_catalog` ne connaissait pas la
   section `10` : la liste Amis était vide.
3. Le choix de l'icône de prix renvoyait `None` pour toute monnaie
   différente de 0 et 1 : la première offre Amis faisait échouer le
   chargement complet de P19. `00502964` du `.so` choisit le format
   `\[50]%s` (icône 50) pour tout `+0x6c` autre, soit le cœur.
4. Aucune carte d'animal n'était cliquable en boutique libre : seule la
   carte du bébé (section 0, index 0) émettait `Release::Purchase`.

## Ce qui est fait

- Onglet Amis atteignable, avec sa liste : `00621a90` cas 10 →
  `006aea64` sans filtre, puis les offres dont `+0x6c == 3`. Treize
  cartes au niveau 1, `13/13 débloqué(s)`, prix en cœurs (icône 50).
- Compteur de la fiche 175 sur la section active (comme `00621a90`), au
  lieu de la catégorie 0 systématique.
- Achat d'un animal : `Release::Animal` suit la même chaîne qu'une
  attraction. `008087d0` est reproduit par
  `reborn_core::shop::can_afford` sur la case du portefeuille affichée
  par P19 (0 pièces, 1 glands, 2 = slot 3, « cœurs ») ; le solde
  suffisant arme `self.order`, `004d68c0`/`00531dc4` posent l'aperçu,
  la confirmation débite le slot et `0070bdd0` fait entrer la famille
  de l'habitat (`arrive_family`). Solde insuffisant : refus journalisé,
  solde intact.
- La carte du bébé garde son flux (`card.baby` → `Release::Purchase`,
  `004e2bd0`) ; seule la carte de l'habitat quand il peut accueillir un
  nouveau membre porte le prix de famille.
- Les bâtiments des onglets Spécial et Amis se posent aussi : l'ordre
  accepte les types 1, 2 et les sous-types 0 et 1 du type 3 (classe
  d'attraction `0070ee54`) et prend le slot de la monnaie dans
  `displayed_balance_index` (pièces, glands, cœurs).

## Vérifications

```bash
REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh REBORN_TEST_CAPTURE=/tmp/shots \
  bash tools/agent.sh env cargo test --locked -p reborn-app market_tabs_capture -- --ignored --nocapture
```

- cartes par onglet : 0 → 41, 1 → 17, 2 → 46, 7 → 7, 10 → 13 ;
- `ani_sloth2` (10 glands) acheté : solde `[5000, 20, 0]` →
  `[5000, 10, 0]`, `scene.moving()` vrai après `begin_purchase`,
  l'habitat posé porte sa famille (`has_family`) ;
- `spe_kungfuscrat` (1 000 pièces, onglet Spécial) acheté : ordre armé,
  aperçu de pose, débit à 4 000 pièces, bâtiment posé dans le village ;
- captures (hors dépôt) : `/tmp/shots/onglet-{0,1,2,7,10}.png`,
  `pose-animal.png`, `village-animal.png` — l'onglet Amis montre le
  cœur de monnaie et `13/13 Unlocked`, l'onglet Spécial
  `2/7 Unlocked`.
- `menu_capture` (parcours du tiroir, P19 et P30) repasse après
  adaptation de l'ordre de ses onglets et du clic de défilement, qui
  achetait un animal depuis que les cartes répondent.

## Limites

Voir U071 dans [UNKNOWNS.md](../../UNKNOWNS.md) : dialogue de fonds
insuffisants par monnaie, effet des articles de type 3 (Spécial),
habitat choisi parmi `list_str`, et absence de sauvegarde du débit.
