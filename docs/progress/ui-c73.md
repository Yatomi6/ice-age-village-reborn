# C73 — Rendus délégués et alias

- **Tâche** : C73, branche `agent/ui-c73`, worktree isolé
  `/home/yatomi/code/perso/ice-age-village-reborn-agents/ui-c73`.
- **Base Git** : `664f3f31bcc41e2c0aa4cc0b82d3306538864be6` (main propre, à jour).
- **Prérequis C35 vérifié sur la base réelle** : `4f6104a`
  (`docs/progress/ui-c35.md`, `research/64-ui-panneaux.md`,
  `docs/validation/README.md`, `docs/design/inventaire-captures.md`,
  `docs/progress/board.md` présents). Aucun écart de dépendance.
- **Périmètre écrit** : ce rapport uniquement. Aucun changement du client, des
  outils, des manifestes, de la CI, de `main.rs`, `PROGRESS.md`, `board.md` ou
  des fiches existantes. Aucune fiche fille n'est nécessaire : les ambiguïtés
  restantes sont décrites ici avec leur scénario de départage.
- **Contrôle d'orchestration** : `git status --short` vide au départ ;
  `./dev agent conflicts --mine` → `0 shared path(s)`.
- **Source locale lue en lecture seule** :
  `/home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so`
  (SHA-256 `4b3b342b8ac7350ce78d8792362a09612e9d563811ea0a4fa003cbbe7f94d037`,
  identique à C21/C72). Aucun fichier propriétaire copié dans Git.

## 1. Méthode et décisions

1. **Pas de session Ghidra** : désassemblage `llvm-objdump` et lecture directe
   des tables d'octets du binaire local (adresse Ghidra = vaddr ELF +
   `0x100000`), recoupés avec [research/64-ui-panneaux.md](../../research/64-ui-panneaux.md)
   et [docs/progress/ui-c72.md](ui-c72.md). Les sorties d'analyse restent hors
   dépôt.
2. Les numéros `P` sont des identifiants d'audit Ghidra ; ils ne sont pas
   assimilés à l'énumération Rust `Panel` (`crates/reborn-app/src/main.rs:1368`).
3. **Distinction appliquée** :
   - **même route** : même code cible et mêmes paramètres de rendu ;
   - **paramètre distinct** : point d'entrée commun mais sous-dispatch sur `P`
     ou sur l'index de fiche `w25` vers des corps différents ;
   - **écran externe** : cible hors FDE UI ou module/écran client distinct ;
   - **implémentation absente** : cible non résolue statiquement (indirection
     virtuelle) ou branche sans contenu.
4. **Aucune capture ni interaction réelle** : aucune référence d'inventaire
   n'est attribuée à ces identifiants (colonne captures `—` dans C21), et
   Waydroid/adb n'est pas opérationnel sur cette machine. Les états
   vide/erreur/annulation/reprise et les comparaisons 1:1 restent
   **non vérifiés**.

## 2. Groupes de délégation relus

| Groupe (entrée C21) | P concernés | Constat de routage | Verdict de groupe |
|---|---|---|---|
| `55ea78` → `6438a8` puis `8182e8` (thunk `7af8e0`) | 92, 106, 107 | **Point d'entrée commun, trois routes distinctes** : `7af8e0` teste `w1=P` et dispatche vers 3 corps différents. P=92 sous-dispatche en plus sur `w25` (6/8). P=106 et P=107 ont chacun leur table de fiches. | **paramètre distinct, pas un alias** |
| `55eb20` → `643050` puis `7d79ac` | 93, 94, 95 | P=93 : route explicite vers `6c2db0` (panneau Community Event). P=94/95 : route indirecte `objet+0x1d8` → slot virtuel `[vtable+0x48]`, cible non localisée statiquement. | **P=93 route propre ; P=94/95 même route indirecte non résolue → inconnu** |
| `55eb40` → `643858` puis `824c48` (thunk `726a20`) | 100, 101 | `726a20` teste `w1=P` : P=100 → `726c70` (panneau VIP) ; P=101 → table de 31 fiches `0x157cb90` vers des corps distincts (VIP/Level-up). | **paramètre distinct, pas un alias** |
| `55ec48` (P=96) | 96 | Table de 10 fiches `0x1559898` ; seule `w25=1` atteint `55ec68` → `645278` puis `803490`. | **rendu délégué unique ; rôle inconnu** |
| Corps dans la FDE | 102 | Table `0x155a394` (8 fiches, `w25=2…9`) ; 5 variantes non vides, 3 renvoient à l'épilogue. | **multi-variantes, pas un alias** |
| Corps dans la FDE | 110 | Table `0x155a584` (32 fiches, `w25=2…33`) ; 19 variantes non vides, 13 renvoient à l'épilogue. | **multi-variantes, pas un alias** |

