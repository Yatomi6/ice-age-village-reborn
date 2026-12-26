# 25 — Mapping glyphe → point de code Unicode

## Reproduire l’export

```bash
out=$(mktemp -d)
bash tools/agent.sh env python3 tools/glyph_mapping.py --cache ~/iav-cache --out "$out/glyph-map.json"
```

Le JSON de schéma 1 contient un entier Unicode ou `null` par frame. Plusieurs
frames peuvent représenter le même caractère. Le fichier F1 du cache reste
inchangé. Les résultats F2 concernent les variantes `_000` du cache examiné.

| Atlas | Source dans lang/ | Mappées / total | Frames sans point de code |
|---|---|---:|---|
| 1_000 | latin et cyrillique, modules | 278 / 312 | 0, 1, 97, 175–176, 196–197, 201–203, 275–276, 287–308 |
| 3_000 | 22.pak_006.bin, coréen | 1224 / 1226 | 0, 1 |
| 5.pak_000 | 22.pak_007.bin, chinois simplifié | 2606 / 2608 | 0, 1 |
| 7.pak_000 | 22.pak_005.bin, japonais | 2602 / 2606 | 0, 1, 2595–2596 |
| 9.pak_000 | 22.pak_015.bin, chinois traditionnel | 2652 / 2654 | 0, 1 |
| 11_000 | 22.pak_011.bin, arabe | 288 / 290 | 0, 1 |
| 13_000 | 22.pak_012.bin, thaï | 163 / 165 | 0, 1 |

Soit 9 813 / 9 861 (99,51 %), contre 9 486 en F1. La couverture mesure les
affectations, sans garantir leur exactitude. Les atlas 3 et 13 reprennent F1.
Les frames 0 et 1 portent des métriques ou une avance sans glyphe distinct.

## Sources et alignement

Le lecteur stdlib extrait les textes des entrées big-endian `.LANG`
(`u16 id_len / id / u16 text_len / text / u32 section`). Dans
`tools/glyph_corrections.json`, `skips` indexe la liste triée des caractères
uniques avant correction. Ajouter `add_codepoints` et les intervalles inclusifs
`add_ranges`, trier en conservant les doublons, passer LF et espace, puis remplir
à partir de la frame 2 en laissant libres les `extra_frames`. Pour 5/7/9/11,
l’export vérifie la taille et le SHA-256 du répertoire trié encodé en UTF-8.
Une autre version de traduction qui change ce répertoire demande un nouvel alignement.

### Contrôle des formes

Analyse hors dépôt des `meta/*.bin` et `textures/*.png` avec Python, `struct`
et `zlib`. Concaténer les IDAT, défaire les filtres PNG par ligne RGBA8,
découper selon les rectangles Image. Le vert donne le contraste sur fond
magenta, le rouge distingue aussi la silhouette sur fond transparent.

Pour la recherche seulement, les références Noto Sans CJK locales ont été
rasterisées à 26 px par FreeType via `ctypes` (SC/TC Regular et Medium, JP Bold).
Recadrer au seuil 48, sommer les intensités sur 10 × 10 cases, centrer et
normaliser. Aligner par programmation dynamique avec le produit scalaire
comme score et une pénalité de 0,42 par insertion ou suppression. Pour les
insertions, comparer les candidats Unicode entre voisins, puis contrôler les
traits, les voisins et les découpes identiques entre 5 et 9. Cette inspection
aussi corrige des substitutions à effectif constant, par exemple 出 puis 函
aux frames 300–301 du 9. Les corrections finales suffisent à l’export sans
police système. Confiance élevée sur les blocs et moyenne sur les substitutions
isolées et les caractères hors traduction, notamment 蟒 et 鬣.

- Les idéogrammes occupent 109–2597 dans le 5, 273–2594 dans le 7 et
  116–2643 dans le 9. Les deux atlas chinois ont un signe égal en 27.
  Le carré avant £ est attribué à U+00A0 par position, avec confiance moyenne.
- F1 avait interverti les langues de 5 et 7. Les 166 signes japonais de
  107 à 272 dans le 7 suivent exactement la plage de ぁ à ー du répertoire
  japonais. Les modules 2594 et 2595 ont les mêmes pixels et décalages que
  le module 95 (frame 96, attribuée à ₹ par ordre). Ces deux carrés entre
  齢 et ！ restent indéterminés.
- Le 11 contient de l’arabe. Les frames 98–144 suivent les caractères arabes
  du fichier 011, les frames 145–154 les chiffres U+0660–0669. Les frames
  163–288 suivent U+FE81–FE84 puis U+FE87–FEFC. Les paires 168/169, 175/176,
  206/207 et 209/210 ont des pixels identiques. Les formes isolées coïncident
  avec les lettres de base, par exemple 102 et 163. Confiance élevée pour
  la famille et les ligatures finales, moyenne pour les doublons, les signes
  de remplacement et les ajouts latins 95–97. Aucune mise en forme contextuelle
  du texte arabe n’est effectuée ici.

