# C60 — Variantes de fenêtres partagées

- **Tâche** : C60, branche `agent/ui-lot-c60-c69`.
- **Base Git** : `bdc80975bfdcb7a7863b254fca6d4e08b3fec800`.
- **Prérequis vérifiés sur la base réelle** : C35 (`docs/progress/ui-c35.md`,
  `research/64-ui-panneaux.md`, `docs/validation/README.md`,
  `docs/design/inventaire-captures.md` présents) et C59
  (`docs/progress/ui-c59.md`, `docs/progress/ui-c59.md` §table + tests
  `alerts_keep_their_own_details_and_require_release`,
  `shop_purchase_requires_a_distinct_confirmation` dans la suite). Aucun écart
  de dépendance constaté.
- **Périmètre écrit** : ce rapport et les fiches filles
  `docs/progress/tasks/ui/suites/C60-01.md` à `C60-03.md`. **Aucun changement du
  client**, des manifestes, de la CI, de `main.rs`, du tableau ou de
  `PROGRESS.md`.
- **Contrôle d’orchestration** : `git status --short` vide avant écriture ;
  `./dev agent conflicts --mine` → `0 shared path(s)`.
- **Sources locales lues en lecture seule** : binaire
  `/home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so`, traductions
  `~/iav-cache/lang/22.pak_000.bin` et `22.pak_001.bin`. Sorties d’analyse
  conservées dans `/tmp/c60/` (hors dépôt). Aucun contenu propriétaire copié
  dans Git.

## 1. Méthode

1. **Pas de session Ghidra** (contrainte de la fiche). Les tables de
   sous-dispatch ont été relues par désassemblage `llvm-objdump` et lecture
   directe des octets de l’ELF (`vaddr ELF = adresse Ghidra − 0x100000`), puis
   recoupées avec `research/64-ui-panneaux.md` et les relevés C21 hors dépôt
   (`/home/yatomi/tmp/c21/panels.json`).
2. **Le nombre de variantes ne se déduit pas du nombre de branches.** C21
   note « 4000 (tronque) / 200 » pour P=41, P=44 et P=58 : c’est la longueur
   de la table de saut lue avant troncature, pas le nombre de variantes. Les
   variantes réelles viennent du couple `(borne basse, portée)` sur `w25`
   relu à l’entrée de chaque fonction :
   - P=41 `562818` : `sub w8, w25, #4 ; cmp w8, #4` → `w25 = 4…8`, table
     `0x1559cb0`, **5 variantes**.
   - P=44 `5612d0` : `sub w8, w25, #0x1c ; cmp w8, #0xf` puis **second
     étage** `sub w8, [UI+0x1bd8], #1 ; cmp w8, #5` → `UI+0x1bd8 = 1…6`,
     table `0x155a2f4`, **6 cibles internes** pour une plage externe de
     16 identifiants (`w25 = 0x1c…0x2b`) qui ne sont plus discriminés
     ensuite. Une seconde table (`cmp w25, #0x2c`) existe plus loin dans le
     corps (§2.2).
   - P=58 `564be8` : `sub w8, w25, #2 ; cmp w8, #3` → `w25 = 2…5`, table
     `0x15598fc`, **4 variantes**.
3. **Familles séparées** : les trois panneaux ne sont pas trois vues du même
   contenu.
   - **Famille « téléchargement / DLC »** — P=41.
   - **Famille « actions contextuelles et invitations »** — P=44.
   - **Famille « popups mutualisés » (cloud, mini-jeux, COPPA, accueil)** —
     P=58.
4. **Croisement avec les modules du client** : `grep` sur
   `crates/` (`MessageDownloading`, `Cloud_DownloadSaved`, `MessageConnect`,
   `SNS_*`, `Minigame_KungFuScrat_Jackpot_*`) ne renvoie aucun appelant. Les
   trois familles ne sont **pas accessibles par le parcours réel** du client
   Rust à cette base : les tableaux ci-dessous décrivent donc le comportement
   attendu (statique) et un observé « non intégré ».
5. **Ressources locales** : toutes les clés observées dans les bras existent
   dans `~/iav-cache/lang/22.pak_000.bin` (13 784 clés, vérifiées en lecture
   seule), sauf mention contraire. Aucune valeur de jeu n’est inventée ici.

## 2. Les trois familles et leurs variantes

### 2.1 Famille « téléchargement / DLC » — P=41

Entrée Ghidra `562818` (ELF `462818`), table `0x1559cb0`, 5 variantes.

