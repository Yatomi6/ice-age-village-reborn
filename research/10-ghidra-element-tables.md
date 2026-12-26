# Enquête mapping élément → sprite (Ghidra)

## Outils mis en place

- `libiceage.so` (25,8 Mo, AArch64) importé une fois dans un projet Ghidra
  (`~/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless`, base d'image **0x100000** :
  `adresse_ghidra = vaddr ELF + 0x100000`). Analyse complète ~20 min.
- Scripts dans `tools/ghidra/` :
  - `DecompAt.java <addr…>` : décompile la fonction contenant chaque adresse.
  - `DecompXrefs.java <addr…>` : liste les xréfs vers une adresse et décompile
    les fonctions appelantes.
  - `Info.java` : base d'image, octets, fonction à une adresse.

Exemple :
```bash
analyzeHeadless /tmp/ghidra_proj iav -process -noanalysis \
  -scriptPath tools/ghidra -postScript DecompXrefs.java 0x166673a
```

## Ce qui a été établi

- Chaîne `"sprite_%d_%d"` (Ghidra `0x165cefa`) : xréf dans `FUN_0062f7fc`, qui
  construit une clé logique `sprite_<a>_<b>` puis appelle `FUN_00739bf0`
  (constructeur de chemins de ressources) avec les variantes
  `IceAgeDlcExpandedFiles%d`. Rien à voir avec les tables 21 : c'est un
  chargeur d'images de type `sprite_<x>_<y>` (DLC/fichiers étendus).
- Table `21_002` (621 entrées, 35 octets fixes) : structure re-décodée
  précisément : `u32 prix`, `u8 flags`, `u32 prix (bis)`, `u8 catégorie`,
  `u32 id`, champs annexes, `u32 max`. Les `id` (ex. `ani_aardvark` = 4306)
  sont propres à cette table et ne sont référencés nulle part ailleurs
  (recherche binaire dans les 31 tables).
- Table `21_001` (768 entrées, taille variable) : chaque élément porte un
  **second id séquentiel** (ex. `env_tree_balls` = 0x4fe8, `env_tree_m` = 0x4fe9,
  `env_tree_orange` = 0x4fea, `env_tree_s` = 0x4feb), la clé de localisation
  `ElementName_<...>`, des noms de sons (`sfx_*`), et des blocs imbriqués
  (sous-éléments, ex. `hab_*`).
- `env_road` (Ghidra `0x166673a`) n'est référencé que par `FUN_006780e0`
  (sérialisation JSON de sauvegarde de village).
- Aucun nom d'entité dans les archives AuroraX, les BSPRITE, les .amz ni les
  DLC ; les noms n'existent que dans `21_001`/`21_002`.

## Conclusion / piste restante

Le champ « sprite » n'est pas un id numérique simple dans `21_002`. Il faut
soit :
1. suivre le **chargeur de templates d'éléments** (celui qui lit `21_001`/`21_002`
   et construit le `map<string, ElementTemplate>`), puis repérer la méthode de
   rendu qui consomme ce template ;
2. ou trouver la table de résolution **nom logique → (archive, entrée)**
   (probablement une table de hachage interne construite au chargement des
   packs, cf. `FUN_00739bf0`).

## Test d'hypothèse « id = index global de frame »

- `21_002` : `id` séquentiel par ordre alphabétique (ex. `env_road` 4510,
  `env_tree_m` 4524, `ani_aardvark` 4306) → simple index de tri, pas un
  pointeur sprite.
- Nouvel outil `reborn-formats --example frame_probe <dir> <idx> <out.rgba>` :
  énumère les **frames** des blobs ETC1 (vrais sprites de jeu : archives
  15/17/24/26/28/30/…/70) et rend la frame demandée en RGBA.
- Frame #4524 rendue : panier de Pâques (déco événementielle, `52.pak_005`),
  pas `env_tree_m`. Hypothèse rejetée dans l'ordre (archive, entrée).
- Total frames ETC1 bien supérieur à 4524, donc l'id pourrait être un index
  dans une autre énumération (par anim, par module, ou ordre de manifeste).

## Chaîne de chargement des templates d'éléments (trouvée)

Adresses **Ghidra** (= vaddr ELF + 0x100000).

| Rôle | Fonction |
|------|----------|
| Init : charge 21_001 puis 21_002… | `FUN_004c4278` |
| Charge un blob, XTEA `0x7fa1e9`, parse | `FUN_006841a4` |
| Boucle sur les enregistrements | `FUN_00684234` |
| Parse **un** enregistrement de 21_001 → template de 0x148 octets | `FUN_006658e4` |
| Table nom → template (std::map) | `FUN_006849cc` / lookup `FUN_00683f84` |
| Type de classe = `f(template+0x30, template+0x32)` | `FUN_00665054` |
| Création d'un objet village depuis un enregistrement | `FUN_0049814c` |
| Constructeur de base (copie la config + pointe le template) | `FUN_0073b144` |

