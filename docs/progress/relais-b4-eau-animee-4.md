# Relais `b4-eau-animee-4` — réponse : **2,0**

## Ce qui est acquis

`SHOP_BACKDROP_METRIC = 2.` (`crates/reborn-app/src/loading/village.rs:236`)
**est sourcé** : `006e21f8` lit `strcmp(__s1,"/58")`, accepte `param_4 == 6`
(garde `(1 < param_4 - 5)` fausse) et fait converger les deux branches
(`bVar1` vrai / faux) sur `LAB_006e24b4` → `uVar5 = 0x40000000` (= 2,0f), puis
`00795324(uVar5, feuille)` écrit `+0x254`.

**Aucun changement de code** : pas de correctif, tests inchangés.
`cargo test --locked -p reborn-app loading::village` passe sans modification.

## Déjà vérifié

| Point | Source |
|---|---|
| `+0x254` est bien le facteur de pavage de la feuille | [165](../../research/165-b4-eau-animee-3.md) |
| seul écrivain du champ | `00795324` (`appelée par 0x006e1844, 0x006e21f8`) |
| valeur pour `/58` entrée 6 | `0x40000000` = 2,0f, deux chemins |

## Ouvert

Rien sur ce point. Le litige de composition du fond (P19 924 × 555, eau visible
dans 14 px de marge) reste celui de [165](../../research/165-b4-eau-animee-3.md) : il ne vient
pas du facteur `+0x254`.

## UNKNOWNS

Aucune entrée nouvelle à ajouter pour ce facteur.
