# 66 — Dossier Ghidra du panneau P=12 « Menu / pause »

Analyse statique du 27 décembre 2026 (tâche C23). Projet Ghidra **privé**
`~/tmp/ghidra_proj_c23`, copie de `~/tmp/ghidra_proj_e7`, binaire
`/home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so`
SHA-256 `4b3b342b8ac7350ce78d8792362a09612e9d563811ea0a4fa003cbbe7f94d037`,
base d'image `0x100000`. Les sorties brutes (pseudocode, listings, tables)
restent hors dépôt dans `/home/yatomi/tmp/c23/`. Commandes et vérifications :
[transmission](../docs/archive/progress/dossier-panneau-ui.md).

**Adresse Ghidra = vaddr ELF + 0x100000.** Toutes les adresses, offsets et
tailles sont hexadécimaux ; les indices de fiche `i` et les identifiants de
panneau `P` sont décimaux. Chaque fait porte son adresse et un niveau de
confiance : **élevé** = lecture directe du code ou de la table, **moyen** =
faisceau d'indices, **bas** = piste non vérifiée. Aucun pseudocode n'est
recopié ; ce document est une synthèse. Les valeurs de jeu (positions,
tailles, clés réellement affichées) vivent dans les **données de panneau**
chargées à l'exécution : elles sont désignées ici par leur formule et leur
accès, pas recopiées.

## 1. Panneau retenu

- **`P = 12`**, nom d'écran **« Menu / pause »** (menu principal et menu
  d'options atteint par le bouton *Menu* du HUD, `MainHelp`, `MainSettings`,
  `MainAbout`, `MainPrivacyPolicy`, `MainTermsOfUse`,
  `MainCustomerSupport`). Recommandation de [64 §5](64-ui-panneaux.md), aucun
  fait de C21 ne la contredit ; c'est le premier panneau non-HUD de la liste
  de priorité.
- **Entrée de la branche** : `562200` (`table 1659640[12]`, confirmation
  [64 §2](64-ui-panneaux.md) et lecture de la table, confiance élevée).
- **Ouverture** : `497640(UI, 0x0c, 0, 1)` (ouvreur de panneau). Depuis le
  HUD : callback `49e3a4` du bouton « Menu » (fiche 91 de P=0,
  [63](63-hud-code.md), [64 §4](64-ui-panneaux.md)).
- **Fermeture** : `4bcc38(UI, 0x0c, 0)`, atteint par le bouton retour
  `49ea08` (fiche 0 de P=12) et par la pile retour `49e844`
  ([30 §3](30-interface-1to1.md)). Cas `0x0c` de `4bcc38` : musique `m_title`
  et nettoyage (`641ec0`, `7f2360`), confiance élevée sur l'appel
  ([30 §3.1](30-interface-1to1.md)), moyenne sur le rôle « retour au menu ».
- **Rôle précis** : c'est un panneau **liste de boutons + libellés** unique et
  réutilisé : le même corps affiche soit le menu normal, soit une **console
  de debug** selon l'octet `UI+1200f` (§5). Les libellés sont des fiches de
  texte distinctes des boutons (§6, §8).

### Correction à C21

[64 §3](64-ui-panneaux.md) annonçait ~200 bras pour P=12 et une table de
sous-dispatch débordant sur les tables voisines. Après lecture directe des
bornes, le panneau P=12 possède **deux** tables de sous-dispatch courtes :

| Table | Garde | Entrées | Indices `i` |
|---|---|---|---|
| `165a2c8` | `sub w8,w25,#0x1b; cmp w8,#0xa; b.hi` @ `56626c`–`566274` | **11** | 27…37 |
| `165a260` | `sub w8,w25,#0x1b; cmp w8,#0x19; b.hi` @ `562258`–`562260` | **26** | 27…52 |

