# 123 — Écrans de connexion avant P55 : ce que le lancement affiche vraiment

Analyse du 30 décembre 2026. Tranche 1, lot `connexion-ecrans`.
Sources : `libiceage.so` d'origine (copie locale
`~/apks/iav_work/lib/arm64-v8a/libiceage.so`, SHA-256
`4b3b342b8ac7350ce78d8792362a09612e9d563811ea0a4fa003cbbe7f94d037`, la même
que celle de [76](76-demarrage.md)) et cache local `~/iav-cache`
(lecture seule pour les clés `.LANG`). Adresse Ghidra = vaddr ELF + `0x100000`.
Aucune vérification visuelle : aucune capture.

## 1. Réponse en une phrase

Le lancement comporte **un seul test réseau** (état 5) et il n'affiche **aucun
écran ni boîte de connexion** : ni en ligne, ni hors ligne. Les panneaux de
connexion que l'état 5 contient (39 « Quitter / Réessayer » avec le texte
`MessageConnectionPrompt`, 40 « OK », 42 « Téléchargement ») appartiennent à
des sous-états dont la valeur n'est **jamais écrite** dans ce binaire : ils sont
inatteignables. Aucun écran de compte (SNS, Gameloft Connect) n'est ouvert au
lancement.

## 2. La séquence de lancement, relue à l'octet

### 2.1 Aiguillage des écrans 1..11

`FUN_004a5568` (Ghidra `004a5568`, ELF `3a5568`) est bien le seul aiguilleur :

- `ldr w8,[x0,#0xd0c]` puis `sub w8,w8,#1`, `cmp w8,#0xa`, `b.hi` → retour ;
- table de 11 offsets i32 signés à **ELF `0x15589cc`** (`adrp x9,0x1558000` +
  `0x9cc`, `ldrsw x8,[x9,x8,lsl #2]`, `add x8,x8,x9`, `br x8`) ;
- les cibles de table sont des **trampolines** `b` situés dans le corps de la
  fonction :

| Écran | Trampoline (ELF) | Handler (Ghidra) |
|---:|---|---|
| 1 | `3a558c` | `004a5bb0` |
| 2 | `3a5594` | `004a7ad4` |
| 3 | `3a5598` | `004a8088` |
| 4 | `3a559c` | `004a8408` |
| 5 | `3a55a0` | `004a8524` |
| 6 | `3a55a4` | `004a9268` |
| 7 | `3a55a8` | `004a9328` |
| 8 | `3a55ac` | `004b1308` |
| 9 | `3a55b0` | `004b1a58` |
| 10 | `3a55b4` | `004b22a0` |
| 11 | `3a55b8` | `004b30b0` |

Aucun état intermédiaire, aucun état de plus que les onze déjà connus.

Remarque de couverture : les handlers 2, 3, 4, 5, 6 et une partie des écrans
8..11 **ne sont pas dans le dump** `~/tmp/reborn-exports/all.txt` (trou
`0x4a7780..0x4b4aac`). Toute la présente note vient donc du désassemblage
`llvm-objdump` de la copie locale, pas du catalogue de fonctions.

### 2.2 État 5 : le seul test de connexion du lancement

Sous-aiguillage sur `param_2` (0 entrée, 1 mise à jour, 2 dessin, 3 sortie),
table ELF `0x1558acc` :

| `param_2` | Cible ELF | Rôle |
|---:|---|---|
| 0 | `3a8564` | entrée : `UI+0xed4 = 0xc`, remise à zéro de `UI+0xee1`, mémorise l'heure en `UI+0xee8` |
| 1 | `3a85cc` | mise à jour : appelle `FUN_0039d4c8`, puis le sous-aiguillage |
| 2 | `3a8fe4` | dessin : `FUN_0043f910(ui,0x51a,2)` puis `FUN_004f4b2c(ui, mode)` |
| 3 | `3a8668` | sortie : ferme les panneaux 0x26 et 0x35, vide `UI+0xd80` |

Le **sous-état** est `UI+0xed4`, aiguillé par `add w8,w8,#1 ; cmp w8,#0xd`
(table ELF `0x1558adc`, 14 entrées) : l'index vaut `ed4 + 1`, donc la cible est
au bloc `ed4 = index − 1`.

**Test réseau** : `GLSocialLib_ConnectionChecker::isInternetConnectionPresent()`
(PLT ELF `0x2be160`), appelé à **ELF `0x3a8f44`** (Ghidra `004a8f44`). Le
binaire compte 15 autres sites d'appel (`6498c4`, `649ca8`, `64a224`, `6a3b70`,
`6f36e4`..`6f4178`, `89b46c`), **tous hors des handlers du lancement** :
`3a8f44` est le seul appel de la séquence 1..11.

