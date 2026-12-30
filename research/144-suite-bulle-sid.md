# 144 — La caméra sur Sid, son arrêt, la bulle de texte et le panneau de quête

Suite de [137](137-suite-apres-dialogue-3.md). Retour du propriétaire après l'essai
du 30 décembre :

> « La bulle de texte où Sid parle n'apparaît pas. La caméra est censée aller sur
> Sid et Sid est censé arrêter de bouger. Et quand on clique sur la bulle de
> quête, il devrait y avoir l'interface de la quête qui s'ouvre. »

Dump `~/tmp/reborn-exports/all.txt` (20 233 fonctions). Aucune capture : le
propriétaire juge l'écran.

## 1. La caméra : `008697e0`, seuil 50 px, tolérance de zoom 0,4

`008697e0(param_1 = x, param_2 = y, param_3 = zoom, param_4, param_5,
param_6 = &DAT_019ac2e8)` :

```c
FUN_008697e0(x, y, zoom, seuil, tolérance, cam) {
  FUN_00869888(x, y, seuil, cam, 0, 0);       // cible, si la distance atteint le seuil
  if (cam+0x8c8 < zoom) zoom = cam+0x8c8;     // zoom maximal
  if (zoom < cam+0x8c4) zoom = cam+0x8c4;     // zoom minimal
  if (tolérance != 0 && |zoom − cam+0x38| >= tolérance) { 004974e4(); 004974f4(); }
  FUN_00869948(zoom, tolérance, cam, 0);      // arme le zoom
}
```

- `00869888` : `param_3 == 0` ou `param_3² <= 00739b88(x − *cam, y − cam[1])`
  (distance au carré) → `cam[4] = x`, `cam[5] = y`, `cam[2..3] = cam[0..1]` :
  la cible est prise et l'interpolation part de la position courante.
- `00869948` : refuse le zoom si `|zoom − cam+0x38| < tolérance`.
- `008699fc` interpole sur **1000 ms** (`MOVE`, research/91).

Les deux appelants vivants qui portent des littéraux (les autres passent par
`0070a4c0`) :

| Appelant | Appel |
|---|---|
| `0050bf6c` cas 4 / 0xb / 0xc / 0x1d / 0x1e / 0x30 (action « aller à l'entité ») | `008697e0(x, y + (DAT_0198695c × −0,25)/zoom, zoom, 0x42480000, 0x3ecccccd, cam)` |
| `00533d54` (même action par nom) | `008697e0(x, y + (DAT_0198695c × −0,25)/zoom, zoom, 0x42480000, 0x3ecccccd, cam)` |

`0x42480000` = **50** (seuil), `0x3ecccccd` = **0,4** (tolérance de zoom),
`DAT_0198695c = 640`, donc le point visé est `(x, y − 160/zoom)`, et le zoom
demandé est le zoom courant : la caméra **ne change pas d'échelle**, elle
recadre sur l'acteur.

Le client passe maintenant `quest::CAMERA_THRESHOLD` (50) au lieu de 0 dans
`Projection::update_camera`, et journalise
`008697e0 : caméra vers (x, y), seuil 50 px (00869888), tolérance de zoom 0.4 (00869948)`.

## 2. Ce qui gèle le marcheur : `+0x310` (première ligne de `0071ee64`)

`0071ee64` (mise à jour d'un QuestNPC, slot `+0x10` de `01934c40`, relu à
Ghidra, `research/108`) :

```c
if ((char)param_1[0x62] == '\0') goto LAB_0071f0bc;   // param_1[0x62] = *(long*)(+0x310)
…  horloge sociale, arrêt, choix de direction, 0071c0fc …
LAB_0071f0bc:
  if (!passable(+0x1c)) { 0065d4f0(...) → 0073c23c(acteur, case); }
```

`+0x310` nul ⇒ **aucune direction, aucun pas** : la machine d'état est sautée,
il ne reste que le contrôle de case franchissable. Ni `+0x2b8` (direction,
écrit par `0071b45c`) ni `+0x2c8` (horloge sociale) ne gèlent quoi que ce soit.

Qui l'écrit :

| Fonction | Valeur |
|---|---|
| `006cc45c` (création des acteurs, boucle `0071e1f8`) | `*(undefined1 *)(plVar2 + 0x62) = 0` pour **chaque** acteur créé |
| `006cc45c`, fin | `+0x310 = 0` encore pour les acteurs 0 et 1 (après `006cc798`) |
| `006cd254(param_1, param_2, gestionnaire, numéro)` | `+0x310 = 1`, puis `0071e350`, `0073cdfc`, `0071b24c`, `0073d254(0)`, `0071ed8c(0)` |
| `006b8f90`, `006e80f4` (retrait de la liste active) | `+0x310 = 0` |

`006cd254` n'est appelé que par `006cc798`, dans la branche « acteur inactif
et (`+0x344 != −1` ou `+0x354 != 0`) » : l'acteur est **replacé** (recherche
`0065d37c` au masque `0x801` depuis l'origine de son numéro) puis réactivé. La
queue de `006cc798` enchaîne `0071ed54(acteur, 3)` pour l'acteur 0 (2 pour les
autres) puis `0071ed8c`, qui remet la direction à zéro.

