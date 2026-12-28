# C72 — Panneaux de rôle incertain

- **Tâche** : C72, branche `agent/ui-c72`.
- **Base Git** : `98595ed07a4a676e83a04abd0b7695a352469e32` (main propre, à jour).
- **Prérequis C35 vérifié sur la base réelle** : `docs/progress/ui-c35.md`,
  `research/64-ui-panneaux.md`, `docs/validation/README.md`,
  `docs/design/inventaire-captures.md`, `docs/progress/board.md` et commits
  `6557781` / `4f6104a` présents. Aucun écart de dépendance.
- **Périmètre écrit** : ce rapport et les fiches filles
  `docs/progress/tasks/ui/suites/C72-01.md` à `C72-06.md`. Aucun changement du
  client, des outils, des manifestes, de la CI, de `main.rs`, `PROGRESS.md`,
  `board.md` ou des fiches existantes.
- **Contrôle d’orchestration** : `git status --short` vide au départ ;
  `./dev agent conflicts --mine` → `0 shared path(s)` ; branche
  `agent/ui-c72` dans le worktree attribué.
- **Sources locales lues en lecture seule** : binaire
  `/home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so`
  (SHA-256 `4b3b342b8ac7350ce78d8792362a09612e9d563811ea0a4fa003cbbe7f94d037`,
  identique à C21), bloc UI `19` de
  `/home/yatomi/apks/iav_assets/assets/19` et traductions
  `~/iav-cache/lang/22.pak_000.bin`. Aucun fichier propriétaire copié dans Git.

## 1. Méthode et décisions

1. **Pas de session Ghidra** (contrainte de la fiche) : les faits statiques ont
   été relus par désassemblage `llvm-objdump` et lecture directe des tables
   d’octets (`vaddr ELF = adresse Ghidra − 0x100000`), puis recoupés avec
   `research/64-ui-panneaux.md`, `research/71-panneau-p13.md`,
   `research/73-panneau-p30.md` et les sorties C21 hors dépôt
   (`/home/yatomi/tmp/c21/panelmap2.txt`). Les sorties d’analyse restent hors
   dépôt.
2. **Corrections à C21 relevées pendant l’audit** (confiance élevée, relues
   dans le binaire) :
   - **P=29** : la table de sous-dispatch réelle est **`0x1659f0c`**
     (`adrp/add` à `561a20`–`561a24`), pas `0x165a80c`. C21 avait attribué
     par erreur la table voisine. La plage est `w25 = 0x29…0x45` (29 entrées).
   - **P=3, P=5, P=8, P=11, P=35, P=36, P=80, P=104** : le compteur « bras »
     de C21 s’arrêtait au premier `i32` pointant l’épilogue et sous-estimait
     les variantes. Les tables et plages réelles sont données ci-dessous.
   - **P=11** possède **trois** tables : `0x165a418` (15 entrées,
     `w25=0x2f…0x3d`), `0x165a3b4` (25 entrées, `w25=1…25`) et `0x165a974`
     (22 entrées, `w25=0x45…0x5a`), pas une seule table de 10 bras.
   - Le nombre d’éléments du panneau vient du **bloc P du asset 19**
     (même extraction que `research/71` §3) : P=3 33 fiches, P=5 5, P=8 23,
     P=11 74, P=29 70, P=35 37, P=36 6, P=80 74, P=104 11, P=111 16.
     `w25` est l’**index de fiche** dans la table de mise en page, pas un
     numéro de panneau.
3. **Ne pas confondre numéros P et énumération Rust `Panel`** (`main.rs:1368`).
   Aucune correspondance n’est créée par cette fiche : les rôles restent des
   constats statiques à brancher plus tard par les lots d’implémentation.
4. **Aucune capture ni interaction réelle** n’a été produite : Waydroid/adb
   est indisponible sur cette machine (constat C18/C35) et aucune référence
   d’inventaire n’est attribuée à ces dix identifiants (colonne captures `—`).
   Les états vide/erreur/annulation/reprise et les comparaisons 1:1 en pixels
   restent donc **non vérifiés** et sont listés comme tels.

## 2. Synthèse des dix identifiants

