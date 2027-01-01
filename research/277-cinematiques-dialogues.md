# 277 — Cinématiques : familles `Dialog_*`, déclencheurs et état

Complète [78](78-dialogue-p55.md), [84](84-suite-dialogue.md),
[99](99-suite-niveau2.md) et [260](260-recolte-niveaux.md). Adresses **Ghidra**
de `libiceage.so` ARM64 de travail (`~/apks/iav_work/lib/arm64-v8a/libiceage.so`,
hors dépôt) ; l'ELF vaut Ghidra − `0x100000`. Sources : dump
`~/tmp/reborn-exports/all.txt`, désassemblage `llvm-objdump` de la fonction
`004e7784` (35700 octets, décompilation en échec) et lecture directe des tables
du binaire. Sorties de travail hors dépôt (`/tmp/cut/*.asm`, `/tmp/cut/calls.txt`).

## 1. Les familles du `.LANG` (22.pak_001, 274 clés `Dialog_*`)

| Famille | Clés | Répliques | Déclencheur (source) | État client |
|---|---|---|---|---|
| `Dialog_NewStoryDialog_1_*` | 9 | 6 | `00504e98` + `006f39f4` : première ouverture du tutoriel (`history/78`) | implémentée |
| `Dialog_NewStoryDialog_2_*` | 8 | 7 | `004e7784` cas niveau 2 (après la montée de niveau) | implémentée |
| `Dialog_NewStoryDialog_3_3..14` | 5 à 8 | 5 à 8 | `004e7784`, table `0165903c` (niveaux 4, 6, 10, 13, 15, 18, 19, 23, 25, 27, 30) | implémentée |
| `Dialog_NewStoryDialog_5_*` | 6 | 6 | `004e7784`, entrée 8 de la table `0165903c` (ELF `0x3e9c40` → `0x3f6b0c`) | **ajoutée** |
| `Dialog_NewStoryDialog_15_*` | 7 | 7 | `004fdbac` : niveau > 8, drapeau `0x10` libre (004e7784 ELF `0x3e9cb0`) | **ajoutée** |
| `Dialog_NewStoryDialog_16_*` | 4 | 4 | `004e7784` ELF `0x3f06f8` : niveau ≥ 32, drapeau `0x11` libre | **ajoutée** |
| `Dialog_NewStoryDialog_17_*` | 6 | 6 | `004e7784` ELF `0x3f0edc` : niveau ≥ 34, drapeau `0x12` libre | **ajoutée** |
| `Dialog_NewStoryDialog_18_*` | 11 | 11 | `004fed2c` : niveau > 13, drapeau `0x17` libre | **ajoutée** |
| `Dialog_NewStoryDialog_19_*` | 8 | 8 | `005008a0` : niveau > 19, drapeau `0x18` libre | **ajoutée** |
| `Dialog_BGTransition_Dialog_01..07`, `_Popup` | 8 | 7 + 1 | `00507fac`, via `00505f54(UI,2)` : niveau > 10, drapeau `0x13`, `DAT_01986044 ≥ 0` | absente (transition de décor) |
| `Dialog_LandExpansion*` | 7 | 7 | `005094cc`, via `00505f54(UI,3)` : niveau > 42, drapeau `0x14` | absente |
| `Dialog_Expansion2_01..05` | 5 | 5 | `0050a68c`, via `00505f54(UI,4)` : niveau ≥ 50, drapeau `0x15`, `DAT_019ac291 = 0` | absente |
| `Dialog_DinoWorldDialog0_1..5` | 5 | 5 | `005060c8` (appelé par `0052e4cc`) : entrée du Dino World | absente |
| `Dialog_DinoWorldDialog1_1..12` | 12 | 12 | `00501ca8` : niveau ≥ 21, drapeau `0x19`, `UI+0x11fe8 = 0` | absente |
| `Dialog_DinoWorldDialog2_1..8` | 8 | 8 | `00503a50` : cas par défaut de la table (ELF `0x3e9c78`), exige `UI+0x11fe8 ≠ 0` | absente |
| `Dialog_DinoWorldDialog1a_*` | 9 | — | **aucune référence** dans le dump | absente |
| `Dialog_DinoWorldUnlockPrompt` | 1 | — | `00620ddc` (aucun appelant dans le dump) | absente |
| `Dialog_BuckIce_Level21..34` | 14 | — | `00620ddc`, clé `Dialog_BuckIce_Level%i` (aucun appelant dans le dump) | absente |
| `Dialog_HabitatCustomizationDialog1..5` | 5 | 5 | `00507048` : palier de `21_000` clé 692 atteint par le niveau, drapeau `0x1a` | absente |
| `Dialog_QuestStoryDialog_UP4Hare1_*` | 7 | 7 | `004e7784` ELF `0x3f1c88`, comparaison de chaîne `00575988` | absente |
| `Dialog_QuestStoryDialog_UP4Decoration4_*` | 5 | 5 | idem, ELF `0x3f2a4c` | absente |
| `Dialog_QuestStoryDialog_UP5KFS1_*` | 8 | 8 | idem, ELF `0x3f3434` | absente |
| `Dialog_QuestStoryDialog_UP5FunBuilding1_*` | 8 | 8 | idem, ELF `0x3f43f0` | absente |
| `Dialog_QuestStoryDialog_UP5Expansion1_*` | 9 | 9 | idem, ELF `0x3f521c` | absente |
| `Dialog_QuestStoryDialog_UP5Visit1_*` | 6 | 6 | idem, ELF `0x3f6194` | absente |
| `Dialog_StoryDialog_1..4_*` | 14 | — | **aucune référence** dans le dump | absente |
| `Dialog_Pirate_Gutt/Shira/Squint_*` | 20 | — | **aucune référence** dans le dump | absente |

