# Relais `v1-marcheurs` — écart V1

**Résultat : deux marcheurs QuestNPC visibles dans le village, immobiles.**
Les trois points ouverts du digest sont refermés sur le dump, et la partie
décodée du circuit entre dans la scène : création des acteurs (`006cc45c`),
affectation des sprites (`005328a4`), recherche de case (`0065d37c`,
masque `0x801`), direction et animation d'arrêt (`0071b45c`), dessin
(`0071c050`). **La marche elle-même n'est pas implémentée** : la mise à jour
qui la déclenche (`0071ee64`) et le test de case franchissable (`0071f2d8`)
sont absents du dump, et une passe Ghidra en lecture seule n'a trouvé aucune
fonction à `0071ee64`.

Sources : [106-v1-marcheurs.md](../../research/106-v1-marcheurs.md).

## Ce qui est établi

1. **Chemin de démarrage** : `004a5218` → `004c8b64` → `006cc45c` →
   `006c57b8` → `006c9af0` / `006c7e48(−1)` / `006cc798`. Les deux octets
   qui gardent `006c57b8` (`UI+abe`, `UI+ac0`) n'ont que des écritures nulles
   dans le dump ; le seul écrivain non nul de `+0xac0` (`006a3608`) est un
   état de mini-jeu, pas l'objet UI.
2. **Masque réel** : `0x801`, littéral de l'unique appelant `006cc798`
   (le relais `pose-habitat` citait `006cc8b0` : c'est `006cc798`). Origines
   par acteur : `(10,7)`, `(4,13)`, `(7,9)` pour 0, 1, 2. Le masque contient
   le bit vide `0x01` : la recherche rend l'origine dès qu'elle est libre et
   ne spirale que sur une case occupée.
3. **Groupe `/46`** : `006e1f58` lit le groupe par `atoi` de la sous-chaîne
   `"46"` et range l'indice à `slot + ((groupe × 100 − 0x11f8) >> 1)`. Le
   groupe ne manque pas de ressource pour ce circuit : `005328a4` attribue
   `46_005` (27 animations) à l'acteur 0, `46_003` (9) à l'acteur 1 et
   `46_004` (18) à l'acteur 2, variante 0 pour les deux premiers. `46_007`
   (une seule animation) vient de `006e872c`, circuit Villager, pas d'ici.

## Commandes exactes

```bash
python3 tools/correspondance.py --lookup 0x6cc45c
python3 tools/resumes.py --query marcheur
python3 tools/cases.py --addr 0x6cc45c --show --lines 120
python3 tools/cases.py --addr 0x6cc798 --show --lines 250
python3 tools/cases.py --addr 0x5328a4 --show --lines 80
python3 tools/cases.py --addr 0x6e1f58 --show --lines 120
cargo test --locked -p reborn-app walkers
cargo test --locked -p reborn-app
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
./dev check
```

Sortie du diagnostic sur le cache du propriétaire :
`Projection de contrôle de start.data, 761 placements dont 2 marcheurs actifs.`
Les deux acteurs tombent sur `(10, 7)` et `(4, 13)`, mondes `[72, 204]` et
`[-216, 204]`, animations `6` et `5` (arrêt de la direction posée par
`0071ed54` : 3 pour l'acteur 0, 2 pour les autres).

Passe Ghidra, lecture seule, projet verrouillé non copié :

```bash
analyzeHeadless /home/yatomi/tmp/ghidra_proj_shop iav \
  -process libiceage.so -readOnly -scriptPath tools/ghidra \
  -postScript DecompAt.java 0x71ee64
# « no function at 0071ee64 »
```

## Ce qui a été fait

1. `crates/reborn-app/src/loading/walkers.rs` (nouveau, déclaré par
   `#[path = "walkers.rs"] mod walkers;` dans `village.rs` puisque
   `loading.rs` est réservé) : spirale `0065d37c`, table des directions
   `0071b45c`, grille de collision de `start.data`, chargement des acteurs
   activés.
2. `crates/reborn-app/src/loading/village.rs` : `Sheet::with_factor` pour le
   profil `006e21f8` du groupe `/46` (2,0), champ `scale` sur `Placement`
   (0,5 pour la scène, 0,75 pour `0071c050`), insertion des marcheurs dans la
   liste triée par `villager_key(3, …)` (`0071c298`, priorité de `0073b304`).
3. Tests déterministes dans `walkers.rs` : case d'origine déjà masquée,
   ordre de la spirale (droite, bas, gauche, haut) et ses longueurs de
   branche, sortie de grille et grille incohérente, table des directions et
   des arrêts, variante, animation finale des deux acteurs placés.

## Ce qui reste non vérifié

- **Aucun contrôle visuel** : c'est le propriétaire qui juge si les deux
  marcheurs apparaissent au bon endroit et à la bonne échelle.
- Les acteurs dessinés utilisent l'horloge de la scène (`Passage`) comme
  temps écoulé du lecteur, faute d'avoir décodé `0071e350` (horodatage
  `+0x320`) ; l'écart est invisible sur une animation d'arrêt qui boucle.
- Le retour de `0065d37c` hors grille (`(−1, −1)`) n'est pas reproduit :
  l'acteur est alors ignoré au lieu d'être posé sur une case aberrante.
- L'acteur 8 réutilise le résultat de l'acteur 7 dans le binaire ; sans
  intérêt ici, seuls trois acteurs existant quand `g_preferSDFolder` est nul.

## Inconnues proposées pour `UNKNOWNS.md`

- **V1-a — mise à jour des marcheurs** : `0071ee64` (slot `+0x10` de la table
  `01934c40`) et `0071f2d8` (slot `+0xf8`, franchissabilité) sont absents du
  dump et sans fonction à cette adresse dans le projet Ghidra. Sans eux, aucun
  déplacement : les marcheurs restent sur l'animation d'arrêt.
- **V1-b — déclencheur de la marche** : `006b9054` boucle sur la liste des
  actifs quand `UI+0xacd` est posé et appelle `0071c0fc` ; la source de ce
  drapeau (`004a9630` depuis `00496ffc`) n'est pas établie pour le profil
  local.
- **V1-c — circuit Villager** : `006e872c` demande le groupe `/46` entrée 7
  (`46_007`, une seule animation) avec un indice `3 + 9 × variante` ; la
  résolution du chargeur y est maintenant connue, l'animation demandée reste
  hors de l'archive.
- **V1-d — douze acteurs** : le cas `g_preferSDFolder` actif (douze acteurs,
  qui déborde la liste de trois éléments sur `+0x28`, `+0x30`, `+0x38`,
  `+0x58`) n'est pas reproduit.