| P | Entrée | Table(s) / variantes relues | Rôle observé | Preuve principale | Confiance | Verdict | Suite |
|---|---|---|---|---|---|---|---|
| 3 | `561e2c` | `0x165a804`, `w25=4…31`, 13 cibles non vides | Petit panneau générique (textes/boutons, proche confirmation/notation) | Aucune clé fixe ; appels `53f500`/`53f6d8`/`6f4280`/`78e550` ; aucun appel direct `497640(…,3,…)` | basse | **inconnu** | vérification dynamique |
| 5 | `5611d8` | `0x165a790`, `w25=1…10`, 4 cibles | Alerte anti-triche iOS (message + bouton CUSTOMER CARE) | `IOS_AntiCheat_CustomerCare` (bras `w25=4`) ; 6 appelants proches des clés `IOS_AntiCheat_*_MSG` | moyenne | **partiel / rôle probable** | capture dynamique |
| 8 | `561d64` | `0x165a874`, `w25=7…11`, 3 cibles | Widget/petit panneau dynamique sans texte fixe | Module `78b758`/`856774`/`85678c`/`856854`, `ui+0x4a0`, aucune chaîne | basse | **inconnu** | capture dynamique |
| 11 | `563060` | `0x165a418` (15), `0x165a3b4` (25), `0x165a974` (22) | **Panneau de montée de niveau et déblocages** | `MessageLevelUpUnlock`, `MessageLevel_%i`, `MessageLevel_Generic_%i`, `MessageLevel_Number`, `MessageLevelUp_Share`, `MainContinue`, `VIP_Title_VIP`, `VIP_VIPProgress`, `MessageHUD_Tools_*` ; appelant `527214` (commande de warp de niveau) | élevée (statique) | **vérifié (rôle)** | fiche fille [C72-01](tasks/ui/suites/C72-01.md) |
| 29 | `5619fc` | `0x1659f0c` (corrigée), `w25=0x29…0x45`, 29 entrées | **Boutique en ligne / achat de monnaie réelle**, ouverte depuis P=30 | `IOS_IAPL_RealMoney`, `Ad_Free_Acorns_IAP`, `MainGet_Acorns_Italy`, `MessageCome_Later`, `GameTimeLeft` ; appelants `4ce654`/`4ce6a8` depuis `4ce0c4` avec cue `online_store` | élevée | **vérifié (rôle)** | fiche fille [C72-02](tasks/ui/suites/C72-02.md) |
| 35 | `55ff0c` | `0x165a19c`, `w25=2…34`, 17 cibles | **Réglages des notifications push iOS** (16 interrupteurs) | `IOS_notificationReward/Adoption/Inactivity/Collect/Sick`, `IOS_TimedEventsTitle`, `IOS_Notification_Playerproject_Menu_Caption`, `MainHelp_Networking_HyraxTree_Title`, `MainOnLabel/MainOffLabel` | élevée | **vérifié (rôle)** | fiche fille [C72-03](tasks/ui/suites/C72-03.md) |
| 36 | `561074` | dispatch `w25=3/5` puis `0x1659e58` (11 entrées, index `ui+0x9dc`) | **Popup d’état de transaction IAP** | `MessageIAP_Popup_Loading/Waiting/Failed/Cancelled/Buying/Complete`, `MainNoInternetConnection`, `IOS_IAPL_WaitMessage1..3` ; 4 appelants dans le flux d’achat | élevée | **vérifié (rôle)** | fiche fille [C72-04](tasks/ui/suites/C72-04.md) |
| 80 | `5637a4` | `0x165a080`, `w25=2…72`, 34 cibles | **Réglages de partage Open Graph** (17 catégories + On/Off) | `OpenGraph_OpenGraph_Private/Lottery/Animal/Family/Achievement/Baby/Level/LikeVillage/FindScrat/HyraxTree/KFSHighScore/LiveOpsEvent/LostBaby/HyraxUpgrade/PlayerProject/DailyBonus/Title`, `MainOnLabel/MainOffLabel` | élevée | **vérifié (rôle)** | fiche fille [C72-05](tasks/ui/suites/C72-05.md) |
| 104 | `564adc` | `0x1659810`, `w25=1…10`, 5 cibles | Petit popup de texte/confirmation générique (connexion Facebook/Cloud, notation) | `Android_ConnectToFacebook_ANMP`, `Cloud_ProblemConnectingFacebook`, `MessageConnect`, `IOS_RateGame_Rate_Cancel` ; aucun appelant direct | moyenne sur le contenu, basse sur un rôle unique | **inconnu / partiel** | vérification dynamique |
| 111 | `55ecbc` | `w25=2` et `w25=4` seulement | **Panneau Avatar / déblocage d’avatars** | Clé `ANIMAL_LEVEL_AvatarMenu` (« Raise your village score to get new avatars! ») au bras `w25=4` ; appelant `4e6820` | moyenne (clé forte, parcours à confirmer) | **vérifié (rôle probable)** | fiche fille [C72-06](tasks/ui/suites/C72-06.md) |