Branche « pas de réseau » (`tbz` sur le retour, cible ELF `0x3a90b4`) :

```
3a90b4  d16 = 1        ; transition d'écran
3a90b8  w9 = 0x17ca
3a90c0  ee1 = 0
3a90c4  d88 = 0
3a90c8  d80 = 0
3a90d4  si UI+0x17ca != 0 : FUN_004bcc38(ui,0x2a)   ; ferme le panneau 42 s'il est ouvert
3a90ec  b 0x3a8fa4                                   ; fin, aucun panneau ouvert
```

Branche « réseau présent » : `w21 = 0`, retour par `0x3a8fa4` sans rien
afficher. **Dans les deux cas, aucun texte, aucun panneau.** Le sous-état était
déjà passé à `-1` juste avant, à `0x3a8f3c`.

### 2.3 Sous-états : valeurs écrites et blocs

Relevé exhaustif des écritures de `UI+0xed4` (scan de tous les magasins 32 bits
de la page `.text` à cet offset : 16 sites, tous dans le handler sauf trois
homonymes d'autres structures à `43354c`, `9e4a14`, `9e5360`) :

| Valeur | Écrite à (ELF) | Bloc qui l'écrit | Bloc atteint seulement si |
|---:|---|---|---|
| `0xc` | `3a8568` | entrée | — |
| `9` | `3a89a4` | `3a8988` | `ed4 = 12` |
| `1` | `3a87bc` | `3a87b0` | `ed4 = 0` |
| `0` | `3a888c` | `3a8880` | `ed4 = 10` |
| `0` | `3a8980` | `3a8894` | `ed4 = 11` |
| `3` | `3a8f1c` | continuation `3a8ea4` du bloc `3a882c` | `ed4 = 3` |
| `7` | `3a90fc` | continuation `3a8ea4` | `ed4 = 3` |
| `6` | `3a9188` | `3a87c4` | `ed4 = 1` |
| `8` | `3a9194` | `3a87c4` | `ed4 = 1` |
| `-1` | `3a8f30`, `3a8f3c`, `3a8f9c`, `3a9128` | blocs `3a8f20`, `3a8f38`, `3a8f58`, `3a9124` | voir ci-dessous |

**Jamais écrites : `2`, `4`, `5`, `10`, `11`.** Conséquence en cascade :

- `ed4 = 10` et `11` ne sont jamais posés → les blocs `3a8880` (liste de packs,
  `FUN_0067dd64`) et `3a8894` (`updateNews`, lecture de version) sont morts ;
- donc `ed4 = 0` n'est jamais posé → `3a87b0` (remise à zéro du gestionnaire de
  téléchargement par `FUN_0067f428`) est mort ;
- donc `ed4 = 1` n'est jamais posé → le bloc `3a87c4` est mort, et avec lui
  `ed4 = 6` (`3a9188`) et `ed4 = 8` (`3a9194`) ;
- `ed4 = 3` n'est écrit qu'à l'intérieur du bloc qu'il déclenche → mort aussi ;
  donc `ed4 = 7` (et la continuation `3a8ea4`) est mort.

**Seule chaîne atteignable** : `0xc` (entrée) → `9` (`3a8988` : attente du
drapeau `DAT_18d67f4 & 1` ou du délai `(maintenant − UI+0xee8) >> 4 >= 625`,
soit 10 000 ms) → bloc `3a89e8` → `-1` → bloc `3a8778`.

### 2.4 Le bloc final (`ed4 = -1`, ELF `3a8778`)

```
3a8778  bl 0x54437c ; [x0+0x170] = 0
3a8780  bl 0x54437c ; bl FUN_0067df80        ; détruit le gestionnaire DLC
3a8788  d78 = 7        ; écran suivant après le 3
3a879c  d74 = 1        ; chargeur
3a87a0  d10 = 3        ; demande l'écran 3
3a87a4  d14 = 1        ; transition armée
3a87a8  PackageUtils::SetKeepScreenOn(false)
```

C'est exactement la branche « hors ligne » notée en U028 : elle recharge
l'écran 3 avec `d78 = 7`, puis `FUN_004bf8a0` (`004bf8a0`) demande l'écran
`d78` par `FUN_004a5b58` — **le trajet `1→2→3→4→5→3→7` aboutit au village sans
P55**. Le test réseau ne change rien à la destination, seulement le chemin
(`0x3a8f44` → `0x3a90b4` ou retour direct).

### 2.5 Où se branchent les panneaux de connexion

`FUN_004f4b2c` (Ghidra `005f4b2c`, ELF `4f4b2c`, 5804 octets) est appelé par
l'état 5 au dessin (`ELF 0x3a9098`, argument `mode` = 1..5). Il aiguille sur
l'écran courant puis, pour `UI+0xd0c == 5`, sur `mode` :

