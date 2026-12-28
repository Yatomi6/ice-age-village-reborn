# SRC08 — Sources des amis et des visites

Enquête et recette, base `76fc0bb4116340028b8e16974102859d60fd61c1`, branche
`agent/ui-lot-src08-geo01-qst01`, worktree
`/home/yatomi/code/perso/ice-age-village-reborn-agents/ui-lot-src08-geo01-qst01`
(28 décembre 2026).

**Périmètre** — lecture seule de `crates/reborn-app/src/scene_ui.rs`,
`crates/reborn-app/src/main.rs`, `crates/reborn-app/src/ui_menu.rs`. Lectures
complémentaires (sans écriture) pour tracer les appelants :
`crates/reborn-app/src/ui_shop.rs`, `crates/reborn-core/src/simulation.rs`,
`crates/reborn-core/src/quests.rs`, `crates/reborn-formats/src/xor32.rs`,
`crates/reborn-formats/src/quests.rs`, `crates/reborn-render/src/scenes/catalog.rs`,
`packaging/android/AndroidManifest.xml`. Aucun code Rust, manifeste, CI, board,
`PROGRESS.md` ni fiche existante modifié. Aucune session Ghidra, aucune capture,
aucune comparaison d'image, aucune donnée propriétaire recopiée.

Livrable : cette note.

---

## 1. Décisions et méthode

- **D1 — Trois classes disjointes.** *Action locale* = ce que le client Reborn
  fait déjà sans service. *Écran manquant* = panneau ou fenêtre de l'original
  sans équivalent atteignable dans le client. *Service absent* = dépendance
  réseau, compte ou plateforme hors client.
- **D2 — Une source absente laisse le point ouvert.** La cible réelle du
  callback social `493de0` (note 64 §4 : « non résolu ici ») reste inconnue ;
  aucune équivalence avec les succès n'est affirmée (note 75 § Amis et
  visites : « la redirection locale vers les succès ne prouve aucune
  équivalence »).
- **D3 — Aucun contact réel.** Aucune requête, aucun compte, aucun ami fictif
  n'est créé ; la note décrit uniquement les sources lisibles dans le dépôt.
- **D4 — Confiance.** *élevée* = lue dans le code ou le manifeste du dépôt ;
  *moyenne* = note décodée (64/65/68) ou faisceau d'indices ; *inconnue* = pas
  de preuve.

---

## 2. Fichiers lus

| Chemin | Usage |
|---|---|
| `AGENTS.md`, `crates/reborn-app/AGENTS.md` | règles, périmètre, tests |
| `docs/developpement.md`, `docs/orchestration.md` | point d'entrée, remise |
| `docs/progress/board.md`, `docs/progress/tasks/ui/COORDINATION.md` | file active, réservations |
| `docs/progress/tasks/ui-src08.md`, `docs/progress/tasks/ui/{C65,C66}.md` | fiche, périmètre C65/C66 relu |
| `research/75-audit-dossiers-ui.md`, `research/64-ui-panneaux.md`, `research/65-ui-socle.md` | bilan des sources, carte `P`, socle |
| `research/63-hud-code.md`, `research/68-hud-1to1.md` | HUD `P=0`, colonne d'actions, tiroirs |
| `research/06-xor32.md`, `research/12-quests.md`, `research/23-quest-rewards.md`, `research/61-suivi-taches-quetes.md` | sauvegarde `IceAgeFriends`, kinds de tâches sociaux |
| `crates/reborn-app/src/scene_ui.rs` | `HUD_ACTIONS`, `village_controls`, `village_hit`, `layout` |
| `crates/reborn-app/src/main.rs` | `Panel`, `SHOP_CATEGORY_KEYS`, `stage_save_blocks`, boucle de jeu |
| `crates/reborn-app/src/ui_menu.rs` | `MenuOutcome`, `outcome`, `activate` (aucune fiche sociale) |
| `packaging/android/AndroidManifest.xml` | permissions demandées par la cible Android |

Aucun fichier d'asset, de cache, de `.LANG`, de sauvegarde ni de capture n'a été
ouvert.

---

## 3. Commandes réellement exécutées