« Répliques » = nombre d'appels `006f36cc` dans le bloc décompilé, pas le nombre
de clés du `.LANG` (ex. série 2 : 8 clés, 7 appels, la clé `_2_5` étant sautée
comme déjà noté en [84](84-suite-dialogue.md)).

## 2. `004e7784`, la fonction qui met les récits en file

Structure lue dans l'ELF (`0x3e7784`–`0x3f7700`), la décompilation échouant :

1. `cmp w19, #2 / #4 / #6` (ELF `0x3e77c0`, `0x3e861c`, `0x3e9024`) : les trois
   cas directs déjà livrés (série 2, 3, 4).
2. `sub w8, w19, #8` puis table de sauts à **`0165903c`** (ELF `0x155903c`),
   garde `cmp w8, #0x16` : 23 entrées, indexées par niveau − 8. Valeurs
   relevées : niveaux 8, 10, 13, 15, 18, 19, 23, 25, 27, 30 ; les autres
   pointent sur `0x3e9c78`, le cas par défaut.
3. `0x3e9c78` : `if (UI+0x11fe8 == 0) saute` → `00503a50` n'est donc appelé que
   dans le monde des dinosaures.
4. Chaîne de conditions (`0x3e9cb0` → `0x3f06c8`), chacune testant un niveau
   minimum, la drapeau de récit libre et parfois un global :

| ELF | Condition | Appel |
|---|---|---|
| `0x3e9cb0` | niveau ≥ 9, drapeau `0x10` libre | `004fdbac` (série 15) |
| `0x3e9cd8` | niveau ≥ 11, `UI+0x11fe8 = 0`, drapeau `0x13` | `00505f54(UI,2)` → `00507fac` |
| `0x3e9d18` | niveau ≥ 43, drapeau `0x14`, `DAT_01986044 ≥ 1` | `00505f54(UI,3)` → `005094cc` |
| `0x3f054c` | niveau ≥ 50, `DAT_019ac291 = 0`, drapeau `0x15` | `00505f54(UI,4)` → `0050a68c` |
| `0x3f059c` | niveau ≥ 14, drapeau `0x17` libre | `004fed2c` (série 18) |
| `0x3f05c0` | niveau ≥ 20, drapeau `0x18` libre | `005008a0` (série 19) |
| `0x3f0614` | niveau ≥ 21, drapeau `0x19` libre | `00501ca8` (DinoWorldDialog1) |
| `0x3f0660` | niveau ≥ 30, drapeau `0x16` libre | pose le drapeau (aucun récit) |
| `0x3f067c` | niveau ≥ 32, drapeau `0x11` libre | série 16 |
| `0x3f06a4` | niveau ≥ 34, drapeau `0x12` libre | série 17 |
| `0x3f1ab8` | `21_000` clé 692 ≤ niveau, drapeau `0x1a` libre | `00507048` |
| `0x3f1b10` | comparaison `00575988` par famille | `QuestStoryDialog_*` |
| queue | `UI+0x17f2 = 0` | `0050b734(UI, niveau, 0)` |