La table `165a528` (216 i32 pointant dans tout le bloc UI) n'a **aucune
référence** (contrôle par `DecompXrefs`, `18.log`) et n'appartient donc pas à
P=12. La valeur « 200 » de C21 venait de cette table prise par défaut.
Confiance élevée sur les bornes (deux `cmp` immédiats + xréfs uniques de
`165a2c8`/`165a260` vers `566280`/`56226c`).

## 2. Cadre commun : boucle de dessin et ordre

`55e500(UI, P, …)` parcourt les fiches du panneau par **indice croissant**
(`i = 0 … UI+11b0[P]-1`), table de pointeurs `UI+1190[P]`, et aiguille sur le
type `fiche[0]` (i16) — lecture `21-panel-loop.txt`, confiance élevée :

| Type | Condition | Appel (Ghidra) | Rôle |
|---|---|---|---|
| 1 | `fiche[10]` (`+0x14`) ≠ 0 | `54313c` | sprite / bouton (image) |
| 2 | `fiche[7]` (`+0x0e`) ≠ 0 | `5df2ec` | élément animé |
| 4 | — | `5df108` | élément de type 4 |
| 7 | `fiche[7]` (`+0x0e`) ≠ 0 | `55e820(UI,P,i)` | texte / libellé |

Cas particulier hors P=12 : `P=0x13`, `i=0x85` découpe via `73f004`.
**Aucun `73f004` (glScissor) n'est appelé dans la branche P=12** : pas de
découpage propre au panneau (confiance élevée sur l'absence d'appel dans le
corps atteignable, cf. `panelmap`/`vectors` C21 et relecture du code).

Avant la boucle, `55e500` règle l'état de fondu `UI+0x818`/`UI+0x81c`
(confiance élevée) :