## 3. Cas de recette par identifiant

Colonnes communes : chemin d’accès (adresse/entrée), état initial, action,
résultat attendu, observé, source, confiance, verdict, test reproductible.
Les numéros de capture de l’inventaire sont `—` pour les dix cas : aucune
comparaison visuelle n’est possible sans capture originale dédiée.

### P=3 — petit panneau générique (33 fiches, 13 cibles)

| Chemin | État initial | Action | Attendu | Observé | Source | Confiance | Verdict | Test reproductible |
|---|---|---|---|---|---|---|---|---|
| `561e2c` ; table `165a804` ; `w25=4…31` | panneau ouvert par un chemin non résolu | lecture des bras | identifier une destination et un rôle | 33 fiches asset 19 ; bras `w25=4,5,8,9,10,16,21,23,24,27,28,29,31` ; aucun appel direct `497640(…,3,…)` avec immédiat ; aucune clé fixe ; appels texte/bouton génériques | désassemblage entrée + table ; asset 19 bloc P=3 | basse | **inconnu** | `llvm-objdump -d --start-address=0x461e2c --stop-address=0x461e4c libiceage.so` + lecture `0x155a804` |
| États vide/erreur/annulation/reprise | — | — | comportement dédié | non observable sans session graphique | aucune référence/état | — | **non vérifié** | capture Waydroid ou test client après branchement |

Hypothèse à tester : petit popup de confirmation/notation (textes dynamiques
`IOS_RateGame_*` atteignables par des bras partagés, `MessageSocialCurrency_*`
dans le même voisinage de code). **Test discriminant** : point d’arrêt sur
`497640(ui, 3, 0, 1)` ou capture de l’écran de notation ; si le panneau 3
s’affiche à ce moment, l’hypothèse devient élevée. **Prochaine vérification** :
trace dynamique sur l’émulateur ou xrefs des appels indirects de `497640`
(argument `w1` non immédiat).

### P=5 — alerte anti-triche iOS

| Chemin | État initial | Action | Attendu | Observé | Source | Confiance | Verdict | Test reproductible |
|---|---|---|---|---|---|---|---|---|
| `5611d8` ; table `165a790` ; `w25=1…10` | ouverture par 6 appelants (`66b958`, `66d164`, …) | lecture des bras et du contexte appelant | message + action de contact | 5 fiches asset 19 (3 sprites, 2 textes) ; bras non vides `w25=1,4,5,10` ; clé `IOS_AntiCheat_CustomerCare` au bras 4 ; appelants voisins de `IOS_AntiCheat_Jailbroken_MSG`, `IOS_AntiCheat_BannedGame_MSG`, `IOS_AntiCheat_BannedSocial_MSG` | table + asset 19 ; fenêtres `66b958`/`66d164` | moyenne | **partiel / rôle probable** | même lecture table + `0x155a790` ; recherche des immédiats `5` dans les appelants `497640` |
| États indisponible/erreur/annulation | alerte affichée | fermer / contacter | retour au jeu ou ouverture support | non vérifié (pas d’appareil) | aucune capture | — | **non vérifié** | capture de l’alerte après simulation d’un drapeau anti-triche |