`w22` sert de drapeau « un récit a été mis en file » : dès qu'une branche rend
vrai, les suivantes sont sautées (`tbnz w22`).

Les drapeaux de récit sont une table associative indexée par entier
(`00834544` lecture, `00834598` écriture, entrée de `0x18` octets à
`DAT_019ce148`, booléen `+0x38`), lue par `006869b0` et écrite par `006869b4` :
un récit n'est mis en file qu'une fois.

## 3. Arguments des appels `006f36cc`

`006f36cc` reçoit au moins six arguments utiles (ABI : `x0`–`x7`, puis pile à
`+0x10`…) :

- `[sp+0x10]` = type, toujours `4` pour ces files ;
- `[sp+0x18]` = **portrait** : index dans la table `0165b5e0` (`+0x84` du
  widget 1 après `006f4858`, lu par `005e1844` cas `0x37` via `UI+0xb1c`) ;
- `[sp+0x28]` = **côté** : 1 à droite, 0 à gauche (`+0x91` du widget,
  `006f4ae8` bascule les rangées 1–5 / 6–10) ;
- `[sp+0x30]` = fond : 302, 303, 305 ou 306 (`+0x88` du widget).

Table `0165b5e0` (12 entrées, garde `< 0xc`) :
`[8, 9, 10, 11, 12, 17, 18, 19, 0, 0, 0, 20]`. Les indices 8 à 10 rendent la
frame 0 (vide) ; l'indice 11 (frame 20) n'est employé que par les dialogues du
Dino World.

`006f3dfc(&UI+0x3a8, n)` cadre l'acteur `n`, `006f3c24(&UI+0x3a8, 1000)` pose
l'attente de 1000 ms. Relevé : niveau 2 → acteur 1 ; niveau 4 → acteur 2 ;
niveau 6 → acteur 4 ; **niveau 8 (série 5) → acteur 3** ; aucune autre branche
de `004e7784` n'appelle ces deux fonctions.

## 4. Ce que le client fait maintenant

`village_levels.rs` :

- `LEVEL_STORY` : les douze entrées de la table (niveaux 4, 6, **8** 10, 13,
  15, 18, 19, 23, 25, 27, 30) avec (série, couples portrait/côté, acteur,
  attente) relevés sur les appels `006f36cc` de l'ELF ;
- `CHAIN_STORY` : la chaîne de conditions, dans l'ordre de la source (séries
  15, 18, 19, 16, 17) avec leur niveau minimum et leur drapeau ;
- `Levels::story_flags` : les drapeaux de récit (une seule fois par série) ;
- les branches sans récit (BGTransition, DinoWorld, HabitatCustomization,
  QuestStoryDialog) sont **absentes** : la chaîne les traite comme non
  satisfaites, comme le fait la source quand la sous-fonction rend 0.

`intro.rs` : `PORTRAIT_FRAMES` suit la table `0165b5e0`
(`[8, 9, 10, 11, 12, 17, 18, 19]`, indices 0 à 7) et `story_key` numérote sur
deux chiffres les séries 18 et 19.

## 5. Limites et points non vérifiés

- **Images de portrait** : dans `26_003`, les frames 11, 17, 18, 19, 20, 21 et
  22 ne portent aucun module d'image de personnage (dernier module
  `Image { x: 0, y: 0, w: 0, h: 0 }`) ; seuls le cadre, la bulle et le fond bleu
  sont dessinés. L'indice 3 (frame 11) était déjà dans cet état avant ce lot ;
  les séries 15, 17 et 18 emploient les indices 5, 6 et 7. La vignette du
  personnage vient donc d'ailleurs (archive absente du cache ou contenu
  téléchargé) — UNKNOWNS.
- Le fond passé à `006f36cc` (302, 303, 305, 306) n'est pas appliqué : le
  client garde le fond `19_055` comme avant (limite antérieure à ce lot).
- `DAT_01986044`, `DAT_019ac291`, `00746500`, les trois octets de garde du
  niveau 8 et `UI+0x11fe8` n'existent pas dans le client : les branches qui en
  dépendent ne sont pas réimplémentées.
- Aucune comparaison avec l'original n'a été faite pour les nouveaux récits
  (pas de capture de l'original du niveau 8 ou 9) : la vérification est
  interne (test `level_journey`, captures hors dépôt).