- panneau au sommet de la pile (`*(UI+0x240-4) == P`), `UI+8f8 >= 0`,
  `UI+8f4 == 1` → glissement vertical : `Y += hauteurÉcran + hauteurÉcran*t/(-300)`
  (`DAT_165867c = -300`, `-1.0` en flottant ; `PTR_DAT_1983e90` = hauteur
  d'écran). La même quantité est ajoutée par `4db290(…,3)` (Y3) et par la
  variable `T` de `55e820`.
- mêmes conditions avec `UI+8f4 == 2` → **fondu** : `UI+0x818 = 1.0`,
  `UI+0x81c = t / DAT_165ba00` (durée non résolue, §12).
- sinon `UI+0x818 = UI+0x81c = 1.0`.

**Ordre de dessin de P=12** (confiance élevée, indices croissants) :
fiches `0…26` (boutons/sprites, type 1 ou autre selon les données), puis
fiches `27…37` (libellés de texte, type 7) dans l'ordre 27, 28, 29, 30, 31, 32,
33, 34, 35, 36, 37. Les fiches 14, 15, 16, 17 et 19 sont masquées à
l'ouverture (§8). Aucune autre source d'ordre n'a été trouvée : l'ordre est
celui des indices de fiche, sous réserve des conditions de visibilité.

## 3. Structure d'une fiche et source des données

Champs lus par le code de P=12 (offsets dans la fiche, confiance élevée) :

| Offset | Type | Sens | Preuve |
|---|---|---|---|
| `+0x00` | i16 | type (1, 2, 4, 7) | `55e500` `switch(*puVar10)` |
| `+0x04` | i16 | `x` | `55e8fc` `ldrsh [x8,#4]`, `5f1340` `psVar9[2]` |
| `+0x06` | i16 | `y` | `55e1c8` (C19) |
| `+0x0a` | i16 | largeur `L` | `55e8f4` `ldrsh [x8,#0xa]` |
| `+0x0c` | i16 | hauteur `H` | `55e8f8` `ldrsh [x8,#0xc]` |
| `+0x0e` | i16 | animation / drapeau type 2 et 7 | `55e500` `puVar10[7]` |
| `+0x12` | i16 | bouton créé (nombre d'entrées) | `5e0850` cas 0xc, `*(short*)(fiche+0x12) < 1` |
| `+0x14` | i16 | visibilité bouton (1 = visible) | `4cbf70`/`4e3c54`, `58f518` (fiche 7) |
| `+0x1a` | u16 | zone tactile du texte | `55e91c` `ldrh [x8,#0x1a]`, `5f1340` `psVar9[0xd]` |
| `+0x1c` | u16 | booléen transmis à la zone tactile | `5f1340` `psVar9[0xe]` |
| `+0x2e` | i16 | index du bouton dans `UI+11a0[P]` | `5e0850` cas 0xc |

- Le nombre de fiches `UI+11b0[P]` et les pointeurs `UI+1190[P]` sont **des
  données** (pas des constantes du binaire). `UI+1198[P]` conserve la copie
  d'origine ; `55328c(UI,P)` recopie `1198 → 1190` (restauration avant
  ouverture, confiance élevée sur la fonction, `07-defs.log`). L'origine
  fichier de `1198` n'a pas été tracée.
- **Conséquence** : les coordonnées, tailles, clés et identifiants de sprites
  de P=12 sont dans le cache local, pas dans `libiceage.so`. Ce dossier donne
  les **formules** et les **clés de texte** (constantes du code) ; les
  rectangles absolus restent à relever à l'exécution (§12).

## 4. Branche d'entrée `562200` : préambule

Exécuté pour chaque fiche de texte (type 7) de P=12 (`562200`–`562254`,
confiance élevée) :

1. `78e550(1.0, 1.0, 1.0, UI[1cf8]+0x28d0)` — écrit la couleur blanche
   (R,V,B) dans l'objet police d'identifiant **`0x51a`** (`0x28d0 / 8`).
   `78e550` écrit `+0x248`, `+0x24c`, `+0x250` et lève `+0x31a` (`15-helpers.log`).
2. `53f910(UI, 0x51c, v)` avec `v = 10` si `UI+11fe8 != 0`, sinon `v = 1` :
   règle la couleur courante de la police **`0x51c`**. Variante 1 =
   (0.133, 0.588, 0.788) bleu-gris ; variante 10 = (0.341, 0.722, 0.0) vert ;
   variante 0 = blanc (1,1,1) (constantes `1658710/14/18`, `16586dc/e0`,
   relues dans le binaire, confiance élevée sur les valeurs, moyenne sur le
   rôle de `UI+11fe8`, drapeau lié à la langue/police, cf. `53f910` cas 2).
3. `UI+1200f` = mode debug ; aiguillage sur `i` (§5).

Le préambule ne dessine rien : c'est la préparation des couleurs par défaut
(le « DLC » de la fiche 32 est le seul texte qui ne rappelle pas `53f910`).

## 5. Aiguillage par indice de fiche

`w25` = `i` (paramètre `w2` de `55e820`, `55e858` `mov w25,w2`), confiance
élevée.

| Chemin | Condition | Table | Bornes |
|---|---|---|---|
| normal | `UI+1200f == 0` | `165a2c8` | `i` ∈ 27…37 |
| debug | `UI+1200f != 0` | `165a260` | `i` ∈ 27…52 |

Hors bornes → épilogue `5cc1dc` (aucun dessin). En mode debug, les mêmes
indices 27…37 servent aux **libellés de debug** (table §7.2) : le panneau
affiche la console de debug à la place du menu.

## 6. Textes — mode normal (table `165a2c8`)

Pour tous ces armements : position `(X,Y)` transmise par le cadre commun
(§2), `X = x + (L>>1)`, `Y = T + (H>>1) + Y3(12,i)` ; **alignement 3**
(centré), **alpha 255**, échelle **1.0** (`0x3f800000`). Les deux fonctions de
dessin appliquent une **ombre noire en (X+1, Y+1)** d'intensité
`alpha × 1/3` (`DAT_165873c = 1/3`, soit 85 pour 255), puis le texte en
couleur **variante 0 = blanc** (`53f910` cas 0). Confiance élevée
(`543028`, `5e0050`, `53f910`, `791230` dans `20-text.log`).

| `i` | bras | clé `.LANG` | police | fonction | condition | confiance |
|---|---|---|---|---|---|---|
| 27 | `56628c` | `MessageDidomigate_Title` | `0x51b` | `543028` | `UI+b3e != 0` **et** `641c8c()+0x31 == 0` | élevée |
| 28 | `58f554` | `MainAccount_Deletion` | `0x51b` | `543028` | aucune | élevée |
| 29 | `58f420` | `MainSettings` | `0x51a` | `5e0050` | aucune | élevée |
| 30 | `58f870` | `MainCustomerSupport` | `0x51c` | `543028` | aucune | élevée |
| 31 | `58f974` | `MainHelp` | `0x51c` | `543028` | aucune | élevée |
| 32 | `58f518` | **littéral** `DLC` (1662bc4, hors `.LANG`) | `0x51a` | `792d90` | fiche **7** `+0x14 == 1` | élevée |
| 33 | `5cc1dc` | — | — | — | emplacement vide | élevée |
| 34 | `58f658` / `5a39c8` | `MainAbout` | `0x51a` si `UI+11e84 == 3`, sinon `0x51c` | `543028` | aucune | élevée |
| 35 | `58f76c` | `MainPrivacyPolicy` | `0x51f` | `543028` | aucune | élevée |
| 36 | `58fb7c` / `5a3ac8` | `MainTermsOfUse` | `0x51f` si `UI+11e84 == 2`, sinon `0x51a` | `543028` | aucune | élevée |
| 37 | `58fa78` | `MessageDisclaimer_CookiesPolicy` | `0x51a` | `543028` | aucune | élevée |

Notes :

- Chaque bras construit la chaîne localisée via `641c3c()` (cache de
  localisation) + `72ea74` (formation de la clé) avant le dessin — même
  schéma que P=0 ([63](63-hud-code.md)).
- La police `0x51a/0x51b/0x51c/0x51f` est un **identifiant interne** de la
  table `UI+1cf8` (entrée à `+8×id`) ; aucune correspondance avec un fichier
  du cache local n'est établie (§12).
- `543028(s0=1.0, UI, police, 0, texte, X, Y, L, 3, 255)` transmet **la
  largeur `L` de la fiche** comme limite ; `53f500` n'ajuste l'échelle que si
  le facteur d'échelle vaut 0 (ici 1.0, donc pas de réduction
  automatique) — `20-text.log`.
