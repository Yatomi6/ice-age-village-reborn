# C74 — Identifiants sans dessin propre

- **Tâche** : C74, branche `agent/ui-c74`.
- **Base Git** : `664f3f31bcc41e2c0aa4cc0b82d3306538864be6` (main propre, à jour).
- **Prérequis C35 vérifié sur la base réelle** : `docs/progress/ui-c35.md`,
  `docs/progress/ui-c72.md`, `research/64-ui-panneaux.md`,
  `docs/validation/README.md`, `docs/design/inventaire-captures.md`,
  `docs/progress/board.md` présents ; commits C35 (`6557781`, `4f6104a`) et
  C72 (`7c19198`) ancêtres de `HEAD`. Aucun écart de dépendance.
- **Périmètre écrit** : ce rapport et la fiche fille
  `docs/progress/tasks/ui/suites/C74-01.md` (vérification dynamique des six
  identifiants porteurs). Aucun changement du client, des outils, des
  manifestes, de la CI, de `main.rs`, `PROGRESS.md`, `board.md`, `research/`
  ou des fiches existantes. Captures, sorties et scripts d'analyse restent
  hors dépôt (`/tmp/c74/`).
- **Contrôle d'orchestration** : `git status --short` vide au départ ;
  `./dev agent conflicts --mine` → `0 shared path(s)` ; branche
  `agent/ui-c74` dans le worktree attribué.
- **Source locale lue en lecture seule** : binaire
  `/home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so`
  (SHA-256 `4b3b342b8ac7350ce78d8792362a09612e9d563811ea0a4fa003cbbe7f94d037`,
  identique à C21 et C72). Aucun fichier propriétaire copié dans Git.

## 1. Méthode et décisions

1. **Pas de session Ghidra** : lecture directe du binaire
   (`llvm-objdump`, scan des `bl` et des tables `i32` relatives). Convention
   d'adresse de C21 : **Ghidra = vaddr ELF + 0x100000**, rappelée pour chaque
   adresse citée.
2. **Les 21 identifiants signalés** (15, 16, 31, 32, 38, 50, 54, 65, 66, 67,
   71, 72, 73, 74, 75, 76, 77, 81, 87, 97, 105) ont d'abord été recontrôlés
   dans la table de dispatch de dessin `0x1659640` (bound
   `cmp w28,#0x73`, 116 entrées) : les 21 pointent bien l'épilogue commun
   `0x5cc1dc`. Le fait C21 est confirmé (aucun bras de dessin propre).
3. **Deuxième table mise en évidence** : l'ouvreur `FUN_00497640(ui, id, 0, 1)`
   appelle, à la **première** ouverture seulement (garde du drapeau
   `ui+0x17a0+id`), un gestionnaire de préparation `FUN_005e0850(ui, id)`
   (adresse Ghidra ; ELF `4e0850`) qui possède sa propre table de dispatch
   `0x165acb4` (même borne 0x73). Cette table donne, pour chaque `P`, un corps
   de préparation ou la queue commune `0x5efee4`
   (`FUN_004e06d8(ui,id)` + retour).
4. **Rendu effectif ≠ bras de la table de dessin** : le rendu des panneaux
   passe par une boucle de fiches (`ui+0x1190`/`ui+0x11b0`) qui aiguille sur
   le **type** de fiche (`45e5fc`–`45e798`, 7 types) vers des routines
   génériques (`45e6f8`→`4df2ec`, `45e728`→`4df108`, `45e760`→`44313c`) ;
   la table de dispatch par **id de panneau** (`45e820`, table `0x1659640`)
   n'est qu'**un** des bras. Conclusion : « sans bras de dessin » ne prouve
   **pas** un écran vide ; un panneau peut être rendu par les bras génériques
   de fiches. Cette distinction est le cœur du présent contrôle.
5. **Référencement croisé de quatre API de gestion** (scan de tous les `bl`
   du `.text`, 0x2c7110–0x1553830, immédiat `w1`) :
   ouvreur `497640`, fermeur `4bcc38`, test « jamais ouvert » `4954a4`
   (`ui[0x17a0+id]`), et écriture de champ de fiche `498b50`
   (`fiche[panel][idx].champ[w3] = w4`).