| Commande | Résultat |
|---|---|
| `git status -sb` | `## agent/ui-lot-src08-geo01-qst01`, arbre propre avant remise |
| `./dev agent conflicts --mine` | `0 shared path(s)` |
| `bash tools/agent.sh env cargo test --locked -p reborn-app` | `test result: ok. 265 passed; 0 failed; 1 ignored` |
| `grep -rn -i "friend\|neighbor\|neighbour\|visit\|invite" crates/` | 1 libellé de catégorie boutique (`main.rs:1394`), 7 `TaskKind` sociaux (`reborn-formats/src/quests.rs`), 1 commentaire `IceAgeFriends` (`xor32.rs`) |
| `grep -rn "TcpStream\|reqwest\|ureq\|http://\|https://" crates/` | 1 seul site, `reborn-render/src/svg.rs:120` (espace de noms XML SVG) |
| `grep -rn "IceAgeFriends" crates/ tools/ docs/ research/` | aucune lecture ni écriture ; seul le commentaire de test `xor32.rs:116` et la note 06 |

Aucun test ajouté ni modifié (périmètre lecture seule) : la suite existante
prouve seulement que le périmètre lu compile et reste vert.

---

## 4. Table entrée → destination → données → permissions → retour

| Entrée | Appelant (site) | Destination réelle du client | Données disponibles | Permissions | Retour / sortie |
|---|---|---|---|---|---|
| Bouton HUD `i=99` `MessageHUD_Tools_Social` (icône 99/fr48, boîte 850,359 99×88 ; libellé 100, 858,432 82×19) | `scene_ui::village_controls` l. 132 (`HUD_ACTIONS[3]`), `scene_ui::village_hit` l. 148 | `Action::Open(Screen::Achievements)` → `Panel::Achievements` → `ui_achievements::draw_achievements_page` (`main.rs:5550`) | table `21_005` + bloc `IceAgeNewAchievements` (`main.rs:2570-2590`, `3219`) | aucune | bouton/Échap referme le panneau ; `Tab` change le filtre (`main.rs:4660`) |
| Callback décodé du même bouton | `493de0` (note 64 §4) | inconnu : la note 64 dit seulement « ferme les tiroirs, chemin `4e590c` non résolu » | — | — | **inconnu** (point ouvert) |
| Fiche 6 de `P=12` / onglet 6 de la boutique `Mainstore_category_social` | `SHOP_CATEGORY_KEYS` (`main.rs:1394`) → onglet boutique | catégorie d'**achat** (repli anglais « Friends ») ; contenu piloté par `21_002`/`21_001` | tables boutique uniquement | aucune | onglet standard de `ui_shop`, `Échap` ferme |
| Quêtes `kind` 6, 8, 25, 27, 32, 33, 47 (visiter un ami, Scrat chez un voisin, aimer un village voisin, village de Scrat, ajouter un ami, se faire des amis, arbres à damans d'amis) | `QuestLog` (`reborn-core/src/quests.rs`) ; table des kinds `research/61` §Tableau | aucun déclencheur : « pas d'événement social dans `Simulation` » (`research/61`, lignes 6/8/25/27/32/33/47) | `TaskDef` (table `21_004`) et `IceAgeQuestStatuses` | aucune | la tâche reste à faire indéfiniment : compteur du HUD et entrée GOALS non satisfaits |
| `P=57` Invitation voisin (`MessageInviteNeighbor`, `Network_WorldMap_VisitNPC`, note 64 §3) | aucune route client (`ui_reborn::Window`, `Panel`, `HUD_ACTIONS` : 0 occurrence) | **écran manquant** | `.LANG` non lu par le client pour cette clé | — | — |
| `P=18` communauté/Gameloft, `P=28` messages, `P=45` SNS, `P=59…64` cloud, `P=82`, `P=83` (`MessageSend`, note 64 §3) | aucune route client (`research/ui-src05.md` §6 E10) | **écrans manquants** | — | — | — |
| `P=44`/`P=57` carte du monde (`Network_WorldMap_*`) | `Screen::WorldMap` non atteint (note 65 §2, dernier tableau) | **écran manquant** | — | — | — |

---

## 5. Constats détaillés

Format : entrée · appelant · fonction · origine de la donnée · état attendu ·
résultat mesuré · confiance.

| # | Constat | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|---|---|
| F1 | Le bouton Social du HUD ouvre les succès | clic HUD `i=99` | `scene_ui::village_hit` → `village_controls` (`HUD_ACTIONS[3]`) | `Action::Open(Screen::Achievements)` | `21_005`, `IceAgeNewAchievements` | destination sociale (`493de0`), non établie par la note 64 | panneau **Succès** affiché ; cible sociale jamais atteinte | élevée (client) / inconnue (cible) |
| F2 | Libellé social utilisé pour un écran de succès | idem | `scene_ui::HUD_ACTIONS` l. 116 | `Screen::Achievements` | `.LANG` `MessageHUD_Tools_Social` | libellé du bouton = écran ouvert | libellé correct, écran différent | élevée |
| F3 | Aucune source locale d'amis | ouverture de tout écran | `main.rs` `stage_save_blocks` l. 2578-2590, chargement l. 3197-3219 | lecture/écriture `IceAge*` | sauvegarde `IceAgeFriends` (en-tête `AREV`, entrées `"scrat" "Scrat"`, note 06 §Vérifications) | lire la liste d'amis si elle existe | `IceAgeFriends` n'est **ni lu ni écrit** : 0 occurrence hors commentaire de test `xor32.rs:116` | élevée (absence) / inconnue (format complet du bloc) |
| F4 | Aucun service social ni réseau | — | — | — | — | requête ou compte | aucun socket/HTTP dans les crates (`grep` : 1 site, `svg.rs:120` XML) ; `AndroidManifest.xml` ne déclare **aucune permission**, pas même `INTERNET` | élevée |
| F5 | Étapes de quête sociales inertes | progression de quête | `Simulation` (`reborn-core/src/simulation.rs`, `quests.rs`) | `QuestLog::on_increment_event` / `on_absolute_event` non appelés pour 6/8/25/27/32/33/47 | `21_004` (`TaskDef::kind`) | progression sur un événement social | aucun événement social n'existe : les kinds 6, 8, 25, 27, 32, 33, 47 ne sont jamais branchés (`research/61` §Tableau) ; `kind` 33 n'a ni compteur d'amis ni source | élevée (client) |
| F6 | `P=12` n'offre aucune entrée sociale | menu pause `P=12` | `ui_menu::outcome` l. 211-225, `activate` l. 636-654 | `MenuOutcome::Unavailable` | `.LANG`/`P=12` | aucune fiche sociale | aucune fiche de `P=12` ne concerne les amis : seules 3/4/5/6/7/10/11/12/13 existent, toutes hors social | élevée |
| F7 | Visite de village impossible | village | `main.rs` boucle village | `world::draw_card`, `Game::objects` | `IceAgeMap` | visiter un village voisin | le client ne charge qu'un seul `IceAgeMap` local ; aucun chemin de visite, aucun état « lecture seule » | élevée (absence) |

---

## 6. Classement demandé : local / écran manquant / service absent

| Classe | Éléments | Preuve |
|---|---|---|
| **Action locale existante** | clic sur `MessageHUD_Tools_Social` → panneau Succès ; onglet boutique `Mainstore_category_social` ; tâches de quête sociales présentes dans les tables mais inertes | `scene_ui.rs:116`, `main.rs:1394`, `research/61` |
| **Écrans manquants** | liste d'amis, visite d'un village voisin, invitation voisin (`P=57`), carte du monde (`P=44`), messages (`P=28`), envoi de message (`P=83`), communauté (`P=18`), connexion SNS (`P=45`), cloud (`P=59…64`) | `research/64` §3, `research/ui-src05.md` §6 E10, `grep` sans appelant |
| **Services absents** | réseau, compte, cloud, SNS/Facebook, amis distants, invitations | aucun code réseau, aucune permission `INTERNET` |

---

## 7. Défauts reproductibles et propriétaires

| # | Défaut | Reproduction minimale | Attendu | Observé | Gravité | Propriétaire |
|---|---|---|---|---|---|---|
| D1 | Le bouton Social du HUD ouvre les succès | village, tiroir outils (`STUFF`) ouvert, clic sur l'icône 4 (boîte logique 850,359 99×88) | destination sociale décodée | panneau Succès, libellé `MessageHUD_Tools_Social` | moyenne | C65/SOC01 (cible à trancher), intégrateur pour `main.rs` |
| D2 | Aucune source d'amis locale | ouvrir `IceAgeFriends` du profil, lancer le client | liste d'amis lue | bloc ignoré (ni lu ni écrit) | moyenne | C65/SOC01 (format du bloc au-delà de l'en-tête non décodé) |
| D3 | Quêtes sociales impossibles à terminer | quête active dont une tâche est de kind 6/8/25/27/32/33/47 | progression de l'étape | tâche à jamais restante : le compteur du HUD et l'entrée GOALS restent bloqués | moyenne | QST (cœur de quête) ; source d'événement absente (D4) |
| D4 | Aucun événement social dans `Simulation` | placer/récolter/adopter | événement social émis | aucun | moyenne | C65/SOC01 + QST |
| D5 | Aucun écran de visite ni de liste d'amis | parcours complet clavier/souris | écran de visite en lecture seule | rien n'est atteignable | moyenne | C65 (carte/visites), SOC01, SOC02 |

---

## 8. Branchement attendu côté intégrateur (`main.rs`)

Aucun branchement n'est demandé pour ce lot (enquête seule). Si le coordinateur
veut rendre l'entrée sociale honnête avant que la cible soit établie, le site
est unique :

- **Site d'appel** : `crates/reborn-app/src/scene_ui.rs` l. 116,
  `HUD_ACTIONS[3] = ("MessageHUD_Tools_Social", Screen::Achievements)`.
- **Fonction attendue** : aucune nouvelle fonction ; le remplacement devrait
  pointer une route sociale réelle, ce qui suppose D2 (source d'amis) et D5
  (écran) livrés. Tant que la cible `493de0` est inconnue, toute substitution
  serait une équivalence non prouvée (note 75).
- **Test attendu** : dans `scene_ui.rs`, un test qui vérifie que
  `HUD_ACTIONS[3]` ne partage pas la cible d'un écran sans rapport
  (`assert_ne!(HUD_ACTIONS[3].1, Screen::Achievements)`), une fois la cible
  remplacée. Ce test **échouerait aujourd'hui** : il documente le trou, il n'est
  pas ajouté (périmètre lecture seule).

---

## 9. Limites

- Aucune exécution graphique, aucun profil réel, aucune capture : les
  « résultats mesurés » sont lus dans le code et confirmés par la suite
  `reborn-app` (265 passés).
- La cible réelle du callback social `493de0` reste inconnue (note 64 §4 non
  résolue) : la note ne tranche pas entre « écran dédié », « onglet » ou
  « simple fermeture des tiroirs ».
- Le format du bloc `IceAgeFriends` au-delà de l'en-tête `AREV` et des chaînes
  d'exemple n'est pas décodé ; aucune structure d'entrée d'ami n'est proposée.
- Les ressources `.LANG` sociales (`MessageInviteNeighbor`, `Network_WorldMap_*`,
  `SNS_*`, `Cloud_*`) n'ont pas été lues dans le cache local : leur présence
  est supposée par la note 64, pas vérifiée ici.
- Les notes 64/65 restent la seule source des rôles `P` ; cet audit ne rouvre
  aucun projet Ghidra et ne mesure ni géométrie ni rendu.

---

## 10. Prochain contrôle

1. C65/SOC01 : trancher la cible du callback `493de0` (source hors Ghidra à
   trouver dans les notes ou par un essai local sur le client original), puis
   décider entre écran social et bandeau d'indisponibilité localisé.
2. SOC01 : décoder la structure de `IceAgeFriends` (au-delà de `AREV`) et
   exposer une liste d'amis en lecture seule dans `reborn-core`, sans réseau.
3. QST (intégrateur) : après D4, brancher les kinds 6, 8, 25, 27, 32, 33, 47
   sur un événement local (visite simulée, `MakeFriends` = nombre d'entrées
   lues dans `IceAgeFriends`), sinon masquer ces étapes dans le journal pour
   éviter un compteur de HUD impossible à atteindre.
4. Vérifier au clavier le parcours HUD → `STUFF` → icône 4 et consigner la
   cible réellement obtenue après correction.