### Détail du groupe 92 / 106 / 107

- `7af8e0` (`P=92` = `0x5c`) : si `w25=6`, appelle `7b9a2c` qui affiche
  `MainButtonPrevious` (police `0x51c`) ; si `w25=8`, appelle `7b9b68` qui
  teste `[module+0xf0] == 4` puis affiche `MainButtonFinish`, sinon
  `Network_WorldMap_Next`. Tout autre `w25` retourne sans rien afficher.
  **Deux paramètres distincts dans le même panneau.**
- `P=106` (`0x6a`) → `7af954` : cas particuliers `w25` 8/11/14 puis table
  `0x158078c` (66 entrées, `w25=0x1e…0x5f`) vers de nombreux rendus
  (ex. `MainWait_Button`, `Lottery_LotteryWheel_Desc`,
  `MainLiveOpsNoEventTitle`, `MessageServerErrorTimestamp_Title`,
  `MessageDailyChallenge_Play`, `MainLiveOps_Holiday_Remaining`,
  `MainRushAll`). **Panneau multi-écrans, pas un alias de P=92.**
- `P=107` (`0x6b`) → `7afcb0` : table `0x1580894` (11 entrées, `w25=1…11`),
  7 cibles non vides (`7b7fb8`, `7b822c`, `7b8ce4`, `7b9270`, `7b93c4`,
  `7b95e0`, et via `7afdb0` les boutons 6/8 partagés avec P=92). **Rendus
  distincts, avec réutilisation partielle des boutons de P=92.**

### Détail du groupe 93 / 94 / 95

- `P=93` (`0x5d`) : `7d79ac` branche explicitement vers `6c2db0`. Les chaînes
  référencées sont `MainCommunityEvent_InfoTitle`,
  `MainCommunityEvent_PersonalProgressTitle`,
  `MainCommunityEvent_CommunityProgressTitle`,
  `MainCommunityEventsYourProgress` (police `0x520`). **Écran/rendu Community
  Event présent dans le binaire.**
- `P=94` (`0x5e`) et `P=95` (`0x5f`) : `7d79ac` charge `x0 = [objet+0x1d8]`
  puis appelle le slot virtuel `[vtable+0x48]` en conservant `w1=P`,
  `w2=w25`, `w3…w6`. La cible n'est **pas résolue statiquement** (pas de
  construction de vtable visible dans le constructeur `6c59d8` pour ce
  membre). **Implémentation non localisée : inconnu, ne pas fusionner 94 et
  95 sans observation.**

### Détail du groupe 100 / 101

- `P=100` (`0x64`) → `726c70` : panneau VIP, chaînes `VIP_CurrentLevel`,
  `VIP_HighestLevel`, `VIP_BuyAcornsIncreaseLevel`,
  `VIP_VIPClubAvailableAt`. Lien avec l'existant
  [crates/reborn-app/src/ui_vip.rs](../../crates/reborn-app/src/ui_vip.rs)
  (C6, [docs/progress/vip-evenements.md](vip-evenements.md)).
- `P=101` (`0x65`) → `726a64` : table `0x157cb90` (31 entrées, `w25=0x12…0x30`)
  vers des rendus distincts (`VIP_YouHaveAchieved`, `VIP_NewBenefits`,
  `VIP_ToViewRewards`, `MessageLevelUp_Share`, `MainContinue`, et corps sans
  chaîne fixe). **Sous-écran/élément VIP distinct de P=100.**

### Détail de P=96, P=102, P=110

- `P=96` → `703490` : dessine **un seul texte** (police `0x51a`, taille 20)
  dont la chaîne est lue dans le membre `[objet+0x18]` du module `645278`,
  et non dans une clé immédiate du panneau. Aucun appelant direct avec
  immédiat `P=96` trouvé parmi les 139 sites d'appel de `497640`. **Rôle
  exact inconnu.**
- `P=102` → table `0x155a394` : `w25=2` (sans chaîne fixe, appelle
  `545494`/`71ae7c`), `w25=3` (sans chaîne, `68e550`/`71ae0c`), `w25=5`
  `MessagePutAway`, `w25=7` `MessagePlace`, `w25=9` `MainOKLabel` ;
  `w25=4,6,8` → épilogue. **Variantes d'action d'objet/confirmation
  distinctes.**