### Champs du template (0x148 o) lus par `FUN_006658e4`

- `+0x00` nom d'élément (string), `+0x18` clé de localisation (`ElementName_*`)
- `+0x30` short type, `+0x32` short sous-type (dispatch de classe)
- `+0x5c` short, `+0x5e` short → string via `FUN_00665e4c` (bucket « /46 », « /48 »…)
- `+0x38`, `+0xb8`, `+0xd0` : trois strings issus des trois shorts précédents
- `+0x12c`, `+0x12e`, `+0x130`, `+0x132`, `+0x134`, `+0x136`, `+0x138` : shorts
- `+0xa0` string, `+0xe8..+0x104` ints, `+0x108/+0x10c` ints, `+0x110` int
- `+0x114/+0x118` ints, `+0x120` (parse via `FUN_006664dc`), `+0x128` int
- `+0x13a`, `+0x13c`, `+0x144`, booléens `+0x13e..+0x143`, `+0x60..+0x62`
- `+0x68` liste de shorts, `+0x88` liste de strings
- dernier string lu → `FUN_007c0228` comparé à une table de 8 noms `HT_*`
  (thème saisonnier) → `+0x54`/`+0x58`
- `FUN_0066545c` : marque `+0x141` selon le nom (`ld_water*`, `ld_land_update3`)

### Objets créés (dispatch `FUN_00665054`)

- type 2 / sous-type ≠ 2 → classe `FUN_00713e80` (taille 0x308)
- type 2 / sous-type 6 → `FUN_007b290c` (0x310)
- type 2 / sous-type 2 → classe `0x5e`
- type 3 → plusieurs classes selon sous-type
- base : copie de la config (via `FUN_00643140`) + pointeur template stocké à `objet+0x130`

### Prochaine étape

Le template ne contient pas de champ « sprite » évident : le sprite doit être
résolu dans la construction visuelle de l'objet (méthode vtable appelée par
`FUN_0073b144`, ou `FUN_00713e80` → `FUN_0073b5fc`). À décompiler ensuite :
les méthodes vtable des classes `0x308`/`0x310` et la fonction qui charge un
BSPRITE (pour relier template → animation).

## ✅ VERROU LEVÉ (mapping entité → sprite)

Décompilation de la chaîne de rendu :

1. `FUN_0073b7a4` (méthode vtable de l'objet village) appelle
   `FUN_006e1f58(manager, string, short)` avec :
   - `string = FUN_006660c8(template, flag)` → template `+0x38` (ou `+0xd0`)
   - `short  = FUN_00665f6c(template, flag)` → template `+0x5e` (ou `+0x130`)
2. `FUN_00665e4c(id)` convertit l'id en bucket `/NN` : `NN = 46 + 2*(id/100)`
   (`/46` pour 0..99, `/48` pour 100..199, … `/70` pour 1200..1299).
   → c'est **l'archive asset** (`46`, `48`, … `70`, les packs ETC1).
3. `FUN_006e1f58` : slot = `id % 100` → **blob `{archive}_{slot:03}`**
   (ex. id 1001 → archive 66, blob 1 = `66_001.bin`).
4. `FUN_00666220(template, flag)` → template `+0x5c` (ou `+0x132`) =
   **index d'animation** dans ce blob (passé à `FUN_00856794`).
5. Variantes saison/DLC : `template+0x70` (map de clés) sélectionne les champs
   alternatifs `+0x130` (id), `+0xd0` (bucket), `+0x132` (anim).

### Validation

- `reborn-formats::tables::parse_elements` (21_001, 768 records) +
  `sprite_archive(id)`.
- `cargo run -p reborn-formats --example elements_check` → **768/768** éléments
  pointent vers un blob existant.
- Vérifié à l'image : `env_tree_m` (1001/anim 44) = sapin enneigé,
  `env_tree_orange` (1001/anim 47) = arbre d'automne, tous deux dans `66_001`.

### Champs utiles du template (0x148)

- `+0x5e` id sprite, `+0x5c` anim, `+0x130`/`+0x132` variante, `+0x13a`/`+0x13c`
  taille (footprint), `+0x30`/`+0x32` type/sous-type, `+0x110` id interne,
  `+0x144` bool/u8, `+0x142` flag.
- `parse_elements` expose tout (dont listes et thème `HT_*`).

### Rendu village (milestone 2)

`reborn-app` mode 2 : `start.data` → templates `21_001` → `(blob, anim)` →
`decode_bsprite` + `anim_first_frame` → textures macroquad. Projection
isométrique `sx=(x-y)*32, sy=(x+y)*16`, tri `(x+y)`. 759 objets / 29 animations,
0 non résolu.