- `5e0050(UI, police, 0, texte, X, Y, 3, 255)` : même rendu, ombre via
  `791230`, texte via `792da0`.
- Les variables `coefficient UI+11e84` (code de mise en page/langue) et
  `UI+11fe8` (police spéciale) viennent des constantes globales, pas de
  P=12.

## 7. Textes — mode debug (table `165a260`)

Réservé à `UI+1200f != 0`. Chaînes **internes** (aucune clé `.LANG`) ;
police `0x51a` ou `0x51c` selon le bras, `792d90`/`5e0050`/`543028`/`53f500`.
Confiance élevée sur les cibles, moyenne sur l'usage (console QA).

| `i` | bras | contenu affiché | remarque |
|---|---|---|---|
| 27 | `5622b0` | `Reset Seshat profile` | `53f500` |
| 28 | `5cc1dc` | — | vide |
| 29 | `596a78` | `MainLevelUp` | clé `.LANG` réutilisée |
| 30 | `5cc1dc` | — | vide |
| 31 | `59645c` | `MainSkipTut` | clé `.LANG` |
| 32 | `5969ac` | `MainUnlockFull` | clé `.LANG` |
| 33 | `596528` | `Quest Cheat` | `5e0050` police `0x51a` |
| 34 | `5968b8` | `REGION: ` / `REGION Device: ` | `642c54`, `8228a8`, `6569cc` |
| 35 | `596b44` | `Fake invite: ` + `UI+0x208` | `4803c8` |
| 36 | `596bac` | `DEBUG CONSOLE` | `5e0050` police `0x51c` |
| 37 | `5cc1dc` | — | vide |
| 38 | `596f30` | `Quest Cheat x%d` | `739bf0`, `45a578`, `792d90` |
| 39 | `596f0c` | `Get Coins\nand Acorns` | `792d90` |
| 40 | `596430` | `Jackpot Off` / `JP: Coins` / `JP: Acorns` / `JP: Animal` | lit `UI+a39`, `UI+a3a` |
| 41 | `596988` | `Set 13th Birthday` | `792d90` |
| 42 | `5965ac` | `Disable Interstitials` / `Enable Interstitials` | lit `UI+a3c` |
| 43 | `596134` | `No\nHome Tree` / `Home Tree:\n%i / %i` | lit `UI+370`, `+0x31c` |
| 44 | `596bd4` | `Skip\nLevel %i` / `Max Level\nHome Tree` | seuil `0x19` (25) |
| 45 | `596c10` | `Next Loading Screen Hint: %d` | `53f500` |
| 46 | `597234` | `+ 24 hours` | `792d90` |
| 47 | `597210` | `+ 1 Hour` | `792d90` |
| 48 | `595e2c` | `Debug` | `792d90` |
| 49 | `5965d8` | `Game Speed x%d` | `5e0050` |
| 50 | `597258` | `Snow Pile x%d` | `792d90` |
| 51 | `595e50` | `Scrat x%d` | `792d90` |
| 52 | `596550` | texte de version (`64374c`, `7536d8`) | `792d90` |