- `P=110` → table `0x155a584` : variantes non vides dont `w25=2`
  (`MainMiscLoading`), `w25=12/16/20` (`MainContinue`), `w25=14`
  (`ANIMAL_LEVEL_Congrats_XP`), `w25=18` (`MessageLevelUp_Share`), `w25=25`
  (`\[29]%s`), `w25=28` (`MessageBuyExpansionTitle`), `w25=33`
  (`MessageBuyExpansion1`) ; d'autres variantes n'ont pas de chaîne fixe.
  **Panneau/multi-popups, pas une route unique.**

## 3. Cas de recette obligatoires par identifiant

Colonnes communes : chemin d'accès (adresse/entrée), état initial, action,
résultat attendu, observé, source, confiance, verdict, test reproductible.
Les captures de l'inventaire sont `—` pour tous : aucune comparaison visuelle
n'est possible sans capture originale dédiée.

| P | Chemin d'accès / variante | État initial | Action | Résultat attendu | Observé (statique) | Source | Confiance | Verdict | Test reproductible |
|---|---|---|---|---|---|---|---|---|---|
| 92 | `55ea78` → `7af8e0` ; `w25=6` (`7b9a2c`) | panneau ouvert | rendre le bouton précédent | bouton texte localisé | `MainButtonPrevious`, police `0x51c` | `7b9a2c` | élevée (statique) | **vérifié (rendu délégué)** | `llvm-objdump -d --start-address=0x7b9a2c --stop-address=0x7b9b68 …` |
| 92 | idem ; `w25=8` (`7b9b68`) | panneau ouvert | rendre le bouton suivant/fin | fin ou suivant selon état | `MainButtonFinish` si `[module+0xf0]==4`, sinon `Network_WorldMap_Next` | `7b9b68` | élevée (statique) | **vérifié (paramètre distinct)** | idem `7b9b68` ; lire `[0x5438a8+0xf0]` |
| 92 | idem ; `w25∉{6,8}` | panneau ouvert | rendre | aucun dessin ou repli | retour sans dessin | `7af8e0:7af910–7af92c` | élevée | **sans objet / vide** | idem |
| 93 | `55eb20` → `7d79ac` → `6c2db0` | panneau ouvert | rendre Community Event | titres de progression | `MainCommunityEvent_InfoTitle`, `…PersonalProgressTitle`, `…CommunityProgressTitle`, `MainCommunityEventsYourProgress` | `6c2db0` | élevée (statique) | **vérifié (route explicite)** | `llvm-objdump -d --start-address=0x6c2db0 --stop-address=0x6c31e0 …` |
| 94 | `55eb20` → `7d79ac` → slot virtuel `[objet+0x1d8][+0x48]` | panneau ouvert | rendre | rendu propre | cible virtuelle non résolue statiquement | `7d79ac:6d79cc–6d79f0` | basse | **inconnu / bloqué (indirection)** | `llvm-objdump -d --start-address=0x6d79ac --stop-address=0x6d79f4 …` ; capture dynamique |
| 95 | même slot virtuel que 94, `w1=0x5f` | panneau ouvert | rendre | rendu propre | idem, non résolu | idem | basse | **inconnu / bloqué (indirection)** | idem + trace de l'objet `ui+0x1d8` |
| 96 | `55ec48` ; table `0x1559898`, seule `w25=1` | panneau ouvert | rendre le texte du module | texte localisé | `703490` dessine `[objet+0x18]`, police `0x51a` | `703490` | moyenne (mécanisme) / basse (rôle) | **partiel / rôle inconnu** | `llvm-objdump -d --start-address=0x703490 --stop-address=0x703510 …` |
| 100 | `55eb40` → `726a20` → `726c70` | panneau ouvert | rendre le panneau VIP | niveaux et progression VIP | `VIP_CurrentLevel`, `VIP_HighestLevel`, `VIP_BuyAcornsIncreaseLevel`, `VIP_VIPClubAvailableAt` | `726c70` | élevée (statique) | **vérifié (écran VIP)** | `llvm-objdump -d --start-address=0x726c70 --stop-address=0x726f20 …` |
| 101 | `55eb40` → `726a20` → `726a64` | panneau ouvert | rendre selon `w25` | variantes VIP/level-up | table 31 entrées ; `VIP_YouHaveAchieved`, `VIP_NewBenefits`, `VIP_ToViewRewards`, `MessageLevelUp_Share`, `MainContinue` | `726a64`, table `0x157cb90` | moyenne (multi-variantes) | **partiel / multi-variantes** | script table + `llvm-objdump` sur `72d114/72d384/72d4e4/72d644/72d7c0` |
| 102 | `55fb30` ; table `0x155a394` | panneau ouvert | rendre selon `w25` | actions d'objet / OK | `w25=5` `MessagePutAway` ; `w25=7` `MessagePlace` ; `w25=9` `MainOKLabel` ; `w25=2/3` sans chaîne | `45fb50`/`46ae04`/`46acd0`/`46aea0`/`46afdc` | moyenne | **partiel / multi-variantes** | `llvm-objdump -d --start-address=0x45fb30 --stop-address=0x45fbd0 …` + table |
| 106 | `55ea78` → `7af8e0` → `7af954` | panneau ouvert | rendre selon `w25` | multi-écrans | table 66 entrées + cas 8/11/14 ; chaînes LiveOps/Lottery/erreurs/wait | `7af954`, table `0x158078c` | moyenne | **partiel / multi-écrans** | script table + `llvm-objdump` sur `7b529c`, `7b568c`, `7b6748`, `7b2e64`, etc. |
| 107 | `55ea78` → `7af8e0` → `7afcb0` | panneau ouvert | rendre selon `w25` | plusieurs rendus | table 11 entrées ; 7 cibles non vides ; boutons 6/8 partagés avec P=92 | `7afcb0`, table `0x1580894` | moyenne | **partiel / multi-écrans** | script table + `llvm-objdump` sur `7afcb0` |
| 110 | `56326c` ; table `0x155a584` | panneau ouvert | rendre selon `w25` | multi-popups | `w25=2` `MainMiscLoading` ; `14` `ANIMAL_LEVEL_Congrats_XP` ; `18` `MessageLevelUp_Share` ; `20/16/12` `MainContinue` ; `25` `\[29]%s` ; `28` `MessageBuyExpansionTitle` ; `33` `MessageBuyExpansion1` | `46326c` + 19 cibles | moyenne | **partiel / multi-popups** | table + `llvm-objdump` ciblé |