| Clé stable | Fiche `w25` | Entrée | Clés observées (premier accès) | Scénario | Attendu | Observé | Confiance | Verdict | Suite |
|---|---|---|---|---|---|---|---|---|---|
| `P41-04` | 4 | `0x562838` | `MessageDownloading` | téléchargement d’un pack en cours | panneau d’attente, sans action | non intégré | moyenne | inconnu (client) | C60-01 |
| `P41-05` | 5 | `0x56b260` | `FOLDER` (+ `MainMusic`, `MainVFX`) | sélection de dossier de pack DLC | liste de dossiers, bouton retour | non intégré | basse | inconnu (client) | C60-01 |
| `P41-06` | 6 | `0x56b1a4` | `PACK`, `FOLDER` | sélection de pack DLC | liste de packs, bouton retour | non intégré | basse | inconnu (client) | C60-01 |
| `P41-07` | 7 | `0x56b1cc` | `FOLDER` | confirmation de dossier | confirmation, retour | non intégré | basse | inconnu (client) | C60-01 |
| `P41-08` | 8 | `0x56b110` | `PACK` | confirmation de pack | confirmation, retour | non intégré | basse | inconnu (client) | C60-01 |

Chaînes de développement voisines lues dans le même corps (hors `.LANG`,
donc **hors périmètre de rendu**) : `Enter DLC ZIP Folder (Ex: 40507)`,
`Enter Max DLC Pack To Download (Ex: 5)`. Elles confirment la nature
« outil de téléchargement de packs », sans établir le libellé joueur.
C21 listait aussi pour P=41 des clés d’autres popups
(`DailyBonus_*`, `IOS_IAPL_RealMoney`, `Minigame_KungFuScrat_Jackpot_Content`) :
elles appartiennent aux bras voisins du corps tronqué et **ne sont pas** des
variantes de `w25` (écart C21 consigné au §4).

### 2.2 Famille « actions contextuelles et invitations » — P=44

Entrée Ghidra `5612d0` (ELF `4612d0`). Dispatch à deux étages : la plage
`w25 ∈ 0x1c…0x2b` (16 identifiants externes) est filtrée puis **non
discriminée** : la cible réelle dépend de l’index interne
`UI+0x1bd8 − 1 ∈ 0…5` dans la table `0x155a2f4`. Six cibles internes sont
donc observées, quel que soit `w25` dans la plage.

| Clé stable | Index `UI+0x1bd8` | Entrée | Clés observées | Scénario | Attendu | Observé | Confiance | Verdict | Suite |
|---|---|---|---|---|---|---|---|---|---|
| `P44-IN-1` | 1 | `0x56130c` | (aucune chaîne `.LANG` au premier accès) | action de contexte | selon contexte | non intégré | basse | inconnu | C60-02 |
| `P44-IN-2` | 2 | `0x57260c` | `SNS_Go_To_GLLive` | ouverture Gameloft Live | action SNS | non intégré | basse | inconnu | C60-02 |
| `P44-IN-3` | 3 | `0x572668` | `SNS_Go_To_GLLive`, `Network_WorldMap_InviteFriends` | invitation d’amis | action SNS | non intégré | basse | inconnu | C60-02 |
| `P44-IN-4` | 4 | `0x572668` | `SNS_Go_To_GLLive`, `Network_WorldMap_InviteFriends` | invitation d’amis (même cible que 3) | action SNS | non intégré | basse | inconnu | C60-02 |
| `P44-IN-5` | 5 | `0x5725f4` | `SNS_Go_To_GLLive` | ouverture Gameloft Live | action SNS | non intégré | basse | inconnu | C60-02 |
| `P44-IN-6` | 6 | `0x572624` | `SNS_Go_To_GLLive`, `Network_WorldMap_InviteFriends` | invitation d’amis | action SNS | non intégré | basse | inconnu | C60-02 |

Clés `.LANG` du corps (C21, confirmées dans le cache local) : `Quest_Reward`,
`MessageContextButtonPutAway/Move/Buy/ChangeHabitat`,
`Network_WorldMap_InviteFriends`, `Network_WorldMap_VisitNPC`,
`SNS_InviteMenu_NotLoggedIn`, `SNS_InviteMenu_SMSEmail`,
`SNS_InviteMenu_SMSEmail_NotAvailable`, `SNS_Share_Facebook_Label`,
`Cloud_SaveCorrupted`, `ANIMAL_LEVEL_Level`, `Ad_Quest_Congrats`,
`MessageLevelUp_Share`, `MainContinue`, `MainNo`. Le corps comporte plusieurs
tables successives (`cmp w25, #0x2c` à `0x4613a0`) : les identifiants `0x2c+`
appartiennent à la suite du corps, non attribués ici.

