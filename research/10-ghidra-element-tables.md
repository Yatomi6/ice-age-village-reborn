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
