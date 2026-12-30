# Relais `h1-emplacement` — écart H1 (habitat au mauvais endroit)

**Résultat : la valeur proposée ne change pas, `(8, 3)`.** Les trois pistes
sont tranchées par lecture : le filtre de création de `004bba68` n'est pas
actif sur un profil neuf (aucune carte sauvegardée), la branche
`004c6014` est inatteignable, et la case de départ du client suit bien la
caméra. La case attendue par l'original reste sans valeur chiffrée
(`U036`) ; l'existence d'un `IceAgeMap` au premier chargement est la seule
inconnue qui reste (`U037`).

Sources : [127-h1-emplacement.md](../../research/127-h1-emplacement.md).

## Commandes exactes

```bash
git status -sb
cargo test --locked -p reborn-core static_map
cargo test --locked -p reborn-core placement_tests
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 REBORN_BENCH_FRAMES=10 REBORN_MODE=0 \
  LIBGL_ALWAYS_SOFTWARE=1 ./target/debug/reborn-app /var/tmp/reborn-p55.qVWSpREh
```

Sortie du diagnostic : `Contrôle P19 depuis [4, 7] vers (8,3), sans achat.`

## Ce qui a été fait

1. **Relecture en assembleur de `004c4278`** (absente du dump : `llvm-objdump`
   sur `0x3c4278`–`0x3c54f8`, adresses Ghidra = adresse fichier `+0x100000`).
   Chaîne complète : `[UI+0xa10]` (`start.data`), `w20`, `004ba74c`, puis les
   deux appels de `004bba68`.
2. **`w20` = 0, démontré.** `00832968(UI+0xb8)` écrit `~isHDPlusData & 1`
   dans l'octet `UI+0xe8`, relu par `00832a3c` ; les deux valeurs de
   `isHDPlusData` mènent à `w20 = 0` (`004c4584` ou `csel` à `004c457c`).
   Les branches `w20 == 1` (`004c59a0`) et `w20 == 2` (`004c6014`) ne sont
   donc jamais prises ici.
3. **U035 fermée.** `004c6014` n'a qu'un appelant dans toute la section
   `.text` : `004c474c`, dans la branche `w20 == 2`. Elle est inatteignable.
4. **U034 fermée par le code.** Le filtre de `004bba68` (`param_3 & 1`) n'est
   actif que si `004ba74c` rend un contenu non vide (`IceAgeMap`) : sans
   fichier, `004c4628` appelle `004bba68` avec `param_3 = 0`, donc création
   de tous les objets — la valeur `(8, 3)` du client. Avec fichier,
   `param_3 = 1` et `param_6 = [UI+0xa14]`, écrit seulement par `00667184`
   avec 2, 3 ou 4.
5. **Filtre implanté et testé** : `tutorial::static_map_creates` (004bba68,
   `004bc028`–`004bc144`), `tutorial::first_habitat_anchor_filtered` et
   `tutorial::CELLS`. `first_habitat_anchor` garde sa signature et son
   résultat : elle appelle la variante filtrée avec les arguments du profil
   neuf (`param_3 = 0`, `param_6 = -1`).
6. **Rejeu mesuré sur le cache** : sans filtre 759 objets → `(8, 3)` ; avec
   filtre, quel que soit le seuil (41, 55, 69, 97) et même sans aucun objet
   créé → `(4, 3)`.
7. **Caméra vérifiée** : `00497504` lit `DAT_019ac348`, recopié de l'ancre
   `DAT_019ac2e8` (`00552ddc`) ; l'ancre vaut `(-56, 147)` depuis `004c51dc`.
   `CENTER = [-56, 147]` et la case `(4, 7)` sont sourcées. La proposition
   reste sensible au départ (36 départs sur 98 donnent `(8, 3)`, d'autres
   `(10, 3)`, `(8, 0..2)`, `(9, *)`), mais aucun autre écrivain de l'ancre
   n'est atteint avant l'ouverture du panneau.

## Ce qui reste ouvert

- **U037 (nouveau)** — présence d'un `IceAgeMap` au tout premier chargement
  du village sur un profil neuf. Si le jeu en écrit un avant `004c4278`, la
  branche filtrée est prise et la proposition devient `(4, 3)` ; sinon elle
  reste `(8, 3)`. `004c4278` ne sauvegarde pas lui-même, et ses voisins ne
  le font pas non plus avant lui.
- **U036** — case réellement attendue par l'original : toujours aucune
  valeur chiffrée dans le dépôt.
- L'essai du propriétaire et la comparaison visuelle.

## Interface attendue côté client

Aucune modification de `crates/reborn-app/src/loading/village.rs` :
`tutorial::first_habitat_anchor` garde sa signature et rend toujours
`(8, 3)` sur le cache. La variante `first_habitat_anchor_filtered` existe
pour le jour où la branche filtrée sera prouvée nécessaire.