### Cas de retour, états et relances (par identifiant)

Tous les cas interactifs ci-dessous sont **non vérifiés** : le matériel
disponible ne permet ni lancement Waydroid/adb ni capture originale dédiée.
Le codage statique ne prouve ni l'affichage réel ni la pile de fenêtres.

| Cas | 92 | 93 | 94/95 | 96 | 100 | 101 | 102 | 106 | 107 | 110 | Preuve / scénario de départage |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Nominal (ouverture) | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | ouvrir via le site d'appel immédiat (`397640`), capturer avant/après sur profil isolé |
| Vide / aucune donnée | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | profil neuf sans tables/état ; vérifier absence de clé brute |
| Indisponible | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | couper réseau/cache en local et capturer le repli |
| Erreur | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | provoquer une erreur de chargement de table puis observer |
| Annulation / retour | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | bouton retour ou X ; vérifier HUD et pile restaurés |
| Reprise / interruption | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | non vérifié | suspendre/reprendre ; vérifier absence de double activation |
| Cas de retour statique | retour à l'épilogue `5cc1dc` | retour à l'épilogue | `ret` du slot virtuel | retour à l'épilogue | retour à l'épilogue | retour à l'épilogue | retour à l'épilogue | retour à l'épilogue | retour à l'épilogue | retour à l'épilogue | lecture du `ret`/`b 4cc1dc` de chaque branche |

**Ambiguïtés ouvertes et scénarios de départage** :

1. **P=94 vs P=95** : même slot virtuel sur `[objet+0x1d8]`. Départager par
   un point d'arrêt sur `[objet+0x1d8]` au moment de l'ouverture (ou trace
   `P=94` et `P=95` successifs) et relever la cible réelle du slot `+0x48` ;
   ne pas conclure à l'identité sans cette observation.
2. **P=92 `w25=8`** : `MainButtonFinish` ou `Network_WorldMap_Next` selon
   `[module+0xf0] == 4`. Départager avec deux sauvegardes synthétiques
   (valeur 4 / autre) et capturer le libellé.
3. **P=96** : la chaîne provient de `[objet+0x18]` du module `645278`.
   Départager en écrivant une chaîne connue dans ce module puis en ouvrant
   P=96 sur profil synthétique, ou en traçant l'appelant dynamique de
   `497640` avec `w1=0x60`.
4. **P=101 / P=106 / P=110** : plusieurs variantes `w25` sans capture
   originale ; départager variante par variante (`w25` forcé ou état de jeu
   correspondant) avant tout verdict 1:1.

## 4. Commandes réellement lancées et preuves

