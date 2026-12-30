# Relais `h1-emplacement-3` — H1, la case proposée ne peut pas sortir des parcelles ouvertes

Tranche 1, **un seul écart : H1**. Travail en français. Note complète :
[research/139-h1-emplacement-3.md](../../research/139-h1-emplacement-3.md).

## 1. Ce qui a changé de méthode

Les trois lots précédents cherchaient **la case de départ**. Ce lot part du
**dessin** et de la **confirmation**, puis remonte la projection, les parcelles
et l'ordre des panneaux.

| Question | Réponse du binaire |
|---|---|
| Qui dessine la case proposée ? | le fantôme lui-même : `004d5a1c` (`LAB_004d68c0`) et `00498d84` le créent (`00714304`) et le posent par `0073c23c(objet, x, y)` ; `006f0a28` le clone à la même case en mode placement. Aucun contour de case n'existe (0073de04 n'est appelé que par `00721d20`). |
| Quelle case la confirmation écrit-elle ? | la même : `004bcc38(0xd)` puis `00497504`, `004da8c4`, `0073c23c`, `0065d4f0`, `0073c23c`. |
| La projection ? | `0073c23c` pose le pivot sur `project(x + w, y + h)` ; `0065bfd0`/`0065c000` = `24(x−y)`, `12(x+y)`. Rien à corriger là. |
| Les parcelles ouvertes ? | `0065bdbc` remplit **toute** la grille de `0x401` (asm `mov w12,#0x401`) ; `004bba68` n'efface `0x400` que sur les parcelles du fichier, `7 × 7` en dur (asm `orr w3,wzr,#0x7`). `start.data` en liste deux : `(0,0)` et `(7,0)`. |
| L'ordre des panneaux ? | **confirmé** : `005e0850` cas `0x13` appelle `00552ddc(1)` (ligne 311814), `004945ec` ouvre `0xd` sans refermer `0x13`, cas `0xd` rappelle `00552ddc(1)` (ligne 311571). Le centre caméra vaut donc `(-159,-370)` → case `(-18,-12)`. |

## 2. L'invariant qui bloque (nouveau, prouvé)

`0065d0d4` : `masque | 0x606` (assembleur 0x0065d0fc / 0x0065d110). `0x606`
**contient `0x400`**. Une case dont le bit `0x400` n'a pas été effacé est donc
toujours refusée, et `00531dc4` (masque `0x400` seul) ne choisit que dans les
parcelles ouvertes.

**Conclusion : toute case rendue par la chaîne est dans `x ∈ [0,13]`,
`y ∈ [0,6]`.** La zone exigée par le propriétaire (`y ≥ 7`) est hors
d'atteinte, quel que soit le centre caméra. C'est testé :
`village::placement_tests::fresh_profile_never_reaches_beyond_the_road`
(`crates/reborn-core/src/village.rs`).

## 3. `U034` close par décompilation (zone absente du dump)

`0x004c4278` (création du village) manque au dump : la plage
`0x004c4210`–`0x004c54f7` n'y figure pas. Décompilée dans une **copie jetable**
du projet Ghidra (`/tmp/ghidra_proj_h1e3`, `-noanalysis`, supprimée ensuite) :

- **profil neuf** (aucune carte sauvegardée) : `004bba68(UI, [UI+0xa10], 0, 0,
  nom vide, -1)` → `param_3 = 0` : **pas de filtre**, les 759 objets de
  `start.data` sont créés.
- le filtre (`param_3 = 1`, seuil `[UI+0xa14]`) n'est pris que si une carte
  sauvegardée existe.
- `004c6dc4` (appelé ensuite) pose trois marqueurs `land_lock` en `(14,0)`,
  `(7,14)`, `(0,14)` avec `+0xe4 = 0` ; le modèle `land_lock` n'existe dans
  aucune table `21_0xx`, donc `0073b570(0) = 0` et ces marqueurs ne touchent
  aucun bit de la grille.

## 4. Ce que le lot ne fait pas

**Aucune quatrième case.** La valeur rejouée reste `(8, 0)` (départ
`(-18,-12)`, la seule sortie fidèle de la chaîne) ; je ne l'ai pas déplacée au
hasard. Mesure du client inchangée :

```
Contrôle P19 depuis [-18, -12] vers (8,0), sans achat.
```

## 5. Entrée `UNKNOWNS` proposée (à insérer par l'intégrateur)

> **U038 — case attendue de la pose de l'habitat (H1).** Le propriétaire situe
> le fantôme *en dessous à gauche* de `fun_stonedrawingwall` `(4,3)`, *de
> l'autre côté du chemin* (`env_road` en `y = 6`), donc `y ≥ 7`. Or
> `0065d0d4` teste toujours `masque | 0x606` (`0x400` inclus) et
> `004bba68` n'ouvre que les deux parcelles 7 × 7 de `start.data`
> (`(0,0)`, `(7,0)`) : la chaîne `00497504` → `004da8c4` → `00531dc4` →
> `0065d4f0` ne peut rendre que `x ∈ [0,13]`, `y ∈ [0,6]`
> (test `fresh_profile_never_reaches_beyond_the_road`). Pour tomber dans la
> zone, il faudrait que **la recherche échoue** (origine conservée) **et** que
> le centre caméra soit resté l'ancre du village `(-56,147)` → case `(4,7)`.
> Les deux conditions contredisent le binaire (`005e0850` cas `0x13` écrase
> l'ancre ; `00531dc4` trouve `(0,0)`). Champs à trancher : xrefs de
> `0065bdbc` après `004bba68`, écrivains de `UI+0xa41` (`0051744c`), et carte
> réellement chargée au moment de la pose. **Valeur attendue à demander au
> propriétaire : la case exacte lue à l'écran dans l'original.**

## 6. État de la livraison

- Aucune valeur de jeu modifiée ; aucun écran inventé.
- `cargo test --locked -p reborn-core placement_tests` : 7 tests, dont le
  nouveau, passent.
- `./dev check` passé en fin de lot (voir compte rendu).