| `mode` | Contenu | Source |
|---:|---|---|
| 1 | image désignée par `&DAT_0165c6c9` (chaîne de 3 caractères, contenu non vérifié), puis `FUN_005f68d0` | `case 5 / case 1` |
| 2 | texte `MessageUpdateCheck` (section 364) flottant via `FUN_00621604` | `case 5 / case 2` |
| 3 | `UI+0xd16 = 1` + même image + `FUN_005f68d0` | `case 5 / case 3` |
| 4 | image + **panneau 0x27** (`FUN_004db290(ui,0x27,5,3)`) + texte **`MessageConnectionPrompt`** (section 367), deux passes ombre/blanc sur la police de slot `0x28e0` | `case 5 / case 4` |
| 5 | texte `MessageSpacePrompt` (section 369) | `case 5 / case 5` |

Références de la chaîne `MessageConnectionPrompt` (`"MessageConnectionPrompt"`,
0x17 octets, table `.rodata` à `0x15623cb`) : ELF `4f5584` et `4f5664` (dans
`FUN_004f4b2c`), `3b279c` (handler de l'écran 10), `5ffc24`, `763150`.

Choix du `mode` (ELF `3a8fe4`..`3a9098`) :

- `UI+0xee1 != 0` → 1 ;
- `UI+0x17c7 != 0` (panneau 0x27 = 39 **ouvert**) → 4 ;
- `UI+0x17c8 != 0` (panneau 0x28 = 40 ouvert) → 5 ;
- `ed4 ∈ {-1,3}` (`1 << (ed4+1)` & `0x11`) → 3 ;
- `ed4 ∈ {0,1,9}` (`& 0x406`) → passe par le test panneau 42 / `DAT_18ac502`
  puis retombe sur le test des panneaux 39 et 40 → 2 ;
- sinon → 2.

Conséquence : la chaîne atteignable (`12` → `9` → `-1`) dessine `mode 2` (texte
`MessageUpdateCheck`) pendant la vérification, puis `mode 3` une fois `ed4 = -1`.

Les drapeaux `0x17c7` / `0x17c8` / `0x17ca` sont les cases « panneau ouvert » du
tableau `UI+0x17a0+id` posé par `FUN_00497640` (ouverture de panneau,
`*(ui+0x17a0+id)=1`) et remis à zéro par `FUN_004bcc38` (fermeture) :
`0x17a0+0x27 = 0x17c7`, `0x17a0+0x28 = 0x17c8`, `0x17a0+0x2a = 0x17ca`.

Ouvertures de panneaux dans l'état 5 (scan des appels `FUN_00497640` de tout le
binaire, argument lu dans `w1`) :

| Appel (Ghidra) | Panneau | Bloc | Atteignable |
|---|---:|---|---|
| `004a8644` | 39 (0x27) | `3a8608` | non (`ed4 = 6` ou `7`) |
| `004a8878` | 40 (0x28) | `3a8850` | non (`ed4 = 8`) |
| `004a8e70` | 42 (0x2a) | `3a89e8` | oui, mais gardé par `FUN_007461a4() & 1` |

`FUN_004bcc38` ferme 42 (`004a8e94`, `004a8f64`, `004a90e4`) et 38/53 à la
sortie (`004a8694`, `004a86a4`).

**Conclusion** : la boîte « Quitter / Réessayer » avec `MessageConnectionPrompt`
(mode 4) exige le panneau 39 ouvert, donc `ed4 = 6` ou `7`, donc une valeur de
sous-état jamais écrite. Elle **n'est pas affichée** dans ce binaire.

### 2.6 Clés `.LANG` de connexion : aucune dans le lancement

Balayage complet : pour chaque clé du cache contenant « onnect », `NoInternet`
ou `Cloud_` (82 clés dans `~/iav-cache/lang/22.pak_000.bin`, lue par
identifiant, format `u16 id_len + id + u16 text_len + text + u32 section`), on
cherche l'adresse de la chaîne littérale dans `.rodata`, puis tous les couples
`adrp`+`add` (fenêtre de 6 instructions) qui la désignent.

Résultat par zone (bornes ELF : lancement = `3a5568..3b1308`, écrans 8..11 =
`3b1308..3b4600`) :

