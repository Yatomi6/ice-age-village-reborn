# Consigne agent · `boutique-soldes` (suite du lot boutique : B3 et déblocage de `005faf64`)

Tu travailles dans le worktree `agent/boutique-soldes` du dépôt Rust
`ice-age-village-reborn`. Branche déjà créée : `agent/boutique-soldes`.
Tranche 1 encore **ouverte**. Tu **reprends** le lot `boutique-cartes`, dont
le travail est déjà fusionné dans `main`.

Travaille **en français**. Lis, dans cet ordre, avant d'écrire une ligne :

1. `AGENTS.md` — règles absolues (aucun asset ni texte propriétaire dans Git,
   rien d'inventé).
2. `docs/progress/board.md` et `docs/progress/reprise-tranche-1.md`.
3. `docs/progress/ecarts-tutoriel.md` — tes lignes : **B3, et le déblocage de
   B5/B6**.
4. `docs/progress/relais-boutique-cartes.md` — **ce que ton prédécesseur a
   déjà établi**. Ne refais pas ce qui y est prouvé.
5. `research/95-boutique-cartes.md` — la note de source du lot.
6. `research/92-boutique.md`, `research/89-carte.md`, `research/90-prix.md`,
   `research/84-suite-dialogue.md` (§ portefeuille), `research/88-p19.md`.
7. `UNKNOWNS.md` — entrées **U031, U032, U033**, ouvertes par ce lot.

## Périmètre exact

Deux objectifs, dans cet ordre :

| Objectif | Ce qui est attendu | Premier contrôle technique |
|---|---|---|
| **B3 — soldes dans la barre supérieure** | Les **soldes réels** du profil neuf figurent dans la barre de P19, **avant et après dépense**. | La barre est la fiche `134` (`24_004` frame 444) et les fiches `135..137` ; le portefeuille neuf est initialisé par `0080834c` → `5000` et `20` ([82](../../research/82-file-habitat-animal.md)). **Identifier les lecteurs de texte des montants** (U032), puis relier la barre aux cases 0/1 du portefeuille. Le format est `00730534`. |
| **Déblocage de B5 / B6** | Obtenir le corps de `005faf64`, dont la décompilation Ghidra n'a pas abouti. | Ce qui dépend de cette fonction : la **condition et l'ancrage du point d'exclamation** au-dessus du bouton d'information (B5) et le **verso de la carte** avec ses champs de statistiques (B6). |

`005faf64` est le verrou. Change de **méthode** plutôt que de réessayer la
même commande : Ghidra avec analyse complète sur une copie jetable du projet,
désassemblage brut (`llvm-objdump -d --start-address/--stop-address` sur
l'extrait de `libiceage.so`), `NearFn.java` / `Info.java` pour encadrer la
fonction, ou une **trace d'exécution** si un outil de traçage est disponible.
Si la fonction se révèle être de la donnée ou une variante ARM/Thumb mal
découpée, dis-le avec la preuve.

Si le déblocage échoue : ne code rien pour B5/B6, mets à jour U033 avec ce qui
a été essayé, et livre B3 seul.

Ne traite **aucun** autre écart. Les lots M1–M2 (validé), V1–V3 + B4 + H2,
H1, P1–P3, la suite du niveau 2, la recette visuelle et les sons/transitions
sont attribués à d'autres agents.

## Fichiers que tu as le droit d'écrire

- `crates/reborn-app/src/loading/market.rs`
- `crates/reborn-app/src/loading/coin_price.rs`
- `crates/reborn-core/src/shop.rs` (créé par le lot précédent, il est à toi)
- `research/100-boutique-soldes.md` (numéro réservé pour toi)
- `docs/progress/relais-boutique-soldes.md`

**Interdits** (un seul écrivain par chemin) : `loading/hud.rs`,
`loading/village.rs`, `loading/companion.rs`, `loading/intro.rs`,
`crates/reborn-core/src/tutorial.rs`, `quests.rs`, `village.rs`, `anim.rs`,
`progression.rs`, `breeding.rs`, `tools/` (lot recette visuelle).

**Fichiers partagés réservés à l'intégrateur** — ne les modifie pas, décris
les changements souhaités dans ton fichier de progression :
`Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md`, `docs/progress/board.md`, `main.rs`.

## Méthode (règle d'or : on n'invente rien)

1. **Reproduis d'abord** :

   ```bash
   ./dev doctor
   REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
   ```

   Sur cette branche `agent/*`, `./dev` bascule seul sur `tools/agent.sh env`
   (profil et journal dans `~/.local/state/reborn/agent/boutique-soldes/`).
   Si le cache a disparu, voir `docs/import.md` ; `~/iav-cache` existe aussi.
2. **Outils de lecture locale** (aucun relancement de Ghidra pour une simple
   recherche) :

   ```bash
   python3 tools/loupe.py  <export.txt>  --find 0x<constante>
   python3 tools/appels.py <dossier|fichier> 0x<adresse> --arg 2
   python3 tools/champs.py <dossier|fichier> 0x<offset> --ecritures --origines 2
   ```
3. **Ghidra en lecture seule** sur une copie jetable du projet privé :

   ```bash
   cp -a /home/yatomi/tmp/ghidra_proj_shop /tmp/ghidra_proj_soldes
   /home/yatomi/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless \
     /tmp/ghidra_proj_soldes iav -process libiceage.so -noanalysis -readOnly \
     -scriptPath tools/ghidra -postScript DecompAt.java 0x<adresses...>
   ```

   Scripts : `Info.java`, `ListFns.java`, `DecompAt.java`, `DecompXrefs.java`,
   `FindStr.java`, `NearFn.java`, `MemVal.java`, `MemStr.java`,
   `DecompNew.java`. Base d'image `0x100000`. Sorties **hors du dépôt**.
4. ⚠️ **Vérifie la variante du binaire.** Une version modifiée du jeu change
   les ressources à la dépense : ne conclus jamais les soldes depuis un état
   modifié. Le profil neuf part de `5000` et `20`.
5. **Aucun achat** pour tester B3 : la dépense doit être simulée dans un test
   unitaire, pas déclenchée sur le jeu original.
6. Si la preuve manque : **pas de code**, entrée `UNKNOWNS` proposée dans ton
   fichier de progression.
7. Consigne les preuves dans `research/100-boutique-soldes.md` **avant** de
   coder.

## Livrables

1. Le correctif des soldes, avec tests unitaires déterministes (formatage
   localisé, avant/après dépense, clé `.LANG` manquante → aucun repli, cf.
   U017).
2. `research/100-boutique-soldes.md`.
3. `docs/progress/relais-boutique-soldes.md` : résultat par objectif,
   commandes exactes lancées, comparaison visuelle privée (ou pourquoi elle
   n'a pas pu être faite), ce qui reste non vérifié, entrées `UNKNOWNS`
   proposées.
4. `./dev check` vert.
5. Commits **par responsabilité**. Termine par `git log --oneline main..HEAD`.
6. Ne pousse pas, ne fusionne pas, n'intègre pas : **c'est l'intégrateur qui
   fusionne**. Termine ta réponse par le **SHA complet** (`git rev-parse HEAD`)
   de ton dernier commit et la liste des chemins touchés.

Ne déclare rien « validé » : seul le propriétaire valide. Donne-lui la
commande exacte du jalon atteint.