Conséquence dans le tutoriel : les acteurs 0 et 1 sont **immobiles** depuis
`006cc45c` ; `006c57b8` (appelé par `004d1858` au CONTINUE du panneau 0xb)
enchaîne `006c9af0` → `006c7e48` → `006cc798`, qui réactive le porteur de la
quête ouverte (`0071eae8` vient d'écrire `+0x344`) puis le remet à l'arrêt.
`00499958(UI, n)` (action `006f611c`) arrête encore : `0071ed54` deux fois,
`0071b7fc`, puis `008699d4(cam, {x, y − 160/zoom})`.

Le client porte désormais `Walker::active` (`+0x310`) : nul à la création,
`Herd::activate` sur le porteur (006cd254 + queue de 006cc798), `Herd::stop`
réappliqué tant que la bulle est offerte (le pas `006f611c` reste armé).

**Ouvert** : `0071ee64` reprend la marche au bout de `0xfa1` ms si
`*PTR_DAT_01984190` est nul ; ce drapeau n'apparaît **nulle part ailleurs**
dans les 20 233 fonctions et le `.so` n'est pas dans cet environnement. Le
client réapplique l'arrêt plutôt que d'inventer une règle.

## 3. La bulle de texte de Sid : la surface P55, texte `loc_intro`

Le clic sur la bulle de quête passe par `0071f160` :

```c
if (+0x344 != -1 && +0x2a7 == 0) {
    006c89b0(gestionnaire, +0x344, 1, 0);
    004973e0(UI, 9);          // 006f7164 : ferme un panneau de type 9
    0071eae8(acteur);
}
```

`006c89b0`, branche `*(char *)(quête + 0x52) != 0` (quête **en attente**) :

1. `UI+0x11f2c = rang`, copie du nom dans `UI+0x1d10` ;
2. `local_130 = 0072ea74(loc_intro)` puis `0072f248` ;
3. `uVar3 = *(définition + 0xf0)` (animation de l'icône), `uVar4 = *(définition
   + 0x104)` (numéro d'acteur) ;
4. `006f36cc(0, 0, &DAT_019ac3a8, 0, uVar3, <texte loc_intro>, <copie>,
   &LAB_004e5064, …, **3**, uVar4, 1, 1, −1, …, "MessageCashConfirmCancel",
   "MessageCashConfirmYes", …)` ;
5. `*(quête + 0x52) = 0` : `0071eae8` éteint la bulle à l'image suivante.

`006f36cc` fabrique l'objet de dialogue (`006f4858`, 0xe8 octets) et l'empile
par `006f39f4` : c'est **la même surface que le second dialogue** (`005e1844`
cas 55, `panels/19_055.bin`, bulle + portrait + flèche). `006f4ae8` en lit la
sorte (`+0x80` = 3), le texte (`0049742c`), les deux libellés et l'icône.

Clés `.LANG` : `loc_intro` de la définition (`Quest_Intro_Breeding1` pour
`Breeding1`), `MessageCashConfirmYes`, `MessageCashConfirmCancel`.

Le client construit ce dialogue avec `Dialogue::load_keys` (une seule ligne,
côté 0) et l'affiche : journal
`006c89b0 : quête en attente (+0x52) → 006f36cc, texte « Quest_Intro_Breeding1 » …`.

**Limite** : les deux **boutons** `MessageCashConfirmYes` / `Cancel` ne sont
pas peints (leurs images ne sont pas décodées dans `005e1844` cas 55) ; la file
se ferme au relâchement suivant (`006f56ac`), ce qui est la branche « oui ».

## 4. Le panneau de quête : `19_008`, ouvert par `00497640(UI, 8, 1, 1)`

`006c89b0`, branche `+0x52` **nul** (acceptation) :

```c
sfx_ui_open ; *(quête + 0x52) = 0 ; 006caac0(gestionnaire, quête);
00499b1c(UI, 6|4|3|5|0|7|2, 1)   // selon le nom de la quête (H_Decoration3, H_Crafting1, …)
UI+0xb1c = *(définition + 0x104) ;   // numéro d'acteur
00497640(UI, **8**, 1, 1) ;          // ★ le panneau de quête
```

`00497640` est l'ouvreur de panneau (`004bcc38` le ferme). `005e0850` cas 8
appelle `006ce6b0`, qui parcourt les **trois** tâches (`+0x30`, pas de 0x18) et
appelle `006ce860(panneau, rang, tâche, définition, x, y)` pour chacune.

`blobs/19_008.bin` (1016 octets) se lit comme `panels/19_055.bin` : 23 fiches
`(type, …, n)` — 10 fiches `type 1` (25 mots) et 13 fiches `type 7` (11 mots,
qui référencent une fiche `type 1` par leur mot 11) :

| Fiche | Type | Sprite / image | Rôle dans `006ce860` |
|---|---|---|---|
| 0 | 1 | `600` image 0 | fond du panneau (`1, 1, 480, 290`) |
| 1 | 1 | `200` image 12 | titre, `param_5/6` |
| 2 | 1 | `202` image 42 | habillage |
| 13 (0xd) | 1 | `202` image 44 | cadre d'une ligne de quête |
| 14 (0xe) | 1 | `4` image 285 | base « terminée » |
| 15/16/17 | 7 | `350` / `423` / `527` image 86 | les trois états de la ligne (`uVar25`) |
| 18 (0x12) | 7 | `66` image 68 | icône / badge |
| 19 (0x13) | 1 | `200` image 23 | état sélectionné (`FUN_00498b50` le réécrit) |
| 20 (0x14) | 7 | `171` image 25 | libellé |
| 21 (0x15) | 1 | `200` image 21 | compteur |
| 22 (0x16) | 7 | `150` image 91 | ligne de commande |

Textes : nom de la quête (`+0x18` de la tâche), compteur `"%s / %s"` ou `"%d"`
selon `+0x88`, bouton `Quest_GoToBTN` (ou `Quest_SkipBTN`/`MainSkip` pour la
quête 0x27), icône `34_001` animation `+0xf0`.

**Reste à faire** : le dessin `006ce860` n'est pas reproduit (positions
`004db290`/`00498b50` sur la fiche en mémoire, `005433e8`/`0053f4d4`/
`0053f910`/`0053fc80` pour le texte, `006cddc0` pour l'état). Le client
journalise l'ouverture et ne peint rien. Inscrit en `U038`.