Qui pose `UI+1200f = 1` n'a pas été trouvé (seules les remises à 0 de
`49e3a4` et `49ea08` sont lues) : activation QA hors périmètre (§12).

## 8. Boutons (fiches 0…13) : callbacks, cibles, sons

Liaisons posées par `5e0850(UI, 0x0c)` (`07-defs.log` lignes 2284+) :
`6563b4(bouton+0xc0, UI, callback, 0)` sur le bouton désigné par
`fiche[0x2e]` dans `UI+11a0[12]`. Confiance élevée sur les liaisons.

| fiche | callback | cible / effet | son | libellé probable |
|---|---|---|---|---|
| 0 | `49ea08` | ferme P=12 (`4bcc38`), texte `Options` (`457c9c`+`7a4cb4`), remet `UI+1200f`/`UI+a29` à 0 | `sfx_ui_close` | — (retour) |
| 1 | — | aucune liaison dans le cas `0x0c` | — | — |
| 2 | `52694c` | si `UI+da8 == 0` : `4c97bc` ouvre **P=17** (0x11), **P=16** (0x10) ou **P=15** (0x0f) selon `81def0()`/`81deb4()` | `sfx_ui_confirm` | 29 `MainSettings` |
| 3 | `51201c` | **P=25** (`497640(UI,0x19,0,1)`, Contact / support) | `sfx_ui_confirm` | 30 `MainCustomerSupport` |
| 4 | `5205fc` | pages web `customer_care_banned_game` / `_banned_social` / `_banned_jailbreak` / `_reset_currencies` (`3b2520`), si réseau (`749c88(1)`) et `UI+12030` | `sfx_ui_select` (échec : `sfx_ui_denied`) | 31 `MainHelp` |
| 5 | `52229c` | consentement (Didomi) : `DAT_19ac428 = 1`, `b5f684`, appel virtuel `+0x88(0x71904)` | `sfx_ui_select` | 27 `MessageDidomigate_Title` |
| 6 | `52177c` | page « account deletion » : URL avec `fed_id=` et `&gdid=` (`6f36cc` sur `DAT_19ac3a8`), si `UI+12033` | `sfx_ui_select` (échec : `sfx_ui_denied`) | 28 `MainAccount_Deletion` |
| 7 | `5335bc` | **P=41** (`497640(UI,0x29,0,1)`), `UI+ed8 = 0` | — | 32 `DLC` |
| 8 | `4caf88` | `ret` (aucun effet) | — | — |
| 9 | `4caf88` | `ret` (aucun effet) | — | — |
| 10 | `5235b0` | ferme P=15/16/17 s'ils sont ouverts puis ouvre **P=34** (`MainCredits`), `523688`, `641ec0`, `7f23b8` | `sfx_ui_confirm` | 34 `MainAbout` |
| 11 | `5210a4` | page web `privacy` (`3b2520`), si réseau et `UI+12031` | `sfx_ui_select` (échec : `sfx_ui_denied`) | 35 `MainPrivacyPolicy` |
| 12 | `5228e8` | page web `terms`, si réseau et `UI+12034` | `sfx_ui_select` | 36 `MainTermsOfUse` |
| 13 | `521410` | page web `cookies`, si réseau et `UI+12032` | `sfx_ui_select` | 37 `MessageDisclaimer_CookiesPolicy` |