**Test discriminant** : forcer un des messages `IOS_AntiCheat_*_MSG` (ou le
drapeau associé) et vérifier que le panneau 5 affiche le texte + le bouton
`CUSTOMER CARE`. **Prochaine vérification** : capture et comparaison de la
boîte de dialogue sur profil synthétique ; confirmer que les 6 appelants
ouvrent bien le même panneau (certains passent `w1=5` directement).

### P=8 — widget/petit panneau sans texte fixe

| Chemin | État initial | Action | Attendu | Observé | Source | Confiance | Verdict | Test reproductible |
|---|---|---|---|---|---|---|---|---|
| `561d64` ; table `165a874` ; `w25=7…11` | ouverture par `6c9300` (flux écran de jeu) | lecture des bras | identifier le widget | 23 fiches asset 19 (10 sprites, 13 textes) ; cibles `w25=7/9` (même bras `561d84`), `10` (`569cb4`), `11` (`569a10`) ; appels `6ce2e4`, `78b758`, `79523c`, `856774/78c/854` ; aucune chaîne | désassemblage + asset 19 | basse | **inconnu** | `llvm-objdump` sur `461d64`/`461d84` ; lecture `0x165a874` |
| États dynamiques | — | — | — | non observés | aucune capture | — | **non vérifié** | capture avec `id=8` forcé, puis comparaison texture/position |

**Test discriminant** : capturer l’écran au moment où `497640(ui,8,1,1)` est
appelé (appelant `6c9300`) et relever le sprite/text affiché ; le bras
`561d84` lit `ui+0x4a0` et ajoute un décalage au texte, ce qui oriente vers un
indicateur de progression/valeur plutôt qu’un popup autonome. **Prochaine
vérification** : point d’arrêt sur `78b758`/`856774` et capture de la zone.

### P=11 — panneau de montée de niveau et déblocages

| Chemin | État initial | Action | Attendu | Observé | Source | Confiance | Verdict | Test reproductible |
|---|---|---|---|---|---|---|---|---|
| `563060` ; tables `165a418`, `165a3b4`, `165a974` | niveau courant / niveau suivant | afficher après montée de niveau (ou commande de warp `527214`) | écran de félicitations/déblocages avec partage et continuer | 74 fiches asset 19 ; clés `MessageLevelUpUnlock`, `MessageLevel_%i`, `MessageLevel_Generic_%i`, `MessageLevel_Number`, `MessageLevelUp_Share`, `MainContinue`, `VIP_Title_VIP`, `VIP_VIPProgress`, `MessageHUD_Tools_Shop/Collection/Breeding` ; appelant `527214` ouvre `497640(ui,11,0,1)` après `Warping to level` | tableau dispatch + trois tables + appelant | élevée (statique) / moyenne (parcours) | **vérifié (rôle)** | `llvm-objdump` sur `463060`, `465c88`, `465ccc` ; lecture des tables ; grep `497640` → immédiat `0xb` |
| États vide/erreur/annulation | niveau 1 sans déblocage | continuer/partager | retour HUD ou partage | non vérifié | aucune capture | — | **non vérifié** | capture après level-up synthétique ; test des boutons Continuer/Partager |

Suite : [C72-01](tasks/ui/suites/C72-01.md).

### P=29 — boutique en ligne (depuis Collections)

| Chemin | État initial | Action | Attendu | Observé | Source | Confiance | Verdict | Test réproductible |
|---|---|---|---|---|---|---|---|---|
| `5619fc` ; table **`1659f0c`** ; `w25=0x29…0x45` | bouton 18 ou 22 de P=30 ; `457600()+0x294 = 0` ou `1` ; cue `online_store` | ouvrir la boutique en ligne | panneau d’achat (IAP / acorns) | 70 fiches asset 19 ; 29 entrées de table ; bras non vides `41…52,57,60,66,69` ; clés `IOS_IAPL_RealMoney`, `Ad_Free_Acorns_IAP`, `MainGet_Acorns_Italy`, `MessageCome_Later`, `GameTimeLeft` ; appelants `4ce654`/`4ce6a8` | désassemblage `4619fc`, table corrigée, `4ce0c4` ; dossier P=30 | élevée | **vérifié (rôle)** | lecture des `i32` relatifs à `0x1559f0c` ; vérifier l’appel `497640(ui,0x1d,…)` |
| Achats externes indisponibles / erreur réseau | boutique ouverte | tenter un achat | message d’erreur ou IAP | non vérifié (pas de paiement réel autorisé) | aucun test client | — | **non vérifié** | profil synthétique, réseau simulé, capture de l’erreur |