6. **Aucune capture ni interaction réelle** : Waydroid/adb reste indisponible
   (constat C18/C35/C72) et aucune capture de l'inventaire n'est attribuée à
   ces `P` (colonne captures `—`). Les états vide/erreur/annulation/reprise et
   toute comparaison 1:1 en pixels restent **non vérifiés**.
7. **Numéros `P` ≠ énumération Rust `Panel`** (`main.rs:1368`) : aucune
   correspondance n'est créée ici. Le contrôle de non-blocage côté client a
   été fait séparément (§5).

## 2. Synthèse des 21 identifiants

Colonnes : cible de dessin (`0x1659640`), cible de préparation (`0x165acb4`),
sites d'appel de l'ouvreur / du fermeur / du test « jamais ouvert » (adresses
Ghidra), classification et verdict.

| P | dessin | prépa (`5e0850`) | ouvreur | fermeur | deja ouvert | classement | verdict |
|---|---|---|---|---|---|---|---|
| 15 | `5cc1dc` (épilogue) | `5e11c0` (corps réel) | — | `4c8860`, `523610` | — | logique de préparation + fermeure groupée avec 16/17 | **inconnu** (rôle probable : variante de la famille alertes P=17) |
| 16 | `5cc1dc` | `5e2d4c` (corps réel) | — | `4c8870`, `52362c` | — | idem 15 | **inconnu** (idem) |
| 31 | `5cc1dc` | `5e2794` (corps réel) | `6d8434` | `6d93c4` | `6714a4`, `6c6f1c`, `6d8418` | **panneau réel** ouvert une seule fois, prépa + fermeure présentes | **vérifié (ouverture) / non vérifié (rendu)** |
| 32 | `5cc1dc` | `5efee4` (queue) | — | `4ce694`, `6f4f78` | — | seulement fermé | **inconnu** |
| 38 | `5cc1dc` | `5efee4` | — | `4a8694` | — | seulement fermé | **inconnu** |
| 50 | `5cc1dc` | `5efee4` | `6de374` | `6db070`, `6e02ec` | `6de358` | **panneau réel** ouvert une fois, fiches configurées par `498b50` (10 sites `6de39c`…`6de474`), contexte « séquence intro/NIS » | **vérifié (ouverture) / rendu générique probable** |
| 54 | `5cc1dc` | `5e0c08` (corps réel) | `680c10` | — | `6cb6dc`, `73be74` | **panneau réel** ouvert après fermeure d'un autre panneau, prépa avec fiche `4db290(ui,54,1,3)`, contexte proche `sfx_egg_hatched_success` | **vérifié (ouverture) / non vérifié (rendu)** |
| 65 | `5cc1dc` | `5efee4` | — | — | — | aucun référencement | **absence de preuve** (emplacement non utilisé en statique) |
| 66 | `5cc1dc` | `5efee4` | — | — | — | aucun référencement | **absence de preuve** |
| 67 | `5cc1dc` | `5efee4` | — | — | — | aucun référencement | **absence de preuve** |
| 71 | `5cc1dc` | `5efee4` | — | — | — | aucun référencement | **absence de preuve** |
| 72 | `5cc1dc` | `5efee4` | — | — | — | aucun référencement | **absence de preuve** |
| 73 | `5cc1dc` | `5efee4` | — | — | — | aucun référencement | **absence de preuve** |
| 74 | `5cc1dc` | `5efee4` | — | — | — | aucun référencement | **absence de preuve** |
| 75 | `5cc1dc` | `5efee4` | — | — | — | aucun référencement | **absence de preuve** |
| 76 | `5cc1dc` | `5efee4` | — | — | — | aucun référencement | **absence de preuve** |
| 77 | `5cc1dc` | `5efee4` | — | — | — | aucun référencement | **absence de preuve** |
| 81 | `5cc1dc` | `5efee4` | — | — | — | aucun référencement | **absence de preuve** |
| 87 | `5cc1dc` | `5e3148` (corps réel) | — | `510894`, `510ff4` | — | logique de préparation + fermeure en tête d'une routine | **inconnu** |
| 97 | `5cc1dc` | `5efee4` | — | — | — | aucun référencement | **absence de preuve** |
| 105 | `5cc1dc` | `5efee4` | — | — | — | aucun référencement | **absence de preuve** |