Conditions de liaison et de visibilité (confiance élevée, `5e0850` cas 0xc) :

- fiche 5 : liée **et** `4e3c54(UI,0xc,5)` seulement si `UI+b3e != 0` et
  `641c8c()+0x31 == 0` ; sinon `4cbf70(UI,0xc,5)` masque la fiche (même
  condition que le texte 27 — appariement confirmé).
- fiche 7 : liée **et** `4e3c54(UI,0xc,7)` seulement si la préférence QA
  `868e10("unlockDlcQA",0,1)` est vraie et `64437c()+0x1c6 != 0` ; sinon
  `4cbf70`. Le texte 32 `DLC` teste `fiche 7 +0x14 == 1` (appariement
  confirmé).
- fiches **14, 15, 16, 17, 19** : toujours masquées à l'ouverture
  (`4cbf70(UI,0xc,0xe/0x10/0x13/0x11/0x0f)`), donc jamais dessinées.
- `4cbf70`/`4e3c54` n'agissent que si `fiche[0] == 1` (bouton) et
  `fiche[0x12] != 0` ; ils écrivent `fiche[0x14]` et l'état `bouton+0x5c`
  (`15-helpers.log`).
- L'appariement texte ↔ bouton 29/30/31/34/35/36/37 est sémantique (moyen) ;
  ceux de 27/28/32 sont confirmés par les conditions (élevé).

### Zones cliquables

