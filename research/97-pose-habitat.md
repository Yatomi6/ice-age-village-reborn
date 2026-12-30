# 97 — Pose de l'habitat : occupation et recherche de place

Écart **H1** du relevé du 30 décembre. Complément de
[81](81-marche-placement.md), [26](26-village-rules.md) et
[86](86-consigne-animal.md).

Sources : `libiceage.so` ARM64 privé (SHA-256
`4b3b342b8ac7350ce78d8792362a09612e9d563811ea0a4fa003cbbe7f94d037`),
adresses Ghidra (base d'image `0x100000`). Relecture en assembleur avec
`llvm-objdump -d --adjust-vma=0x100000` et décompilation Ghidra en
lecture seule (copie du projet hors dépôt). Cache de contrôle :
`/var/tmp/reborn-p55.qVWSpREh`.

## 1. Choix du fichier de carte

`004c45d8` appelle `004ba74c(UI, &ptr, &len, drapeau)`. Tant que ce
retour est vide, la branche `w20 == 0` appelle `004c54f8(UI)` puis
`004bba68(UI, [UI+0xa10], 1, 0, &nom, [UI+0xa14], …)` avec un nom
**vide** (`00457c9c(&nom, &DAT_0165386c, 0)`). Dans `004bba68`, un nom
vide renvoie vers la table statique construite par `_INIT_4`
(`003c8280`–`003c83a0`) à `0x19ab770`, indexée par le second argument
(`0x18` octets par entrée) :

| Indice | Entrée |
|---|---|
| 0 | `npc.data` |
| 1 | `start.data` |
| 2 | `start_update.data` |
| 3 | `start_update2.data` |
| 4 | `start_update3.data` |
| 5 | `custom.data` |
| 6 | `start_dino.data` |

`004c4408` écrit `1` dans `UI+0xa10` ; les tests `006869b0(19..21)` et
un drapeau de sauvegarde le font passer à 2, 3, 4 ou 6. Au profil neuf,
l'entrée lue est donc `start.data`. Les autres appels de `004bba68`
(`004c4664`, `004c46ac`, `004bb8f4`, `004bb934`, `004bc58c`, `004bc618`,
`00536d64`, `00536ddc`) emploient d'autres couples d'arguments.

## 2. Lecture de `start.data` (`004bba68`)

1. Quatre entiers de tête : les deux premiers sont l'origine ajoutée aux
   parcelles et aux objets (`004bbf9c`, `004bbfa0`), les deux suivants
   sont rangés en `+0xda0`/`+0xda4` (bornes). Dans `start.data` :
   `0 0 11000 11000`, origine nulle.
2. Parcelles : `x`, `y` lus puis `004c801c(UI, x, y)` et
   `0065cf68(grille, x, y, 7, 7, 0x400)`. `0065ce74` efface les bits
   demandés puis remplace zéro par 1. Un objet `land_lock` est créé au
   même endroit avec `+0x2ab = 1`, ce qui empêche `0073bdf4` de
   l'occuper.
3. Objets : nom, `x`, `y`, quatre entiers. `004bc01c`/`004bc020`
   rangent `(x, y)` en 16 bits signés (+0xe0/+0xe2), `004bc024` écrit
   le premier octet de drapeau en `+0xf1`.
4. **Filtre de création** (`004bc028`–`004bc144`) :
   - création si `param_3 & 1 == 0` ;
   - sinon création si `0073da58(x, y)` est vrai — `0065d268` répond
     vrai **hors des bornes** de la grille (x < 0, y < 0, x ≥ largeur
     ou y ≥ hauteur) ;
   - sinon création si le type du modèle vaut `0x10063` ;
   - sinon, avec `param_4 & 1 == 0`, l'aiguillage sur `param_6`
     (`cmp w22, #3`, table `0x1658be0`) donne les seuils 41, 55, 69 et
     97 : la création a lieu si `x > seuil` **ou** `y > seuil` (bornes
     incluses à l'intérieur du carré : `cmp w23,#0x2a; b.lt` pour le
     premier cas) ; tout autre cas tombe en `004bc144` (nettoyage sans
     création).
5. Objet créé par `0049814c`, puis `0073c23c(objet, x, y)`.

## 3. Grille

- `0x487fc4` et `0x48c754` : constructeur `0065bd30` avec `98` deux
  fois. Largeur en `+0x90`, hauteur en `+0x94` (`0065cad8`/`0065cad0`).
- `0065bdbc` remplit chaque mot `u32` de `0x401`.
- `0065ce10` (poser) : `mot |= masque`, puis retire le bit `0x01` si le
  résultat dépasse 1. Aucun compteur par occupant.
- `0065ce74` (retirer) : `mot &= ~masque`, puis `max(1)`.
- `0065d178`/`0065d0d4` : le masque effectif vaut `masque | 0x606` quand
  la surcharge vaut `-1`, la surcharge seule sinon ; le mode strict
  ajoute le contrôle des quatre bornes.
- `0073b570(modèle, 0)` : `00665054` renvoie 0x5e pour (2,2), 0x5d
  pour (99,0), 0x5f pour (99,1), le type sauf pour (2,_) ; le masque
  vaut `0x802` pour 0x5e, `0x400` pour 0x5d, la table `0x1665c40`
  indexée par l'octet signé `+0x144` pour 2, `0x46` sinon. L'option
  nulle (`0`) n'ajoute pas `0x10`.

## 4. Proposition de place

`004d68c0` (dans `004d5a1c`, création de l'aperçu à partir de l'entrée
de panneau `UI+11ebc`) et `00498d84` (confirmation, `sfx_ui_confirm`,
`UI+a45 = 1`) suivent la même chaîne :

1. `local = (largeur_écran >> 1, hauteur_écran >> 1)`, puis
   `00497504` : `x = (int)(DAT_019ac348 + (pixel_x - largeur_écran/2) / DAT_019ac380)`.
   Le terme en pixels est nul, il reste `(int)camera_x`, `(int)camera_y`
   (l'ancre `004c51dc` vaut `(-56, 147)`).
2. `0065bf68`/`0065bf9c` : `cell_x = (int)(x/48 + y/24)`,
   `cell_y = (int)(y/24 - x/48)`. Pour `(-56, 147)` : `(4, 7)`.
3. `00714304` : empreinte `largeur = modèle+0x13c`,
   `hauteur = modèle+0x13a` quand `+0xf1` est nul. Le masque
   `+0x290` vient de `0073b570(modèle, 0)`.
4. `004da8c4(UI, &x, &y, objet)` :
   - borne `x` dans `[0, largeur - w]`, `y` dans `[0, hauteur - h]` ;
   - `00531dc4` : balayage `x` de 0 à largeur, `y` de 0 à hauteur,
     minimum **strict** de la distance au carré parmi les empreintes
     sans bit `0x400` (surcharge `0x400`, mode strict). Sans candidate,
     la fonction rend l'origine bornée inchangée ;
   - `0065d4f0` avec la limite `max(4, max(w, h) + 1)` ; si le résultat
     n'est pas `(-1,-1)`, il remplace `(x, y)`.
5. `0065d4f0(grille, x, y, masque, w, h, 0xffffffff, -1)` : limite 100.
   Boucle `i` de 0 à `limite` **exclu**, `j` de 0 à `limite` **inclus**,
   essais dans l'ordre `(+i,+j)`, `(-i,+j)`, `(+i,-j)`, `(-i,-j)` ;
   `x0 + j ≥ 0` pour les deux premiers, coordonnées négatives
   refusées. La colonne est privilégiée, la distance n'est pas
   minimisée.
6. Si la recherche réussit, `0065bfd0`/`0065c000` projettent la case
   retenue et `008699d4` la pose comme centre caméra (`DAT_019ac2e8`).
   `0073c23c` place le pivot en projetant `(x + w, y + h)`.

## 5. Rejeu sur le profil neuf du cache

Grille `98 × 98` à `0x401`; parcelles `(0,0)` et `(7,0)` en `7 × 7`
(donc `x ∈ [0,13]`, `y ∈ [0,6]` déverrouillés) ; 759 objets de
`start.data` posés avec l'empreinte `(modèle+0x13c, modèle+0x13a)` et
le masque de `0073b570` : `ani_sloth` est de type 0, `4 × 4`, masque
`0x46` ; mur `fun_stonedrawingwall` `3 × 3` en `(4,3)` ; routes
`0x802` en `x = 7` (`y = 3..6`) et `y = 6` (`x = 0..7`).

- `00497504` sur `(-56, 147)` → case `(4, 7)`.
- `00531dc4` : empreinte `4 × 4` sans `0x400` la plus proche de
  `(4, 7)` → `(4, 3)` (distance 16).
- `0065d4f0` depuis `(4, 3)`, limite 5, masque `0x46 | 0x606 = 0x646` :
  seules les cases `x ∈ [8,10]`, `y ∈ [0,3]` accueillent une empreinte
  `4 × 4` libre ; la première dans l'ordre des essais est `(8, 3)`.
- Second `0065d4f0` (limite 100) depuis `(8, 3)` → `(8, 3)`.

Le client rejoue exactement cette suite (`village::Grid::market_anchor`
et `tutorial::first_habitat_anchor`) et propose donc `(8, 3)`. Test
déterministe : `crates/reborn-core/src/village.rs`,
`placement_tests::fresh_profile_replay_proposes_8_3`.

## 6. Écart corrigé côté cœur

`market_anchor` rendait `None` dès qu'aucune empreinte n'était libre du
bit `0x400`. Le binaire (`00531dc4`) conserve dans ce cas l'origine
bornée et enchaîne les deux recherches. Corrigé sans changer les
valeurs ; tests de l'ordre des essais, des bornes de limite, du mode
strict, du départage du plus proche et du second passage à 100.

## 7. Limites et points ouverts

- Le piste `0x801` / `0065d37c` de la consigne appartient au circuit
  des personnages : `0065d37c` n'a qu'un appelant, `006cc8b0`, qui
  charge `w3 = 0x801` en `006cc8ac`. Aucun appel depuis `004d68c0`,
  `00498d84`, `004da8c4` ni `0065d4f0`. Ce n'est pas le chemin de la
  pose de l'habitat.
- Les valeurs au démarrage de `UI+0xa14` et de `w20` (`004c45xx`) ne
  sont pas établies par lecture seule. Si la branche filtrée
  (`param_3 & 1`) était prise avec le seuil 41, les objets intérieurs
  au carré de `42 × 42` ne seraient pas créés et le rejeu donnerait
  `(4, 3)` au lieu de `(8, 3)`. Les captures privées de l'original
  montrent des sapins et la route autour de l'habitat, ce qui va contre
  ce filtre, sans le prouver.
- La branche `004c6014` traite aussi `00832a04`/`00832a34`
  (voir [86](86-consigne-animal.md)) : un déverrouillage
  supplémentaire déplacerait la case la plus proche.
- Le retour du propriétaire ne donne pas de case attendue chiffrée et
  aucune sauvegarde locale n'existe pour ce profil.
