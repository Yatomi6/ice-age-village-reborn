# Prompt FreeBuff — C24 « Implémenter le premier panneau UI décodé »

Tu es l'agent **FreeBuff** de la tâche C24 (worktree `agent/panneau-ui-1`,
branche `agent/panneau-ui-1`), sous la coordination de l'orchestrateur.
N'intègre pas dans `main`. Tu implémentes en Rust le panneau décrit par le
dossier C23. **N'utilise pas Ghidra** : FreePi en a l'exclusivité pour le
panneau suivant.

## Précondition

Le dossier `research/66-panneau-ui.md` (C23) doit être intégré dans `main`.
Lis-le depuis le worktree. S'il manque, arrête-toi et note le blocage :
n'invente aucune constante de layout ni de logique.

## Mise en place

Le worktree et la branche sont créés par l'orchestrateur avant lancement, sur
le `main` courant (après intégration C23). Depuis le worktree :

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/panneau-ui-1
bash tools/agent.sh env git status -sb
```

Ne relance pas `tools/agent.sh start`. Préfixe tes commandes par
`bash tools/agent.sh env`. Vérifie `./dev agent conflicts --mine`.

## À lire d'abord

`AGENTS.md`, `crates/reborn-app/AGENTS.md`, `docs/orchestration.md`,
`docs/prompts/worker.md`, `docs/progress/tasks/c24-panneau-ui-1.md`,
`docs/progress/board.md`, `ROADMAP.md`, `research/64-ui-panneaux.md` (carte
C21), `research/66-panneau-ui.md` (dossier C23 du panneau cible),
`research/65-ui-socle.md` (conventions C22), `research/63-hud-code.md`,
`docs/progress/socle-ui.md`, et le code UI actuel (`main.rs`,
`scene_ui.rs`, `ui_reborn.rs`, `ui_hud.rs`, le module existant du panneau
cible s'il y en a un).

## Objectif

Remplacer l'écran approximatif du panneau cible par une implémentation
1:1 issue du dossier C23, dans un module dédié.

1. **Module dédié** : utilise le module UI existant du panneau s'il couvre
   déjà cet écran ; sinon crée `crates/reborn-app/src/ui_<nom>.rs` avec un
   nom explicite. Le module contient le layout, le dessin, les hitboxes, les
   callbacks/logique d'affichage du panneau et ses tests. Le kit commun reste
   dans `ui_reborn.rs`.
2. **Constantes sourcées** : chaque boîte, clip, marge, taille, couleur,
   police et clé `.LANG` vient du dossier C23, avec en commentaire l'adresse
   Ghidra et le niveau de confiance. Les libellés viennent uniquement des
   clés `.LANG` du cache. Aucune valeur de gameplay en dur.
3. **Rendu et entrées** : applique l'ordre de dessin, les clips, les textes
   et leur ombre, les états survol/appui/focus/relâchement et les hitboxes
   exactes du dossier. Les clics et le clavier doivent ouvrir les cibles
   décodées. Si une ressource texture/BSPRITE n'est pas appariée dans le
   dossier, utilise le composant/skin actuel et note la limite ; ne devine
   pas un nom de fichier.
4. **Câblage minimal** : dans `main.rs` (et `scene_ui.rs` si nécessaire),
   branche le panneau décodé à la place de l'ancien écran, sans casser les
   autres panneaux (`panel_shown`, `Nursery`, `quest_flow`, `ui_vip`,
   `ui_tutorial`, exclusion de `Vip`/`Events` du dessin `controls`, panneau
   de retour/pile). Si le panneau cible remplace un ancien écran, conserve
   les autres écrans et leurs raccourcis.
5. **Tests et vérification** :
   - ajoute/adapte des tests ciblés dans le module : boîtes et hitboxes dans
     l'écran, textes issus de `.LANG`, états, callbacks/cibles ;
   - `bash tools/agent.sh env cargo test -p reborn-app --locked` ;
   - `bash tools/agent.sh env ./dev agent check` ;
   - si l'environnement le permet, construis la release et lance le client
     sur un écran virtuel avec `~/iav-cache` en lecture seule et un profil
     isolé ; prends des captures **hors dépôt** (`/home/yatomi/tmp/c24/`)
     avant/après. Ne commite aucune capture. Si c'est impossible, dis-le
     clairement.
6. **Note de suivi** : `docs/progress/panneau-ui-1.md` avec le panneau
   implémenté, les fichiers touchés, les tests exécutés, les captures
   locales, les écarts/limites et ce que le propriétaire doit vérifier à
   l'écran.

## Périmètre fichiers

Autorisés : le module UI dédié au panneau cible (nouveau
`crates/reborn-app/src/ui_<nom>.rs` ou module existant du panneau),
`crates/reborn-app/src/main.rs` (câblage minimal),
`crates/reborn-app/src/scene_ui.rs` (câblage/navigation minimal si
nécessaire), `crates/reborn-app/src/ui_reborn.rs` (helpers communs seulement
si strictement nécessaire), `docs/progress/panneau-ui-1.md`, tests dans ces
fichiers.

Interdits : `tools/ghidra/**`, `research/**` (sauf lecture),
`docs/prompts/**`, `docs/progress/tasks/**`, `docs/progress/board.md`,
`AGENTS.md`, `PROGRESS.md`, `ROADMAP.md`, `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `crates/*/AGENTS.md`, `crates/reborn-core/**`,
`crates/reborn-formats/**`, `crates/reborn-render/**` sauf blocage
strictement nécessaire et documenté, `ui_pause.rs`/`ui_tutorial.rs` s'ils
ne sont pas le panneau cible, autres modules UI, assets, captures,
sauvegardes, secrets.

## Concurrence

- **FreePi** peut préparer le dossier Ghidra du panneau suivant ; tu n'ouvres
  pas Ghidra et ne modifies pas `tools/ghidra/**`.
- Ne touche pas aux autres worktrees ni à `main`.
- Un seul écrivain sur `main.rs` : toi dans ce worktree, l'intégrateur sur
  `main`.

## Remise

- Commits courts par responsabilité (module, câblage, tests, note).
- Termine par `./dev agent finish` et communique le **SHA complet**, le
  panneau implémenté, les chemins touchés, les tests exécutés et ce qui n'a
  pas pu être vérifié à l'écran.