```bash
# Base et orchestration
git status --short && git rev-parse HEAD
./dev agent conflicts --mine          # -> 0 shared path(s)
sha256sum /home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so
# -> 4b3b342b8ac7350ce78d8792362a09612e9d563811ea0a4fa003cbbe7f94d037

# Liens et vérification locale
python3 tools/infra/links.py          # -> rc=0
./dev agent check                     # -> rc=0 (143 tests Python OK, build/Clippy OK)

# Table de dispatch principale (adresse Ghidra -> ELF = -0x100000)
python3 - <<'PY'
import struct
d=open('/home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so','rb').read()
def i(g): return struct.unpack_from('<i',d,g-0x100000)[0]
T=0x1659640
for P in (92,93,94,95,96,100,101,102,106,107,110):
    print(P, hex(T+i(T+4*P)))
PY
# -> 92 0x55ea78 ; 93/94/95 0x55eb20 ; 96 0x55ec48 ;
#    100/101 0x55eb40 ; 102 0x55fb30 ; 106/107 0x55ea78 ;
#    110 0x56326c

# Désassemblage des branches et sous-dispatches
llvm-objdump -d --start-address=0x45ea40 --stop-address=0x45ec80 \
  /home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so   # 55ea78/55eb20/55eb40/55ec48
llvm-objdump -d --start-address=0x7af8e0 --stop-address=0x7af9c0 \
  /home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so   # 92/106/107
llvm-objdump -d --start-address=0x6d79ac --stop-address=0x6d79f4 \
  /home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so   # 93/94/95
llvm-objdump -d --start-address=0x726a20 --stop-address=0x726c90 \
  /home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so   # 100/101
llvm-objdump -d --start-address=0x703490 --stop-address=0x703510 \
  /home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so   # 96
llvm-objdump -d --start-address=0x45fb30 --stop-address=0x45fbd0 \
  /home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so   # 102
llvm-objdump -d --start-address=0x46326c --stop-address=0x463300 \
  /home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so   # 110

# Tables de sous-dispatch (offsets relatives)
python3 - <<'PY'
import struct
d=open('/home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so','rb').read()
def i(g): return struct.unpack_from('<i',d,g)[0]
for name,base,n in [
    ('P106',0x158078c,66), ('P107',0x1580894,11),
    ('P101',0x157cb90,31), ('P93',0x1579ecc,7),
    ('P102',0x155a394,8), ('P110',0x155a584,32)]:
    e=[base+i(base+4*k) for k in range(n)]
    print(name, [hex(x) for x in e])
PY

# Appelants directs de l'ouvreur 497640 (BL ciblé, immédiat w1)
#    P=92 0x7b1d0c, P=93 0x6d7090, P=94 0x6dc56c,
#    P=100 0x3e10bc, P=101 0x427f5c, P=102 0x430e28,
#    P=107 0x430e9c, P=110 0x6f6d84.
#    Aucun immédiat pour P=95, 96, 106 dans les 139 sites.
```

Aucun test graphique du client n'a été lancé : pas de changement client et
pas de scénario d'écran exploitable sans capture/émulateur.

## 5. Échecs, limites et prochaine vérification

- **Aucun blocage de prérequis** : C35 est intégrée sur la base.
- **Limite d'indirection** : P=94 et P=95 ne sont pas résolus statiquement
  (appel virtuel `[objet+0x1d8][+0x48]`). Leur rôle reste **inconnu**.
- **Limite de rôle** : P=96 est un rendu de texte délégué générique alimenté
  par l'état du module `645278` ; aucun appelant direct immédiat n'a été
  trouvé. P=102 et P=110 sont des tables multi-variantes dans la FDE.
- **Absence de références** : colonne captures `—` dans C21 ; aucune
  comparaison pixel, géométrie, police, contraste, zone tactile ou transition
  n'est possible pour ces identifiants. Les verdicts « vérifié » portent
  uniquement sur le routage statique.
- **Corrections documentaires** : `research/64-ui-panneaux.md` indique pour
  P=110 « bras 1 » ; la table réelle `0x155a584` comporte 32 entrées
  (19 cibles non vides). Pour P=96, seule `w25=1` dessine ; les autres
  pointent l'épilogue. `research/` n'est pas modifié (hors périmètre).
- **Prochaine vérification** : sur un profil synthétique isolé, capturer les
  ouvertures de P=92, 93, 94, 95, 96, 100, 101, 102, 106, 107 et 110 aux
  résolutions 1280×720 et 938×522 (et un format large), puis rejouer les cas
  de retour et les scénarios de départage ci-dessus. Pour P=94/95, relever la
  cible du slot virtuel avant toute intégration.