Suite : [C72-02](tasks/ui/suites/C72-02.md).

### P=35 — réglages des notifications push iOS

| Chemin | État initial | Action | Attendu | Observé | Source | Confiance | Verdict | Test réproductible |
|---|---|---|---|---|---|---|---|---|
| `55ff0c` ; table `165a19c` ; `w25=2…34` | écran options, `ui+0xda9 == 0` | ouvrir les réglages de notifications | grille de 16 interrupteurs On/Off | 37 fiches asset 19 (17 textes + 1 type 2) ; bras non vides `2,5,6,9,10,13,14,17,18,21,22,25,26,29,30,33,34` ; clés `IOS_notificationReward/Adoption/Inactivity/Collect/Sick`, `IOS_TimedEventsTitle`, `IOS_Notification_Playerproject_Menu_Caption`, `MainHelp_Networking_HyraxTree_Title`, `MainOnLabel/MainOffLabel` | table + asset 19 ; appelant `514c4c` | élevée | **vérifié (rôle)** | lecture table `0x165a19c` ; grep des clés dans les fiches ; xref appelant `514c4c` |
| État désactivé/indisponible | notifications coupées | basculer On/Off | changement d’état persistant | non vérifié | aucune capture | — | **non vérifié** | capture avant/après bascule sur profil jetable |

Suite : [C72-03](tasks/ui/suites/C72-03.md).

### P=36 — popup d’état de transaction IAP

| Chemin | État initial | Action | Attendu | Observé | Source | Confiance | Verdict | Test reproductible |
|---|---|---|---|---|---|---|---|---|
| `561074` ; dispatch `w25=3/5` ; table `1659e58` (11 entrées) | transaction IAP en cours / échouée / annulée | afficher l’état | message d’attente, échec, annulation ou succès | 6 fiches asset 19 ; index `ui+0x9dc−1` ; clés `MessageIAP_Popup_Loading`, `Waiting`, `Failed`, `Cancelled`, `Buying`, `Complete`, `MainNoInternetConnection`, `IOS_IAPL_WaitMessage1..3` ; appelants `4e0a98`, `620a5c`, `620b50`, `694104` | désassemblage `461074`/`461084`, table, asset 19 | élevée | **vérifié (rôle)** | lecture table `0x1659e58` ; grep des clés `MessageIAP_Popup_*` |
| Reprise après interruption / annulation | achat interrompu | reprendre ou annuler | popup correspondant | non vérifié (pas de paiement réel) | aucune capture | — | **non vérifié** | profil synthétique avec état `ui+0x9dc` forcé et capture |

Suite : [C72-04](tasks/ui/suites/C72-04.md).

### P=80 — réglages de partage Open Graph

| Chemin | État initial | Action | Attendu | Observé | Source | Confiance | Verdict | Test reproductible |
|---|---|---|---|---|---|---|---|---|
| `5637a4` ; table `165a080` ; `w25=2…72` | écran options | ouvrir les réglages de partage | grille de 17 catégories avec On/Off | 74 fiches asset 19 (36 textes, 38 sprites) ; bras non vides par paires ; clés `OpenGraph_OpenGraph_Private/Lottery/Animal/Family/Achievement/Baby/Level/LikeVillage/FindScrat/HyraxTree/KFSHighScore/LiveOpsEvent/LostBaby/HyraxUpgrade/PlayerProject/DailyBonus/Title`, `MainOnLabel/MainOffLabel` | table + asset 19 ; appelant `514cb8` | élevée | **vérifié (rôle)** | lecture table `0x165a080` ; grep `OpenGraph_OpenGraph_` ; xref `514cb8` |
| État désactivé / non connecté | réseau social absent | basculer | message ou maintien de l’état | non vérifié | aucune capture | — | **non vérifié** | capture sur profil neuf sans session sociale |

Suite : [C72-05](tasks/ui/suites/C72-05.md).

