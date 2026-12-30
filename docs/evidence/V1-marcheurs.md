# V1 — Les animaux marchent dans le village

**Détail** : [92-marcheurs.md](../../research/92-marcheurs.md), [90-marche.md](../../research/90-marche.md).
**Fichier à modifier** : `crates/reborn-app/src/loading/village.rs`, `crates/reborn-core/src/anim.rs`.

## Déjà établi (ne pas refaire)

- Deux circuits distincts : **Villager** (table virtuelle `01935180`,
  `00721e40` écrit cette adresse, slotes `+10/+18/+60/+a8/+110` →
  `00722068`, `0071b354`, `0071c050`, `0071c298`, `0071b12c`) et
  **QuestNPC** (`006cc45c`, construit par `0071e1f8` trois personnages, ou
  douze si `g_preferSDFolder` est actif).
- `005328a4` appelle le slot `+110`, variante 0 pour les trois premiers ; les
  cas 0 et 1 rejoignent `00532b50` qui met `+354` à 1 même sans quête.
- `006cc798` actualise la quête par `0071eae8` et ignore les acteurs déjà
  actifs, ceux avec `+344 = −1` et `+354` nul ; autres appels en `0050006c` et
  `005016a8` après activation des acteurs 6 et 7.
- `0065d37c` cherche une case avec le masque `0x801` (un seul appelant :
  `006cc8b0`) ; seul le résultat est converti par `0065bfd0`/`0065c000`.
- Après `006cc708`, `006cc45c` remet `+310` à zéro pour les deux premiers.
- Départs de recherche des acteurs 0, 1, 2 : `(10,7)`, `(4,13)`, `(7,9)`.
- `21_000` réglages 199, 761, 192 = 0, 30, 60000 ; `004bbee8` écrit zéro en
  `+e4` pour les deux premiers objets `+2ab` de `start.data`.

## Ouvert

- Le **chemin pris au démarrage** et le masque réel au moment de la recherche
  (`006c57b8` exige `UI+abe` et `UI+ac0` nuls).
- `46_007` (103 octets) ne donne qu'un module, une frame et une animation
  alors que `0071b45c` demande les indices 3 et 12 pour la direction 1 :
  **vérifier la résolution effective du groupe `/46` par le chargeur** avant
  de conclure qu'une ressource manque.
