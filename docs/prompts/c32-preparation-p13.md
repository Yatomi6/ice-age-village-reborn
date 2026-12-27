# Prompt agy — C32 « Préparation de l'implémentation du panneau P=13 Boutique »

Tu es l'agent **agy** de la tâche C32 (worktree `agent/preparation-p13`,
branche `agent/preparation-p13`), sous la coordination de l'orchestrateur.
N'intègre pas dans `main`. **N'utilise pas Ghidra** (FreePi l'utilise pour
C31) et **ne modifie aucun fichier Rust** : cette tâche est documentaire.

## Précondition et mise en place

Le worktree et la branche sont déjà créés sur le `main` courant. Depuis le
worktree :

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/preparation-p13
bash tools/agent.sh env git status -sb
```

Ne relance pas `tools/agent.sh start`. Préfixe tes commandes par
`bash tools/agent.sh env`. Vérifie `./dev agent conflicts --mine`.

## À lire d'abord

`AGENTS.md`, `docs/orchestration.md`, `docs/prompts/worker.md`,
`docs/progress/tasks/c32-preparation-p13.md`, `docs/progress/board.md`,
`research/64-ui-panneaux.md` (C21 : P=13 ligne du tableau et §5),
`research/67-p12-preparation.md` (modèle de note de préparation C26),
`research/66-panneau-ui.md` (structure d'un dossier de panneau),
`research/68-hud-1to1.md` (méthode des fiches/ressources du cache),
`research/71-panneau-p13.md` s'il existe déjà (sinon ne l'attends pas),
`crates/reborn-app/src/ui_shop.rs`, `ui_reborn.rs`, `scene_ui.rs`,
`main.rs` (lecture seule), `textures.rs`, `docs/design/*`.

## Objectif

Produire une note de préparation complète pour l'implémentation 1:1 de
**P=13 Boutique**, sans inventer de valeurs de layout (C31 fournira les
positions décodées ; ne recopie pas de pourcentages non validés).

1. **Existant client** : inventorier `ui_shop.rs` et son câblage (écran,
   onglets/catégories, boutons, achat, inventaire lié), ce qui est déjà
   conforme, ce qui est provisoire, ce qui manque ; relever les tests
   existants (`cargo test -p reborn-app --locked` en lecture seule n'est pas
   obligatoire, mais tu peux lister les noms de tests par recherche dans le
   code).
2. **Cache local (lecture seule)** : vérifier la présence des tables
   `21_002` et éléments cités par C21 (`61cda4` : `MessagePlace`,
   `ani_sloth`, `deco_sign` ; appels `6e1844`/`6e17c8`), sans rien modifier
   ni committer. Vérifier les sprites/textures du cache potentiellement
   liés à la boutique (noms de fichiers uniquement, chemins de cache).
   N'écris aucun contenu binaire ni texte propriétaire dans Git.
3. **Clés `.LANG`** : lister les **noms** de clés liées à la boutique
   (présence/absence dans le cache, index éventuel), sans jamais recopier
   les textes. Signaler les clés absentes comme C24/C30 l'ont fait.
4. **Écarts et dépendances** : comparer l'existant à ce que C21/C23/C27
   établissent pour la méthode (repère logique, sprites, ordre de dessin,
   hitboxes, états, callbacks, cibles) ; lister les inconnues qui dépendent
   de C31 (`research/71-panneau-p13.md`) ; indiquer ce que
   l'implémentation devra vérifier à l'écran.
5. **Recommandation d'implémentation** : module(s) à créer/modifier,
   découpage proposé (layout, dessin, interaction, tests), ordre des lots,
   risques de conflit avec `ui_hud.rs`/`main.rs` (C28), tests ciblés à
   écrire. Ne modifie rien : c'est une recommandation.

Niveau de confiance pour chaque fait : **élevée** = lu dans le code/une
table ; **M** = association logique ; **B** = piste.

## Périmètre fichiers

Autorisés : `research/72-p13-preparation.md`, `docs/progress/preparation-p13.md`.

Interdits : `crates/**`, `tools/ghidra/**`, `research/**` (hors création de
`72-p13-preparation.md` et lecture), `docs/prompts/**`,
`docs/progress/tasks/**`, `docs/progress/board.md`, `AGENTS.md`,
`PROGRESS.md`, `ROADMAP.md`, `Cargo.toml`/`Cargo.lock` racine, `.github/`,
`tools/check.sh`, `crates/*/AGENTS.md`, assets, captures, sauvegardes,
secrets, cache local en écriture.

## Concurrence

- FreePi (C31) utilise Ghidra et écrit `research/71-panneau-p13.md` : ne
  l'ouvre pas en écriture, ne touche pas `tools/ghidra/**`.
- FreeBuff (C28) écrit `ui_hud.rs`/`main.rs` : n'y touche pas.
- Ne touche pas aux autres worktrees ni à `main`.

## Tests et remise

- `bash tools/agent.sh env ./dev agent check` doit rester vert (aucun Rust
  modifié).
- `git status -sb` propre : aucun contenu propriétaire, capture, `.LANG`,
  binaire ou secret dans le dépôt.
- Commits courts par responsabilité (préparation, note).
- Termine par un commit propre et communique le **SHA complet**, les chemins
  touchés, les commandes exécutées, les limites et ce que l'implémentation
  devra vérifier à l'écran.
