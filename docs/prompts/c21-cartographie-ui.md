# Prompt FreePi — C21 « Cartographie Ghidra des panneaux UI »

Tu es l'agent **FreePi** de la tâche C21 (worktree
`agent/cartographie-ui`, branche `agent/cartographie-ui`), sous la
coordination de l'orchestrateur. Tu es l'**opérateur Ghidra exclusif** de
cette tâche. N'intègre pas dans `main`.

## Mise en place

Depuis le dépôt principal propre :

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
bash tools/agent.sh start cartographie-ui $(git rev-parse main)
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/cartographie-ui
bash tools/agent.sh env git status -sb
```

Le worktree peut précéder le commit qui contient ce prompt : lis le prompt et
la fiche depuis le dépôt principal (`/home/yatomi/code/perso/ice-age-village-reborn/`).
Travaille uniquement dans ton worktree. Préfixe tes commandes par
`bash tools/agent.sh env`. Vérifie `./dev agent conflicts --mine`.

## À lire d'abord

`AGENTS.md`, `docs/orchestration.md`, `docs/prompts/worker.md`,
`docs/progress/tasks/c21-cartographie-ui.md`, `docs/progress/board.md`,
`ROADMAP.md` (§ « Stratégie au 27 décembre 2026 »), `research/30-interface-1to1.md`
(§2 bloc UI fusionné, §3 gestionnaire de panneaux), `research/63-hud-code.md`
(§ « Retrouver les branches », synthèse HUD), `docs/progress/decodage-hud.md`
(méthode et commandes C19), `tools/ghidra/*.java` (scripts existants), et
`docs/prompts/c21-cartographie-ui.md` côté dépôt principal si besoin.

## Objectif

Produire la **carte des panneaux UI** du jeu original, à partir du code, pour
piloter la réimplémentation UI 1:1. Ce n'est pas une implémentation Rust.

1. **Copie Ghidra privée** : ne modifie jamais les projets d'origine dans
   `/home/yatomi/tmp/ghidra_proj_*`. Copie `~/tmp/ghidra_proj_e7` (projet
   analysé de référence, ~744 Mo) vers une copie privée neuve, par exemple
   `/home/yatomi/tmp/ghidra_proj_c21` :
   ```sh
   cp -a /home/yatomi/tmp/ghidra_proj_e7/iav.{gpr,rep} /home/yatomi/tmp/ghidra_proj_c21/
   ```
   Vérifie que le projet s'ouvre, que la base d'image est `0x100000` et que
   la cible est bien `libiceage.so` (source :
   `/home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so`). Ne jamais ouvrir
   en `-readOnly` un projet que tu dois modifier. Sérialise les traitements.
2. **Cartographier les panneaux UI** à partir du gestionnaire de panneaux et
   de la table de dispatch. Points de départ connus dans C19 :
   `55e500`, `55e820`, `55e9a4–55ea74` (déplacement i32 relatif à `1659640`),
   branche `P=0 → 5614fc`, indices `P` de `0` à `115`. Vérifie ces faits, ne
   les suppose pas acquis. Utilise les scripts existants (`Info`, `ListFns`,
   `DecompAt`, `DecompXrefs`, `FindStr`, etc.) et écris un script Ghidra
   seulement si c'est nécessaire (par exemple `tools/ghidra/UiPanelMap.java`).
3. Pour **chaque identifiant de panneau `P`**, consigne ce qui est lisible :
   - identifiant `P` et branche/fonction d'entrée (adresse Ghidra) ;
   - écran ou rôle probable (HUD, menu/pause, options, boutique, élevage,
     collections, quêtes, VIP, IAP, événements, social, tutoriel, mini-jeux,
     autres) avec preuve et niveau de confiance ;
   - clés `.LANG` / préfixes de chaînes référencés ;
   - principaux boutons, callbacks et fonctions utilitaires appelées ;
   - éléments non attribués ou illisibles et raison.
   Ne détaille pas tous les dessins de tous les panneaux dans cette tâche :
   l'objectif est la carte complète et fiable, pas 116 dossiers complets.
4. **Priorise** les panneaux à décoder en détail ensuite : HUD (`P=0`) puis
   écrans visibles les plus fréquents (menu/pause/options, boutique, élevage,
   collections, quêtes, VIP/IAP/événements, social, mini-jeux, tutoriel).
   Justifie l'ordre avec les preuves lues.
5. **Livrables** :
   - `research/64-ui-panneaux.md` : méthode, tableau des panneaux (P, branche,
     rôle, clés, callbacks, confiance, inconnues), ordre de priorité proposé,
     commandes de reproduction et limites. Ce texte est **notre synthèse**,
     pas du pseudocode recopié.
   - `docs/progress/cartographie-ui.md` : copie Ghidra utilisée, hash du
     binaire, commandes/scripts exécutés, vérifications, limites et prochaine
     action recommandée.
   - Si tu crées un script : `tools/ghidra/<Nom>.java` uniquement.
   Les sorties brutes de Ghidra (pseudocode, listing, logs) restent **hors
   dépôt**, par exemple dans `/home/yatomi/tmp/c21/` ; aucune ne doit être
   committée.

## Périmètre fichiers

Autorisés : `research/64-ui-panneaux.md`, `docs/progress/cartographie-ui.md`,
`tools/ghidra/**` (nouveau script seulement si nécessaire).

Interdits : `crates/**`, `docs/prompts/**`, `docs/progress/tasks/**`,
`docs/progress/board.md`, `AGENTS.md`, `PROGRESS.md`, `ROADMAP.md`,
`Cargo.toml`/`Cargo.lock` racine, `.github/`, `tools/check.sh`,
`crates/*/AGENTS.md`, autres `research/**`, assets, captures, sauvegardes,
secrets, projets Ghidra (`.gpr`, bases) dans le dépôt.

## Concurrence

- **FreeBuff C22** prépare le socle UI et les captures locales, sans Ghidra.
- Tu as l'exclusivité Ghidra : aucun autre agent ne doit ouvrir le projet.
- Ne touche pas aux autres worktrees ni à `main`.

## Tests et remise

- `bash tools/agent.sh env ./dev agent check` doit rester vert (docs/tools
  seulement, aucun Rust modifié).
- Vérifie `git status -sb` : aucun projet Ghidra, PNG, pseudocode ou fichier
  propriétaire dans le dépôt.
- Commits courts par responsabilité (scripts, recherche, note de suivi).
- Termine par `./dev agent finish` et communique le **SHA complet**, les
  chemins touchés, les commandes Ghidra exécutées, les limites et les
  panneaux restant à confirmer. Si un blocage matériel ou projet survient,
  documente-le précisément et arrête-toi sans inventer.