### 2.3 Famille « popups mutualisés » — P=58

Entrée Ghidra `564be8` (ELF `464be8`), table `0x15598fc`, 4 variantes.

| Clé stable | Fiche `w25` | Entrée | Clés observées | Scénario | Attendu | Observé | Confiance | Verdict | Suite |
|---|---|---|---|---|---|---|---|---|---|
| `P58-02` | 2 | `0x564c08` | `Cloud_DownloadSaved` | sauvegarde cloud récupérée | popup informatif, bouton OK | non intégré | moyenne | inconnu | C60-03 |
| `P58-03` | 3 | `0x56be64` | `MessageConnect` | demande de connexion | popup, boutons connexion/plus tard | non intégré | moyenne | inconnu | C60-03 |
| `P58-04` | 4 | `0x56bc4c` | `Cloud_ProblemConnectingFacebook`, `MainWait_Button`, `MessageConnect` | échec de connexion Facebook | erreur, retour | non intégré | moyenne | inconnu | C60-03 |
| `P58-05` | 5 | `0x56bd4c` | `MainWait_Button`, `MessageConnect`, `IOS_RateGame_Rate_Cancel` | attente de connexion | attente, annulation | non intégré | moyenne | inconnu | C60-03 |

Clés `.LANG` voisines du corps (C21, présentes dans le cache) :
`Minigame_KungFuScrat_Reward_Practice`, `Minigame_SidDiving_NewRecord`,
`Minigame_KungFuScrat_Tuto_ExclusivePrize/SpecialPrize`,
`Minigame_Minigame_KungFuScrat_HighScoreText`,
`Minigame_KungFuScrat_FriendsHighScores`, `Minigame_SidseggRescue`,
`MessageCoppa_OverExisting/OverNew/BelowExistingNotSocial1/Birthday`,
`MessageWelcomePopup_2`, `MessageCashConfirmCancel`,
`MessageBreedingMenu_Button_Place/Unlock/Breed`. Elles alimentent les popups
partagés par plusieurs appelants : **la même fonction de panneau dessine donc
plusieurs fenêtres logiques**. Ce point est la raison pour laquelle la fiche
demande de « séparer les trois familles » et de ne pas compter les entrées de
la table comme autant d’écrans.

## 3. Tableau de recette obligatoire (une ligne par variante observée)

Chaque ligne est reproductible avec les commandes du §5. « Scenario »
désigne le scénario minimal synthétique retenu pour la future correction.

| Clé | Scénario | Chemin d’accès réel | Attendu | Observé | Verdict | Test de recette prévu |
|---|---|---|---|---|---|---|
| `P41-04` | `w25=4` ouvert sans téléchargement actif | inexistant | attente sans action, clavier ignoré | non intégré | inconnu | suite C60-01 |
| `P41-05` | `w25=5` avec 0 dossier | inexistant | liste vide, retour actif | non intégré | inconnu | suite C60-01 |
| `P41-06` | `w25=6` avec 1 pack | inexistant | 1 ligne, validation | non intégré | inconnu | suite C60-01 |
| `P41-07` | `w25=7` retour | inexistant | retour sans écriture | non intégré | inconnu | suite C60-01 |
| `P41-08` | `w25=8` annulation | inexistant | aucun téléchargement | non intégré | inconnu | suite C60-01 |
| `P44-IN-1` | `w25=0x1c`, `UI+0x1bd8=1` | inexistant | action de contexte | non intégré | inconnu | suite C60-02 |
| `P44-IN-2` | `w25=0x1c`, `UI+0x1bd8=2` | inexistant | action Gameloft Live | non intégré | inconnu | suite C60-02 |
| `P44-IN-3` | `w25=0x1c`, `UI+0x1bd8=3` | inexistant | invitation amis | non intégré | inconnu | suite C60-02 |
| `P44-IN-4` | `w25=0x1c`, `UI+0x1bd8=4` | inexistant | invitation amis | non intégré | inconnu | suite C60-02 |
| `P44-IN-5` | `w25=0x1c`, `UI+0x1bd8=5` | inexistant | action Gameloft Live | non intégré | inconnu | suite C60-02 |
| `P44-IN-6` | `w25=0x1c`, `UI+0x1bd8=6` | inexistant | invitation amis | non intégré | inconnu | suite C60-02 |
| `P58-02` | `w25=2` sauvegarde récupérée | inexistant | message + OK | non intégré | inconnu | suite C60-03 |
| `P58-03` | `w25=3` service absent | inexistant | refus explicite, pas d’invention | non intégré | inconnu | suite C60-03 |
| `P58-04` | `w25=4` échec simulé | inexistant | erreur, retour | non intégré | inconnu | suite C60-03 |
| `P58-05` | `w25=5` attente puis annulation | inexistant | attente, annulation | non intégré | inconnu | suite C60-03 |