### Latin et cyrillique

Dans `1_000`, les frames 2–96 valent ASCII moins 30 et 204–269 suivent
l’alphabet russe avec Ё/ё. Pour les autres, `LATIN_RUNS` transcrit la forme
visible. Les modules 97–102 représentent grave, aigu, circonflexe, tilde,
point (doublé pour le tréma) et anneau. Le 224 sert aux carons et à la brève,
le 234 à la cédille ou à l’ogonek par réflexion. Exemples vérifiés dans
les FModules, hors marqueur d’avance, 116 = 70 + 98 (é), 155 = 34 + 234
réfléchi (Ą), 181 = 69 + 98 latéral (ď). Confiance élevée pour ces compositions.
Confiance moyenne pour 98 (même composition que 183), 130 (Đ ou Ð), 198
(Dz représenté par ǲ), 270–271 (Е/е avec module vide) et les monnaies dupliquées.

Le module 96 de la frame 97 est vide. 175, 176 et 203 n’ont aucun FModule.
Les autres trous sont des assemblages sans caractère unique établi, dont
Ch, Cz, Rz, Sz, Ls, CHF et des combinaisons comme AW et WA. Leur attribuer
la première lettre perdrait une partie du dessin.

### Vérification C3 — accents français

L’atlas `1_000` contient les glyphes accentués requis dans le blob local
`1_000.bin` : `à` U+00E0 → frame 101, `ç` U+00E7 → 112, `è` U+00E8 → 115,
`é` U+00E9 → 116, `î` U+00EE → 126, `ô` U+00F4 → 138 et `ù` U+00F9 → 147.
L’apostrophe droite U+0027 de `L'Age` suit l’ASCII : frame 9 (frame =
codepoint − 30). Confiance élevée : les indices viennent de la transcription
latine de l’atlas ; les glyphes accentués sont vérifiés par leurs formes et
leurs FModules, et la règle ASCII donne directement l’apostrophe. L’export
JSON enregistre pour chacun le blob, la frame et ce niveau de confiance.
Aucune absence d’accent n’est constatée dans l’atlas latin.

## Indices BSPRITE et retour au glyphe

Dans les polices séquentielles, le module 0 est un marqueur. Chaque frame
à partir de 2 référence une avance puis une image. L’indice stocké
`module | ((flags >> 6) << 8)` vaut `(frame - 1) % 1024`. La vérification
sur 5/7/9/11 ne donne aucun écart. `compose_frame` rétablit `frame - 1`
si cette relation, la structure et le nombre de frames (modules + 1)
concordent en mode index court sur un octet. Cela inclut l’octet 255.
Le champ brut reste intact et les autres sprites gardent leur traitement.

Contrôle local par recherche inverse dans le JSON puis lecture des pixels
du module. Dans le 9, 亙 → 150 → 149, 排 → 1024 → 1023, 掘 → 1025 → 1024
et 虎 → 2049 → 2048. Dans le 7, ぁ → 107 → 106 et お → 116 → 115.
Le test Rust synthétique vérifie les pixels composés aux indices 255, 256,
1023, 1024 et 2049 et un contre-exemple non aligné.

## Notes d'intégration app (tâche D2, 26 décembre 2026)

- `crates/reborn-app/src/main.rs` charge `<cache>/fonts/glyph-map.json`
  (schéma 1) et inverse `atlases.1_000.mapping` en table point de code →
  frame. Les frames 0 et 1 (marqueurs d'avance) sont ignorées ; un point de
  code dupliqué garde la frame la plus basse. Repli sur l'ancienne règle
  ASCII (`frame = cp - 30`) si le fichier ou l'atlas manque. Confiance
  élevée sur la table exportée.
- Le JSON F1 précédemment présent dans le cache local ne contenait pas les
  correspondances latines ; les frames 97–203 ne sont pas toutes des trous :
  les sept accents ci-dessus sont transcrits depuis ces frames. Après
  régénération par `tools/glyph_mapping.py`, l'app résout directement ces
  codepoints. Repli explicite si une entrée manque encore dans la table :
  `fold_char` retire l'accent (é/è → e, à → a, ç → c, ô → o, î → i, ù → u),
  puis la règle ASCII existante dessine la lettre de base ; ce repli est
  dégradé et ne remplace pas les correspondances disponibles. L'apostrophe
  U+0027 est un caractère ASCII mappé directement en frame 9. Les autres
  atlas (`3_000`, `5.pak_000`, …) ne sont pas encore chargés : le client FR/EN
  n'utilise que `1_000`.
- Vérification locale : `ui font 1_000: 214 glyphs (161 mapped, source
  fonts/glyph-map.json)` dans le journal (161 mappés + 53 alias pliés).