Répartition : **3** identifiants ouverts par un appelant réel (31, 50, 54) ;
**2** autres porteurs d'une préparation réelle (15, 16, 87, soit 5 avec 31 et
54) ; **3** seulement fermés sans ouverture trouvée (32, 38 et l'est déjà pour
15/16/87) ; **13** sans aucun référencement dans les quatre API de gestion
(65, 66, 67, 71, 72, 73, 74, 75, 76, 77, 81, 97, 105).

Aucun identifiant n'est un **alias** de rendu d'un autre panneau : la table de
dessin les envoie tous sur l'épilogue partagé, ce qui n'est pas un alias de
contenu (contrairement aux bras partagés `55ea78`/`55eb20`/`55eb40`/`55ec48`,
hors périmètre C74). Aucun n'est classé **sans objet** faute de preuve : les
13 non référencés restent « absence de preuve », pas « inutilisé ».

## 3. Cas de recette par identifiant

Chemins et tests reproductibles (le script `audit_c74.py` de §6 régénère les
tables et les sites d'appel ; `vaddr ELF = adresse Ghidra − 0x100000`).

| P | Chemin d'accès | État initial | Action | Attendu | Observé | Verdict | Test reproductible |
|---|---|---|---|---|---|---|---|
| 31 | ouvreur `6d8434` (cible Ghidra) depuis une routine liée à `sfx_scrat_appear_01` | panneau jamais ouvert (`4954a4(ui,31)==0`) | franchir la garde | ouverture + préparation `5e2794` | ouvreur `497640(ui,31,1,1)` derrière `ever_opened`, fermeur `6d93c4` présent | **vérifié (ouverture)** | scan `bl 397640` → w1=0x1f ; `llvm-objdump -d --start-address=0x5d8410 --stop-address=0x5d8440` |
| 31 | rendu | panneau actif | afficher une trame | contenu visible | aucun bras propre `0x1659640` ; prépa réelle `5e2794` ; contenu non observable | **non vérifié (rendu)** | capture Waydroid après ouverture réelle |
| 50 | ouvreur `6de374`, garde `ever_opened(50)` en `6de358` | jamais ouvert | franchir la garde | ouverture + configuration fiches | `497640(ui,50,1,1)` puis 12 × `498b50(ui,50,idx,0xa,0)` | **vérifié (ouverture)** | `llvm-objdump -d --start-address=0x5de340 --stop-address=0x5de480` |
| 50 | fermeure | panneau ouvert | retour | fermeure | fermeur `6db070` et `6e02ec` avec immédiat 50 ; retrait générique de la liste active `ui+0x238` | **vérifié** | `llvm-objdump -d --start-address=0x3bceb0 --stop-address=0x3bcf50` |
| 54 | ouvreur `680c10` (après fermeure de l'id 30 puis test `ever_opened(54)`) | jamais ouvert | franchir la garde | ouverture + prépa | `497640(ui,54,1,1)` ; prépa `5e0c08` appelle `4db290(ui,54,1,3)` | **vérifié (ouverture)** | `llvm-objdump -d --start-address=0x580be0 --stop-address=0x580c20` |
| 15, 16 | prépa `5e11c0` / `5e2d4c` ; fermeure groupée `4c8848` (15, 16 puis 17) et purge `4235f8` sur les drapeaux `ui+0x17af/0x17b0/0x17b1` | un des trois panneaux marqué ouvert | fermeure | les trois panneaux sont refermés | fermeur `4bcc38` appelé pour 15, 16, 17 ; aucune ouverture trouvée | **inconnu** | grep des immédiats 0xf/0x10/0x11 près de `bl 3bcc38` |
| 87 | prépa `5e3148` ; fermeur `510894` en tête de routine | panneau marqué ouvert | entrer dans la routine | fermeure préalable | fermeur avec 0x57 ; aucune ouverture trouvée | **inconnu** | scan `bl 3bcc38` → w1=0x57 |
| 32, 38 | fermeur `4ce694`/`6f4f78` (32), `4a8694` (38) | — | — | — | aucune préparation, aucune ouverture | **inconnu** | scan `bl 3bcc38` |
| 65, 66, 67, 71–77, 81, 97, 105 | — | — | — | — | zéro référence dans ouvreur, fermeur, `ever_opened`, `498b50` ; queue `5efee4` | **absence de preuve** | sortie vide de `audit_c74.py` pour ces `P` |

**États transverses** — pour les 21, les états *nominal vide, indisponible,
erreur, annulation, reprise, appui/relâchement hors cible, double activation*
ne sont démontrés par aucune observation : **non vérifiés** (pas de capture ni
d'appareil). Aucune image ne suffit à valider une transition. Aucune mesure en
pixels n'est produite faute de référence attribuée (captures `—`) ; aucune
référence n'a été étirée ou fabriquée.

**Non-blocage de la navigation (original)** : la fermeure `FUN_004bcc38`
retire l'identifiant de la liste des panneaux actifs
(`ui+0x238`/`ui+0x240`, boucle `3bceb0`–`3bcf48`) **indépendamment** du bras
de nettoyage par id ; un panneau sans bras de dessin n'est donc pas un piège
d'état bloquant dans l'original, à condition que l'appelant appelle le
fermeur (hors périmètre pour 54 : aucun appel fermeur trouvé, à vérifier en
dynamique).

## 4. Aucun contenu propriétaire

Les chaînes citées dans ce rapport sont des **clés** d'évènements ou de
ressources lues en local (`sfx_scrat_appear_01`, `sfx_egg_hatched_success`,
`sfx_ui_confirm`, `sfx_dive_nis_start`) ; aucun libellé `.LANG`, aucune
capture, aucun texte ni asset n'est recopié dans Git.

## 5. Contrôle de non-blocage sur écran vide (client Rust)

Code courant lu en lecture seule (aucune modification) :

- `crates/reborn-app/src/main.rs:1368` — `enum Panel` a **12** variantes
  (`Shop, Quests, Nursery, Collections, Achievements, Unlocks, Status, Vip,
  Events, Help, Guide, Options`). **Aucune** n'est issue des 21 `P` : il n'y a
  pas de chemin client qui ouvre un identifiant sans contenu.
- `main.rs:3799`–`4090` — le `match p` de rendu couvre les 12 variantes avec
  un dessinateur dédié (`ui_shop`, `ui_quests`, `ui_nursery`,
  `ui_achievements`, `ui_unlocks`, `ui_menu`, `scene_ui::draw_page`,
  `ui_vip`) : aucune branche vide.
- `main.rs:3762`–`3778` — `Échap` ferme toujours : sous-détails
  (`shop_confirm`, `nursery_detail`, `shop_detail`) puis
  `close_panel(...)` ; sur pile vide, repli sur `Panel::Help` (jamais d'écran
  nu).
- `ui_reborn::Navigation` (C36) : pile, `back()` par niveau, `toggle` sans
  doublon, `close(id)` retrait générique ; 14 tests déterministes verts
  (§6), dont `escape_unwinds_details_then_windows`,
  `two_levels_require_two_backs_before_the_village`,
  `closing_by_id_and_toggling_never_stack_duplicates`.
- `./dev smoke` : 120 images rendues en mode 0, 1280×720, sans erreur
  (`./dev build` rc=0). Le smoke tourne sur cache synthétique
  (`ui font 1_000 not loaded…`, `shop table 21_002: 0 effective prices`) : il
  valide la boucle de rendu et l'absence de plantage, **pas** la conformité
  1:1.

Verdict client : **aucun blocage sur écran vide détecté** dans le parcours
actuel (rendu et fermeure couverts par tests et smoke). Réserve : la pile
`Navigation` n'est pas encore branchée dans `main.rs` (limite C36 connue) et
le parcours réel n'a pas été comparé à une capture à résolution native.

## 6. Commandes réellement lancées et preuves

```bash
# Contrôles de base et prérequis
git status --short && git rev-parse HEAD
./dev agent conflicts --mine            # -> 0 shared path(s)
python3 tools/infra/links.py            # -> rc=0

# Audit statique (script local hors dépôt : /tmp/c74/audit_c74.py)
python3 /tmp/c74/audit_c74.py
# -> 21/21 cibles de dessin = 0x5cc1dc
# -> prépa réelle : 15,16,31,54,87 ; queue 0x5efee4 pour les 16 autres
# -> ouvreur 497640 : {31: [0x6d8434], 50: [0x6de374], 54: [0x680c10]}
# -> fermeur 4bcc38 : {15,16,31,32,38,50,87}
# -> ever_opened 4954a4 : {31,50,54} ; fiche 498b50 : {50}

# Vérifications ciblées (llvm-objdump, lecture seule)
llvm-objdump -d --start-address=0x45e9a4 --stop-address=0x45e9d8 \
  /home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so   # dispatch 1659640, borne 0x73
llvm-objdump -d --start-address=0x4e0890 --stop-address=0x4e08b0 \
  ...libiceage.so                                          # dispatch 165acb4, borne 0x73
llvm-objdump -d --start-address=0x4efee0 --stop-address=0x4eff00 \
  ...libiceage.so                                          # queue 5e0850 (b 4e06d8 + retour)
llvm-objdump -d --start-address=0x397640 --stop-address=0x3979d0 \
  ...libiceage.so                                          # ouvreur : drapeau 0x17a0, liste 0x238
llvm-objdump -d --start-address=0x3bceb0 --stop-address=0x3bcf50 \
  ...libiceage.so                                          # fermeur : retrait de la liste active
llvm-objdump -d --start-address=0x45e5c0 --stop-address=0x45e820 \
  ...libiceage.so                                          # boucle de fiches et bras génériques
llvm-objdump -d --start-address=0x5d8410 --stop-address=0x5d8440 \
  ...libiceage.so                                          # ouvreur de P=31
llvm-objdump -d --start-address=0x5de340 --stop-address=0x5de480 \
  ...libiceage.so                                          # ouvreur + fiches de P=50
llvm-objdump -d --start-address=0x580be0 --stop-address=0x580c20 \
  ...libiceage.so                                          # ouvreur de P=54
sha256sum /home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so
# -> 4b3b342b8ac7350ce78d8792362a09612e9d563811ea0a4fa003cbbe7f94d037

# Tests client et outillage
bash tools/agent.sh env cargo test --locked -p reborn-app ui_reborn::tests
# -> 14 passed; 0 failed
./dev build                                                # -> rc=0
./dev smoke                                                # -> rc=0, 120 frames, mode 0, 1280x720
./dev agent check                                          # -> rc=0 (128 tests app + workspace + 143 Python)
```

## 7. Échecs, limites et prochaine vérification

- **Aucun blocage de prérequis** : C35 et C72 sont intégrées sur la base.
- **Limite de méthode** : l'analyse statique établit les cibles de dispatch,
  les préparations et les appelants, mais **ne prouve pas** le rendu ni le
  parcours réel. Les 21 identifiants restent sans comparaison 1:1.
- **Découverte principale** : « sans bras de dessin » (table `0x1659640`) ne
  signifie pas « écran vide » ; le rendu des panneaux peut passer par les bras
  génériques de fiches de la boucle `45e5c0`–`45e798`. La classification C21
  « rôle inconnu » reste donc valable, mais l'hypothèse « jamais dessiné »
  n'est pas démontrée pour les 3 identifiants ouverts (31, 50, 54) ni pour les
  porteurs de préparation (15, 16, 87).
- **Hypothèses laissées ouvertes** : 15/16 variantes de la famille alertes
  (fermées avec 17) ; 31 lié à l'intro Scrat ; 50 lié à une séquence
  intro/NIS ; 54 lié à l'éclosion/naissance. Aucune destination ni fenêtre
  n'a été créée sur ces suppositions.
- **Réserves** : le fermeur de P=54 n'apparaît pas dans les immédiats ; à
  confirmer en dynamique (fermeure par liste ou par identifiant calculé).
- **Correction documentaire** : `research/64-ui-panneaux.md` §3 liste les 21
  identifiants comme « sans bras de dessin » (exact) et §8 demande leur
  identification par les appelants de `497640` : ce rapport fournit ces
  appelants (31, 50, 54) et la deuxième table (`0x165acb4`). `research/`
  n'est pas modifié (périmètre interdit) ; le coordinateur pourra ouvrir une
  correction documentaire dédiée.
- **Prochaine vérification** (fiche fille [C74-01](tasks/ui/suites/C74-01.md)) :
  sur profil isolé, capturer P=31, P=50 et P=54 après leur ouverture réelle,
  vérifier l'absence d'écran vide et la fermeure (Échap/tactile), puis
  rejouer le protocole C35 (résolution native, langue, progression, instant)
  pour obtenir des verdicts 1:1. Pour 15, 16, 87 et les 13 non référencés,
  aucun parcours n'est connaissable en dynamique sans trace d'exécution
  supplémentaire (point d'arrêt sur `497640` avec argument `w1`).

## 8. Fichiers livrés

- `docs/progress/ui-c74.md` (ce rapport).
- `docs/progress/tasks/ui/suites/C74-01.md` (fiche fille).
