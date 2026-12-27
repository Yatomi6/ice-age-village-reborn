# Prompt FreeBuff — C30 « Contrôle et finition du panneau P=12 (C24) »

Tu es l'agent **FreeBuff** de la tâche C30 (worktree `agent/p12-controle`,
branche `agent/p12-controle`), sous la coordination de l'orchestrateur.
N'intègre pas dans `main`. **N'utilise pas Ghidra** : FreePi garde
l'exclusivité Ghidra pour C27 (HUD 1:1) en cours.

## Pourquoi cette tâche

C24 a implémenté le panneau P=12 Menu/pause (`ui_menu.rs`) à partir du
dossier C23 (`research/66-panneau-ui.md`). Le code n'a jamais été regardé à
l'écran. En attendant C27 (qui bloquera ensuite C28 sur le HUD), FreeBuff
vérifie le panneau P=12, corrige les défauts visibles et complète les tests.
Le propriétaire testera lui-même l'application ensuite.

## Précondition et mise en place

Le worktree et la branche sont créés par l'orchestrateur avant lancement, sur
le `main` courant (après C24). Depuis le worktree :

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/p12-controle
bash tools/agent.sh env git status -sb
```

Ne relance pas `tools/agent.sh start`. Préfixe tes commandes par
`bash tools/agent.sh env`. Vérifie `./dev agent conflicts --mine`.

## À lire d'abord

`AGENTS.md`, `crates/reborn-app/AGENTS.md`, `docs/orchestration.md`,
`docs/prompts/worker.md`, `docs/progress/tasks/c30-p12-controle.md`,
`docs/progress/board.md`, `research/66-panneau-ui.md` (dossier C23),
`research/65-ui-socle.md`, `docs/progress/panneau-ui-1.md` (note C24),
`crates/reborn-app/src/ui_menu.rs`, `main.rs`, `scene_ui.rs`,
`ui_reborn.rs`, `ui_hud.rs`.

## Objectif

Vérifier et finir le panneau P=12 sans en changer le périmètre.

1. **Contrôle à l'écran** : construis la release et lance le client sur un
   écran virtuel (`xvfb-run` ou équivalent) avec `~/iav-cache` en lecture
   seule et un profil isolé dans `/home/yatomi/tmp/c30/`. Ouvre P=12
   (vérifie le chemin réel : touche Échap ou entrée menu) et prends des
   captures **hors dépôt** (`/home/yatomi/tmp/c30/`) en 938×522 et 1280×720
   au moins. Si c'est impossible, dis-le clairement et fais au minimum un
   rendu hors écran ou un test de dessin.
2. **Comparaison avec le dossier C23** : pour chaque fiche bouton `0…13` et
   chaque libellé `27…37` visible, vérifie boîte, centre, hitbox, police,
   couleur, ombre, ordre de dessin, états survol/appui/focus et visibilité
   contre `research/66-panneau-ui.md`. Note les écarts exacts.
3. **Correctifs ciblés** : corrige dans `ui_menu.rs` les défauts visibles ou
   contraires au dossier (débordements, chevauchements, textes coupés,
   hitbox fausse, clic mort, état figé, double son). Ne change pas la
   disposition de repli pour inventer des positions : les fiches réelles
   `UI+1190[12]`/`UI+11b0[12]` restent « à confirmer » (C23 §12).
   `main.rs`/`scene_ui.rs` : uniquement le câblage minimal strictement
   nécessaire.
4. **Tests** : ajoute ou ajuste des tests ciblés dans `ui_menu.rs` (boîtes
   et hitboxes, clés `.LANG`, textes absents du cache masqués, visibilités
   consent/DLC, états, navigation clavier, `activate` par cible, absence de
   chaîne brute). Exécute `bash tools/agent.sh env cargo test -p reborn-app
   --locked` puis `bash tools/agent.sh env ./dev agent check`.
5. **Note de suivi** : `docs/progress/p12-controle.md` et, si le contrôle
   produit des faits utiles, `research/70-p12-controle.md` : captures
   locales, écarts constatés, correctifs, tests exécutés, limites et ce que
   le propriétaire doit vérifier à l'écran.

## Interdits

- Aucun contenu propriétaire dans Git : pas de capture, pas de `.LANG`
  recopié, pas de texte brut ; uniquement des noms de clés.
- Ne touche pas `ui_hud.rs` (réservé à C28), `docs/prompts/**`,
  `docs/progress/tasks/**`, `docs/progress/board.md`, `AGENTS.md`,
  `PROGRESS.md`, `ROADMAP.md`, `Cargo.*`, `.github/`.
- Pas de Ghidra, pas de modification du cache local.

## Fin

`./dev agent finish`, puis donne le SHA complet, les fichiers touchés, les
tests exécutés, les captures locales et les limites.
