# Prompt FreePi — C31 « Dossier Ghidra du panneau P=13 Boutique »

Tu es l'agent **FreePi** de la tâche C31 (worktree `agent/dossier-p13`, branche
`agent/dossier-p13`), sous la coordination de l'orchestrateur. Tu es
l'**opérateur Ghidra exclusif**. N'intègre pas dans `main`. Ne modifie aucun
fichier Rust.

## Précondition

`research/64-ui-panneaux.md` (C21) et le dossier modèle
`research/66-panneau-ui.md` (C23) sont intégrés dans `main`. Lis-les depuis
le worktree. Si l'un manque, arrête-toi et note le blocage sans inventer.

## Mise en place

Le worktree et la branche sont créés par l'orchestrateur avant lancement, sur
le `main` courant. Depuis le worktree :

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/dossier-p13
bash tools/agent.sh env git status -sb
```

Ne relance pas `tools/agent.sh start`. Préfixe tes commandes par
`bash tools/agent.sh env`. Vérifie `./dev agent conflicts --mine`.

## À lire d'abord

`AGENTS.md`, `docs/orchestration.md`, `docs/prompts/worker.md`,
`docs/progress/tasks/c31-dossier-p13.md`, `docs/progress/board.md`,
`research/64-ui-panneaux.md` (§ tableau et §5 priorités : P=13 est la
priorité 3, ouverte par le bouton Shop), `research/66-panneau-ui.md` (modèle
de dossier complet, méthode), `research/68-hud-1to1.md` (méthode des fiches
et des blocs LZMA du cache local), `research/63-hud-code.md`,
`docs/progress/dossier-panneau-ui.md`, `docs/progress/hud-1to1.md`,
`tools/ghidra/*.java`.

## Objectif

Produire le **dossier Ghidra complet** du panneau **P=13 Boutique** dans
`research/71-panneau-p13.md`, sur le modèle de `research/66-panneau-ui.md`.

Indices de départ de C21 (`research/64-ui-panneaux.md`) : branche d'entrée
`560a84` (P=13, ouvert par `497640(ui,0x0d)`, callback HUD i=83 → `4945ec`),
aperçu article `61cda4` (`MessagePlace`, `ani_sloth`, `deco_sign`), fonctions
`683f84`, `664c70`/`664c94` (états bouton), `4db290` ; tables `21_002` et
appels `6e1844`/`6e17c8` ; attention : `Mainstore_category_*` n'a aucune
référence directe dans le binaire. Vérifie ces points, corrige-les si la
preuve les contredit.

1. **Copie Ghidra privée** : ne modifie jamais les projets d'origine dans
   `/home/yatomi/tmp/ghidra_proj_*`. Copie `~/tmp/ghidra_proj_e7` vers
   `/home/yatomi/tmp/ghidra_proj_c31`. Vérifie la base `0x100000` et le
   binaire `/home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so`.
   Traitements sérialisés. Aucun autre agent n'utilise Ghidra pendant cette
   tâche (C28 est sans Ghidra).
2. **Découpage ciblé** : pars de la branche d'entrée, des fiches et des
   callbacks du panneau ; découpe aux cibles d'appel avec les scripts
   existants ou un script dédié (`tools/ghidra/**` si nécessaire), comme en
   C23/C27. Vérifie registres/paramètres hérités en assembleur quand le
   décompilateur les omet.
3. **Contenu obligatoire** dans `research/71-panneau-p13.md` :
   - identifiant `P` et rôle, adresse(s) Ghidra d'entrée et des
     sous-fonctions, confiance ;
   - ordre de dessin et pile des panneaux/éléments ;
   - chaque élément visible : boîte/rectangle ou formule d'ancrage,
     découpage (clip), condition de visibilité, transition/fondu ;
   - chaque texte : indice de fiche, clé `.LANG` (jamais le texte
     propriétaire), police/échelle/alignement, couleur/ombre ;
   - ressources : IDs internes de textures/BSPRITE et correspondance avec le
     cache local **seulement si prouvée** ; sinon « à confirmer » ;
   - boutons et onglets/catégories : identifiant, rectangle et zone
     cliquable exacte (marges incluses), états survol/appui/focus/
     relâchement, callback et cible ;
   - transitions, sons/événements associés s'ils sont lus ;
   - liste explicite des inconnues, valeurs non résolues et points à vérifier
     à l'exécution par le propriétaire.
   Chaque valeur porte son adresse/provenance et un niveau de confiance
   (élevée/moyenne/basse). `adresse Ghidra = vaddr ELF + 0x100000`.
4. **Sorties brutes hors dépôt** : pseudocode, listings, logs et captures
   restent dans `/home/yatomi/tmp/c31/`. Seuls la synthèse, un éventuel
   script Ghidra et la note de suivi entrent dans Git. Aucun texte `.LANG`
   recopié, aucune capture ni asset propriétaire dans le dépôt.

## Périmètre fichiers

Autorisés : `research/71-panneau-p13.md`, `docs/progress/dossier-p13.md`,
`tools/ghidra/**` (nouveau script seulement si nécessaire).

Interdits : `crates/**`, `docs/prompts/**`, `docs/progress/tasks/**`,
`docs/progress/board.md`, `AGENTS.md`, `PROGRESS.md`, `ROADMAP.md`,
`Cargo.toml`/`Cargo.lock` racine, `.github/`, `tools/check.sh`,
`crates/*/AGENTS.md`, autres `research/**`, assets, captures, sauvegardes,
secrets, projets Ghidra dans le dépôt.

## Concurrence

- Aucun autre agent n'utilise Ghidra ; FreeBuff travaille en parallèle sur
  C28 (HUD, sans Ghidra) dans son propre worktree. Ne modifie pas son
  périmètre (`crates/**`).
- Ne touche pas aux autres worktrees ni à `main`.

## Tests et remise

- `bash tools/agent.sh env ./dev agent check` doit rester vert (docs/tools
  seulement, aucun Rust modifié).
- `git status -sb` propre : aucun pseudocode, PNG, projet Ghidra, `.LANG` ni
  fichier propriétaire dans le dépôt.
- Commits courts par responsabilité (script, dossier, note).
- Termine par un commit propre et communique le **SHA complet**, les chemins
  touchés, les commandes Ghidra exécutées, les limites et les points à
  vérifier à l'écran. Si `./dev agent finish` est bloqué par un chevauchement
  avec une branche ancienne hors périmètre, note-le et communique le SHA du
  HEAD propre.