### P=104 — petit popup de texte/confirmation générique

| Chemin | État initial | Action | Attendu | Observé | Source | Confiance | Verdict | Test reproductible |
|---|---|---|---|---|---|---|---|---|
| `564adc` ; table `1659810` ; `w25=1…10` | ouvert par un chemin indirect (aucun appel direct immédiat) | lecture des bras | identifier une destination unique | 11 fiches asset 19 ; bras `w25=1,2,4,6,10` ; clés `Android_ConnectToFacebook_ANMP` (1), `Cloud_ProblemConnectingFacebook` (2), `MessageConnect` (4 et 6), `IOS_RateGame_Rate_Cancel` (10) ; 2 boutons/textes (sprites 30, 6, 100) | table + asset 19 + désassemblage | moyenne (contenu) / basse (rôle unique) | **inconnu / partiel** | lecture table `0x1659810` ; grep des clés ; tracer `497640` avec `w1` dynamique |
| Annulation / fermeture | popup affiché | répondre ou fermer | retour à l’écran appelant | non vérifié | aucune capture | — | **non vérifié** | capture sur profil avec Facebook/Cloud simulé |

Hypothèse : petit panneau de confirmation partagé (connexion Facebook, erreur
Cloud, notation). **Test discriminant** : ouvrir la confirmation de connexion
Facebook sur Android et vérifier l’identifiant de panneau appelé (104) ;
répéter avec le popup de notation. **Prochaine vérification** : trace
dynamique de `497640` (argument `w1` non immédiat) et capture comparée.

### P=111 — panneau Avatar / déblocage d’avatars

| Chemin | État initial | Action | Attendu | Observé | Source | Confiance | Verdict | Test réproductible |
|---|---|---|---|---|---|---|---|---|
| `55ecbc` ; `w25=2` et `w25=4` | score de village / avatars | ouvrir le menu Avatar | information sur les avatars à débloquer | 16 fiches asset 19 ; bras 4 appelle `72ea74` avec `ANIMAL_LEVEL_AvatarMenu` (texte : « Raise your village score to get new avatars!… ») ; appelant `4e6820` ouvre `497640(ui,0x6f,0,1)` puis `521804` | désassemblage `461a40`/`45ecec` ; `lang/22.pak_000.bin` | moyenne (clé forte, parcours à confirmer) | **vérifié (rôle probable)** | lecture `0x1560bbe` ; grep `ANIMAL_LEVEL_AvatarMenu` ; xref `497640` immédiat `0x6f` |
| Aucun avatar débloqué / score faible | profil neuf | ouvrir | message d’explication | non vérifié | aucune capture | — | **non vérifié** | capture sur profil neuf et après montée de score |

Suite : [C72-06](tasks/ui/suites/C72-06.md).

## 4. États transverses non vérifiés

Pour les dix identifiants, les états **nominal vide, indisponible, erreur,
annulation, reprise, appui/relâchement hors cible, double activation et
interruption** ne sont pas démontrés par une observation client : il faudrait
un appareil/émulateur avec capture avant/après. Aucune image ne suffit à
valider une transition. Ces cas restent **non vérifiés** et ne sont pas
marqués conformes 1:1. Aucune mesures en pixels n’est produite : il n’existe
aucune référence originale attribuée à ces P (captures `—`), et aucune
référence n’a été étirée ou fabriquée.

## 5. Commandes réellement lancées et preuves

Toutes les commandes de test directes sont préfixées par
`bash tools/agent.sh env` lorsque le dépôt en a besoin ; les analyses de
binaire ont été lancées hors dépôt, en lecture seule.