- **Boutons** (type 1) : `55e1c8` crée les boutons de la fiche (position
  `+4/+6`, largeur/hauteur `+0xa/+0xc` ou rectangle de frame via `78baac`),
  `6642c0` centre, `663d7c` applique des marges **5,5** → rectangle
  `[a−2, a+largeur+2] × [b−2, b+hauteur+2]` (i32 à `bouton+8/+0xc/+0x10/+0x14`),
  [63 §« Zones d'entrée »](63-hud-code.md). Aucune extension propre à P=12 n'a
  été lue (les élargissements cités par C19 sont liés à P=0).
- **Textes cliquables** : `5f1340(UI,P)` enregistre, pour chaque fiche de type
  7 dont `fiche[0x1a] != 0`, une zone tactile au rectangle
  `(x + L/2, Y3 + H/2, L, H)` avec le booléen `fiche[0x1c] != 0`, clé
  chaîne `"<P>/<i>"` (`825ac8` : `XP_API_ITOA` + `/`), stockée par `82582c`
  (objets `825ba4`/`825960`, classe `8baae4`) — `15-helpers.log`,
  `16-hitbox.log`. Confiance élevée sur le mécanisme, moyenne sur son
  activation pour P=12 (dépend des données de panneau).
- **États** : état courant dans `bouton+0x5c` (0/1 imposé par `4cbf70` /
  `4e3c54`), états 3/4 (maintien) via `5def8c`→`664c70/664c94`, états 5/6
  (relâchement) via `6649bc` ([63](63-hud-code.md), confiance élevée pour le
  mécanisme, à confirmer pour l'équivalence survol/focus).

## 9. Ouverture, fermeture, transitions, sons

- **Ouverture depuis le HUD** (`49e3a4`, confiance élevée) : gardes
  `UI+3c0`, `UI+a30`, `UI+a24`, `UI+b5a`, `UI+1814[0]`/`UI+17a0[0]` ; ferme
  `0xd, 0x1d, 0x64, 0x6a, 0x13, 0x15, 0x16, 0x17, 0x18, 0x1c, 0x19, 0x1a,
  0x1b, 0x22, 0x52` ; `UI+1200f = 0` ; `4cc270` ; `741af4` ; puis
  `497640(UI,0x0c,0,1)`, `83bf64(0x5000)`, `UI+a29 = 1`, `sfx_ui_open`.
- **Ouverture** (`497640`, cas `0x0c`, confiance élevée) : `UI+8f4 = 2` et
  `UI+8f8 = 0` (fondu, §2), `UI+a48 = 825060()`, `55328c(UI,12)` (restaure les
  fiches), `5e0850(UI,12)` (boutons, liaisons, masquages), panneau empilé en
  `UI+238…UI+240`, `UI+17a0[12] = 1`.
- **Fermeture** (`49ea08` puis `4bcc38(UI,0x0c,0)`) : `sfx_ui_close`,
  `UI+1200f = 0`, `UI+a29 = 0`, `457c9c("Options",7)` + `7a4cb4`, puis
  nettoyage et musique `m_title` (cas `0x0c` de `4bcc38`,
  [30 §3.1](30-interface-1to1.md)).
- **Sons du panneau** : `sfx_ui_open` (ouverture), `sfx_ui_close` (retour),
  `sfx_ui_confirm` (boutons 2, 3, 10), `sfx_ui_select` (4, 5, 6, 11, 12, 13),
  `sfx_ui_denied` (échec réseau des pages web). Aucun son lu dans le corps de
  dessin `562200` (§6–7).
- **Transition** : fondu `UI+8f4 = 2` (facteur `t/DAT_165ba00`), pas de
  glissement (le glissement exige `UI+8f4 == 1`) ; durée non résolue (§12).

## 10. Ressources

- **Polices** (identifiants internes `UI+1cf8`) : `0x51a`, `0x51b`, `0x51c`,
  `0x51f` (§6, §7). Correspondance avec un fichier du cache local :
  **à confirmer** (aucune table ID → fichier lue ; cf. [09](09-fonts.md),
  [30 §8](30-interface-1to1.md)).
- **Sprites / BSPRITE des boutons** : portés par les fiches (`+0x0a` sprite,
  `+0x0c` frame, `+0x0e` animation, `+0x28` variante) et lus par `54313c`
  ([63](63-hud-code.md)) ; valeurs et correspondance fichier : **à confirmer**
  (données de panneau).
- **Textures du corps P=12** : aucune référence d'atlas dans la branche.
- **Chaîne littérale** : `DLC` à `1662bc4` (hors `.LANG`, non traduite).

## 11. Provenance

Sorties brutes hors dépôt (`/home/yatomi/tmp/c23/`) :

| Fichier | Contenu |
|---|---|
| `01-info.log` | base d'image `0x100000`, SHA du binaire |
| `02-table-165a528.txt`, `18-table-debug.txt` | tables candidates et table debug `165a260` |
| `03-entry-slice.txt` | décompilation de `562200`–`562300` et du dispatch `55e9a4` |
| `04-entry-asm.txt`, `05-normal-switch.txt`, `08-arms-asm.txt`, `10-arms2-asm.txt` | listings des aiguillages et des bras de texte |
| `07-defs.log` | `55328c` et `5e0850` (cas `0x0c` : boutons, liaisons, masquages) |
| `09-arms-decomp.txt`, `21-panel-loop.txt` | bras de texte, boucle `55e500` (types, fondu) |
| `11-callbacks.log`, `13-cb-asm.txt`, `14-cb6-asm.txt` | callbacks `49ea08`, `49e3a4`, `52694c`, `52229c`, `51201c`, `5205fc`, `5210a4`, `5228e8`, `5235b0`, `521410`, `52177c`, `5335bc`, `4caf88`, et les fonctions de texte `543028`, `5e0050`, `792d90` |
| `15-helpers.log`, `16-hitbox.log`, `17-frame-asm.txt`, `19-preamble2.txt`, `20-text.log` | `78e550`, `53f910`, `4c97bc`, `4cbf70`, `4e3c54`, `5f1340`, `82582c`, `825ac8`, `646394`, `4db290`, `6563b4`, `53f500`, cadre `55e868`–`55eb60` |
| `18.log` | xréfs des tables `165a2c8`/`165a260`/`165a528` |

Scripts ajoutés (réutilisables) : `tools/ghidra/UiTable.java` (dump d'une
table i32 relative) et `tools/ghidra/Asm.java` (listing brut d'une plage).
Les scripts existants (`Info`, `UiSlice`, `DecompAt`, `DecompXrefs`,
`ListFns`) ont été réutilisés sans modification.

## 12. Inconnues et vérifications à l'exécution

1. **Données de panneau (positions, tailles, clés réelles)** : `UI+1190[12]`
   et `UI+11b0[12]` viennent du cache local ; l'origine fichier de `UI+1198`
   n'est pas tracée. Relever à l'exécution : nombre de fiches, type, `x/y/L/H`,
   clés, `+0x12/+0x14/+0x1a/+0x1c/+0x2e`.
2. **Appariement bouton ↔ libellé** : confirmé pour 27/5, 28/6 (condition),
   32/7 (visibilité) ; sémantique (moyen) pour 29/2, 30/3, 31/4, 34/10,
   35/11, 36/12, 37/13. À vérifier à l'écran.
3. **Fonction des fiches 1, 8, 9** : aucune liaison ; 8 et 9 appellent un
   `ret`. Rôle (sprites décoratifs ou emplacements réservés) à confirmer.
4. **Durée du fondu** : `DAT_165ba00` vaut 0 dans le fichier (variable
   initialisée à l'exécution) ; `825060()` non décompilée. Mesurer la durée.
5. **Valeur `UI+8f4 = 2`** : lue comme fondu (facteur `UI+81c = t/durée`), à
   confirmer par capture.
6. **Zones tactiles de texte** (`fiche[0x1a]`/`+0x1c`) : mécanisme établi,
   activation pour P=12 dépendante des données. Vérifier si les libellés
   sont cliquables indépendamment du bouton sous-jacent.
7. **Correspondance polices `0x51a/0x51b/0x51c/0x51f` → fichier** et
   **sprites des boutons → atlas/BSPRITE** : non établies.
8. **Activation de la console de debug** (`UI+1200f = 1`) : non tracée
   (probablement QA) ; hors périmètre 1:1.
9. **Effets des callbacks réseau** (4, 6, 11, 12, 13) : ouvrent des pages
   web via `3b2520`/`6f36cc` ; comportement hors-ligne (popup
   `MainNoInternetConnection` + `MessageCashConfirmCancel/Yes`) à vérifier.
10. **Panorama des cibles** : P=15/16/17 (bouton 2), P=25 (bouton 3), P=34
    (bouton 10), P=41 (bouton 7) sont hors de ce dossier ; leurs propres
    fiches restent à documenter.
11. **Textes des bras debug** : chaînes internes listées §7 ; leur mise en
    page exacte (`792d90`/`5e0050` avec `UI+b60`) n'a pas été détaillée
    bras par bras (hors cible 1:1).