| Clé | Section | Références proches du lancement |
|---|---:|---|
| `MessageConnectionPrompt` | 367 | `3b279c` (écran 10) |
| `MessageGeneralConnectionProblems` | 400 | `3b242c` (écran 10) |
| `MainNoInternetConnection` | 131 | `3b2b1c` (écran 10) |
| `MessageConnectionProblems` | 161 | aucune dans la zone (10 références, toutes hors) |
| `MessageNotConnected` | 148 | `4f3ee4` (hors) |
| `MessageNotConnected2` | 149 | `53e83c` (hors) |
| `MainGameloftConnect` | 391 | `464480` (hors) |
| `MainConnect` | 19 | **aucune** référence dans le binaire |
| `MainLiveOpsNotConnect1` | 165 | 7 références, toutes hors (`48a984`, `503b68`, `503c44`, `6b6d90`, `6cbc7c`, `6d68fc`, `7b30bc`) |
| `MainLiveOpsNotConnect2` | 166 | aucune |
| `Cloud_*`, `MessageIAP_Popup_ConnectionFailed*`, `Android_ConnectToFacebook_ANMP`, `MessageConnect` | — | toutes hors |

**Aucune clé de connexion n'est citée par un handler du lancement** (états 1 à 7).
Les trois seules références proches appartiennent aux **écrans 10 et 11**
(chargement de gameplay avec overlay Java), demandés hors lancement : les appels
`FUN_004a5b58(ui, 10)` et `FUN_004a5b58(ui, 11)` sont à Ghidra `004e5e38` et
`00638da0`, tous deux hors des handlers 1..11.

### 2.7 Aucun écran de compte au lancement

Ouvertures des panneaux de compte, relevées par le même scan des appels à
`FUN_00497640` :

- panneau **45** (SNS / Facebook, `SNS_Login_Button_Text`, `SNS_LoggedInAs`) :
  `004c8f80`, `00635b58`, `00636a60` — aucun n'est un handler du lancement ;
- panneau **18** (menu communauté Gameloft, `MainGameloftConnect`) : `004cc6a4`
  (callback HUD).

## 3. Ce que le client fait aujourd'hui

`crates/reborn-app/src/loading.rs` enchaîne logo → branche de première ouverture
`0048c6b4` (P55) → attente 1000 → zoom 1000 → consigne P0. Rien n'y est
inventé : **il n'y a rien à ajouter avant P55**, le lancement original
n'affichant aucun écran de connexion.

Le seul écart de lancement que cette analyse met au jour est un texte de
chargement et non une boîte de connexion : pendant l'état 5, `mode = 2` dessine
`MessageUpdateCheck` (section 364) tant que le sous-état vaut `12` (attente du
drapeau de configuration en ligne ou du délai de 10 000 ms) et `9`. Ce point
n'est pas traité ici : il relève de l'écran de chargement (U014), pas de la
connexion.

## 4. Inconnues restantes

- **U014 (inchangée)** : aucun rendu du texte `MessageUpdateCheck` n'a été
  observé ; le client ne dessine pas l'état 5.
- **U028 (inchangée)** : le trajet prouvé s'arrête à l'écran 7 ; l'appel à
  `0048c6b4` qui ouvre P55 n'est toujours atteint par aucun des handlers du
  lancement.
- Nouvelle inconnue proposée, **U031** : `MainConnect` (section 19) et
  `MainLiveOpsNotConnect2` (section 166) n'ont **aucune** référence dans
  `libiceage.so` : ces textes ne sont affichés par aucun écran de cette version.
- Nouvelle inconnue proposée, **U032** : la valeur du réglage LiveOps comparée à
  `none` / `optional` / `required` (bloc `3a8e10`, `3a8a4c`) — la clé exacte
  lue dans la table de configuration n'est pas identifiée ; c'est elle qui
  décide si l'état 5 exige une mise à jour (`UI+0xee0` / `UI+0xee1`).

## 5. Commandes et reproductibilité

```bash
# aiguillage des écrans 1..11 et sous-états de l'état 5
python3 - <<'PY'
import struct
d=open('/home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so','rb').read()
for base,n,nom in ((0x15589cc,11,'écrans 1..11'),
                   (0x1558acc,4,'état 5, param_2'),
                   (0x1558adc,14,'état 5, ed4+1')):
    print(nom)
    for i in range(n):
        v=struct.unpack_from('<i',d,base+4*i)[0]
        print(' ', i, hex(base+v))
PY

# handler de l'état 5, désassemblé avec les constantes
llvm-objdump -d --no-show-raw-insn \
  --start-address=0x3a8524 --stop-address=0x3a9268 \
  ~/apks/iav_work/lib/arm64-v8a/libiceage.so

# tous les appels au test réseau du binaire (15 hors lancement, 1 à 3a8f44)
llvm-objdump -d --no-show-raw-insn ~/apks/iav_work/lib/arm64-v8a/libiceage.so \
  | grep 'isInternetConnectionPresent'
```

Le reste (tables `0x1558acc` / `0x1558adc`, relevé des écritures de `UI+0xed4`,
balayage des couples `adrp`+`add` vers les chaînes) est fait par des scripts
jetables conservés hors dépôt (`/tmp/ann.py`, `/tmp/etat5.txt`).