```bash
# Contrôles de base et prérequis
git status --short && git rev-parse HEAD
./dev agent status
./dev agent conflicts --mine            # -> 0 shared path(s)
python3 tools/infra/links.py            # -> rc=0
python3 tools/ui_capture_matrix.py --list-captures  # -> 28 lignes

# Dispatch et tables (Python local, lecture seule du binaire)
# vaddr ELF = adresse Ghidra - 0x100000
python3 - <<'PY'
import struct
d=open('/home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so','rb').read()
def i(g): return struct.unpack_from('<i', d, g-0x100000)[0]
T=0x1659640
print({P:hex(T+i(T+4*P)) for P in (3,5,8,11,29,35,36,80,104,111)})
# P=29 table reelle 0x1659f0c
print('P29', [hex(0x1659f0c+i(0x1659f0c+4*k)) for k in range(29)])
PY

# Désassemblage ciblé des entrées (ELF = Ghidra - 0x100000)
llvm-objdump -d --start-address=0x461e2c --stop-address=0x461e4c \
  /home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so   # P=3
# idem 4611d8 (P=5), 461d64 (P=8), 463060 (P=11), 4619fc (P=29),
# 45ff0c (P=35), 461074 (P=36), 4637a4 (P=80), 464adc (P=104),
# 45ecbc (P=111)

# Appelants directs de l'ouvreur 497640 (recherche d'immédiats w1)
# résultats : P=5 (66b958,66d164,66d394,66d610,66d8b4,66db58),
# P=8 (6c9300), P=11 (527214), P=29 (4ce654,4ce6a8),
# P=35 (514c4c), P=36 (4e0a98,620a5c,620b50,694104),
# P=80 (514cb8), P=111 (4e6820) ; aucun immédiat pour P=3/P=104.

# Comptage des fiches du asset 19 (même extraction que research/71)
# P=3:33 P=5:5 P=8:23 P=11:74 P=29:70 P=35:37 P=36:6 P=80:74 P=104:11 P=111:16

# Clés .LANG lues en local pour qualifier le rôle (non copiées dans Git)
# ~/iav-cache/lang/22.pak_000.bin : ANIMAL_LEVEL_AvatarMenu,
# IOS_AntiCheat_CustomerCare, IOS_notificationReward, OpenGraph_OpenGraph_*,
# MessageIAP_Popup_Loading, MessageLevelUpUnlock, etc.

./dev agent check
```

Résultats : `python3 tools/infra/links.py` → rc=0 ;
`python3 tools/ui_capture_matrix.py --list-captures` → 28 lignes ;
`./dev agent check` → rc=0 (voir la sortie reportée lors de la remise).
Aucun test graphique du client n’a été lancé : `./dev build`/`./dev smoke` ne
sont pas sollicités ici puisqu’il n’y a ni changement client ni scénario
d’écran ciblé dans cette fiche.

## 6. Échecs, limites et prochaine vérification

- **Aucun blocage de prérequis** : C35 est intégrée sur la base et ses
  fichiers sont présents.
- **Limite matérielle** : pas de session Waydroid/adb opérationnelle sur
  cette machine ; aucune capture de ces panneaux n’a pu être produite. Les
  rôles statiques ne remplacent pas une validation visuelle ou interactive.
- **Limite de méthode** : la lecture statique identifie les clés et les
  appelants, mais ne prouve ni l’état affiché à l’exécution ni le rendu 1:1
  (géométrie, police, contraste, zones tactiles). Les dix identifiants
  restent donc à confronter au client sur capture réelle.
- **Hypothèses laissées ouvertes** : P=3 (petit popup générique/notation),
  P=8 (widget dynamique `ui+0x4a0`), P=104 (popup de confirmation partagé),
  P=5 (alerte anti-triche à confirmer par capture). Aucune destination n’a
  été créée sur ces suppositions.
- **Corrections documentaires** : la table P=29 de `research/64-ui-panneaux.md`
  (`165a80c`) et les compteurs de bras de P=3/5/8/11/35/36/80/104 sont
  erronés ; ce rapport donne les valeurs relues. `research/` n’est pas
  modifié (périmètre interdit) ; le coordinateur pourra ouvrir une correction
  documentaire dédiée.
- **Prochaine vérification** : sur un profil isolé et sans paiement réel,
  capturer les fenêtres P=35 (notifications), P=80 (Open Graph), P=36 (état
  IAP), P=29 (boutique en ligne), P=11 (level-up) et P=111 (avatar), puis
  rejouer le protocole C35 (même résolution, langue, progression, instant)
  pour obtenir des verdicts 1:1. Pour P=3, P=8, P=104, ajouter une trace
  dynamique de `497640` avec l’argument `w1`.