États non couverts (justification) : vide / indisponible / erreur / annulation
pour P=41 et P=44 restent **bloqués**, faute de libellés et de sorties
décodés (`FOLDER`, `PACK` ne sont pas des clés `.LANG`) ; les captures
d’inventaire sont `—` pour les trois panneaux, donc aucune comparaison visuelle
n’est possible (voir §4).

## 4. Écarts constatés

| # | Écart | Cause établie / hypothèse | Gravité | Responsable | Suite |
|---|---|---|---|---|---|
| E1 | C21 annonce « 200 » variantes pour P=41, P=44, P=58 | **cause établie** : la longueur lue est celle du tableau de saut tronqué (4000 octets), pas le nombre de variantes. Relevé réel : 5 / 16 identifiants externes mais 6 cibles internes / 4. | moyenne (documentation) | C21 | corrigé ici |
| E2 | Les trois familles n’ont aucun appelant dans le client Rust | **cause établie** : `grep` sans résultat sur les clés de chaque famille dans `crates/` ; aucune entrée `Panel` correspondante. | élevée (parcours) | coordinateur (attribution) | C60-01, C60-02, C60-03 |
| E3 | P=44 dépend d’un second étage `UI+0x1bd8` non documenté par C21 | **hypothèse** : champ d’état de panneau (mode d’action en cours). Non tranché sans appelant. | moyenne | C60-02 | C60-02 |
| E4 | Chaînes `FOLDER` / `PACK` sans clé `.LANG` | **cause établie** : ce sont des libellés de développement (les deux suivantes sont explicites : `Enter DLC ZIP Folder (Ex: 40507)`). | faible | C60-01 | C60-01 |
| E5 | Captures d’inventaire `—` pour 41, 44, 58 | **cause établie** : aucune référence attribuée par `tools/ui_capture_matrix.py`. | moyenne (validation) | coordinateur (VAL) | VAL01 |

## 5. Commandes réellement lancées

```bash
git status -sb                                     # branche agent/ui-lot-c60-c69 propre
./dev agent status                                 # worktree attribué
./dev agent conflicts --mine                       # 0 shared path(s)
grep -rn "MessageDownloading\|Cloud_DownloadSaved\|MessageConnect\|SNS_" crates/ --include=*.rs   # 0 résultat
python3 /tmp/c60/scan2.py 41 44 58                 # bornes w25 + tables + clés (hors dépôt)
python3 - <<'EOF'  # lecture seule des traductions 22.pak_000/001.bin : clés présentes
EOF
bash tools/agent.sh env cargo test --locked -p reborn-app   # 345 passed; 0 failed; 1 ignored
python3 tools/infra/links.py                       # aucun lien local manquant
```

Échecs rencontrés : aucun pendant la production de ce rapport. Limite de
méthode : le désassemblage ne remonte pas les appelants (`497640`) des trois
panneaux ; le déclencheur et le destinataire exacts restent donc **inconnus**
(preuve attendue : relevé des appels `497640(ui, P, variante, 1)` et des
écritures `UI+0x1bd8` pour P=44).

## 6. Éléments manquants et prochaine vérification

- Déclencheur de chaque variante : non établi (§4 E2, E3).
- Libellés joueur de P=41 (`FOLDER`/`PACK` ne sont pas des clés `.LANG`).
- Sorties (fermeture, retour, son) : aucun son n’est référencé dans les bras
  relus des trois familles ; à confirmer par un relevé des appels `72ea74` /
  `5e0050`.
- Prochaine vérification : après implémentation d’une suite C60-0x, rejouer le
  parcours réel (ouverture → variante → sortie) avec un profil privé, puis
  comparer aux références si une capture est attribuée (VAL01).

## 7. Fiches filles créées

- [C60-01](tasks/ui/suites/C60-01.md) — P=41, famille téléchargement / DLC.
- [C60-02](tasks/ui/suites/C60-02.md) — P=44, famille actions contextuelles.
- [C60-03](tasks/ui/suites/C60-03.md) — P=58, famille popups mutualisés.
