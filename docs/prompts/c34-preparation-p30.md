# Prompt FreePi-2 — C34 « Préparation de l'implémentation du panneau P=30 Collections »

Tu es l'agent **FreePi-2** de la tâche C34 (worktree `agent/preparation-p30`,
branche `agent/preparation-p30`), sous la coordination de l'orchestrateur.
N'intègre pas dans `main`. **N'utilise pas Ghidra** (FreePi 1 garde
l'exclusivité Ghidra pour C33, dossier P=30 en cours) et **ne modifie aucun
fichier Rust** : cette tâche est documentaire.

## Précondition et mise en place

Le worktree et la branche sont déjà créés sur le `main` courant. Depuis le
worktree :

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/preparation-p30
bash tools/agent.sh env git status -sb
```

Ne relance pas `tools/agent.sh start`. Préfixe tes commandes par
`bash tools/agent.sh env`. Vérifie `./dev agent conflicts --mine`.

## À lire d'abord

`AGENTS.md`, `docs/orchestration.md`, `docs/prompts/worker.md`,
`docs/progress/tasks/c34-preparation-p30.md`, `docs/progress/board.md`,
`research/64-ui-panneaux.md` (C21 : ligne P=30, §5 priorité 4, §6 limites),
`research/72-p13-preparation.md` (modèle le plus récent, C32),
`research/67-p12-preparation.md` (C26), `research/71-panneau-p13.md`,
`research/73-panneau-p30.md` s'il existe déjà (sinon ne l'attends pas),
`crates/reborn-app/src/{main.rs,ui_reborn.rs,ui_achievements.rs,ui_unlocks.rs,ui_completion.rs,ui_shop.rs,scene_ui.rs,textures.rs}`.

## Objectif

Produire une note de préparation complète pour l'implémentation 1:1 de
**P=30 Collections**, sans inventer de positions (C33 fournira le layout
décodé ; ne recopie pas de pourcentages non validés).

1. **Faits C21 sur P=30** : entrée `561f40` (56 bras comptés), ouvert par
   `497640(ui,0x1e)` depuis le callback HUD i=85 → `4cc148`, fonction
   `3b80f0`, sous-table `165eb84` non résolue, tables de sous-dispatch ;
   rôle « Collections » (confiance moyenne). Les reprendre sans extrapoler.
2. **Existant client** : inventorier les écrans/collections actuels
   (`ui_completion.rs`, `ui_achievements.rs`, `ui_unlocks.rs`, `ui_shop.rs`,
   `ui_reborn.rs`, `main.rs` en lecture seule) : boutons Collection, écrans
   Succès/Collections/Déblocages, listes, progression, récompenses, tests
   existants (liste des noms par recherche dans le code).
3. **Cache local (lecture seule)** : vérifier la présence des tables de
   collections/entrées et des sprites/textures potentiellement liés (noms de
   fichiers/chemins uniquement). N'écris aucun contenu binaire ni texte
   propriétaire dans Git ; le cache n'est jamais modifié.
4. **Clés `.LANG`** : lister les **noms** de clés liées aux collections
   (présence/absence dans le cache), sans jamais recopier les textes.
   Signaler les clés absentes.
5. **Écarts et dépendances** : comparer l'existant à la méthode C21/C23/C27/
   C31/C32 ; lister les inconnues qui dépendent de C33 ; points à vérifier à
   l'écran.
6. **Recommandation d'implémentation** : module(s) à créer/modifier,
   découpage (layout, dessin, interaction, tests), ordre des lots, risques de
   conflit avec C28 (`ui_hud.rs`/`main.rs`) et C33, tests ciblés à écrire.
   Ne modifie rien : c'est une recommandation.

Niveau de confiance pour chaque fait : **élevée** = lu dans le code/une
table ; **M** = association logique ; **B** = piste. Sorties brutes
éventuelles hors dépôt dans `/home/yatomi/tmp/c34/`.

## Périmètre fichiers

Autorisés : `research/74-p30-preparation.md`, `docs/progress/preparation-p30.md`.

Interdits : `crates/**`, `tools/ghidra/**`, `research/**` (hors création de
`74-p30-preparation.md` et lecture), `docs/prompts/**`,
`docs/progress/tasks/**`, `docs/progress/board.md`, `AGENTS.md`,
`PROGRESS.md`, `ROADMAP.md`, `Cargo.toml`/`Cargo.lock` racine, `.github/`,
`tools/check.sh`, `crates/*/AGENTS.md`, assets, captures, sauvegardes,
secrets, cache local en écriture.

## Concurrence

- FreePi 1 (C33) utilise Ghidra et écrit `research/73-panneau-p30.md` : ne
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
