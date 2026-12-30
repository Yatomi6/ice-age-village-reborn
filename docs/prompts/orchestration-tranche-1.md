# Orchestration — relais de la tranche 1

L'essai propriétaire du 30 décembre n'est pas concluant : la tranche 1 reste
**ouverte**. Les [16 écarts](../progress/ecarts-tutoriel.md) sont répartis en
lots indépendants, un agent et un worktree par lot, avec des chemins
d'écriture **disjoints** (un seul écrivain par chemin).

**Validé par le propriétaire le 30 décembre : M1 et M2** (cadenas *Amis*,
nurserie vide sans œuf). Retirés du reste à faire.

## Vague 1 — 16 écarts initiaux

| Lot | Agent | Écarts | Worktree | Fichiers réservés | État |
|---|---|---|---|---|---|
| A | `hud-menu` | M1, M2 | `agent/hud-menu` | `loading/hud.rs`, `core/progression.rs` | **validé propriétaire**, intégré |
| B | `boutique-cartes` | B1, B2, B3, B5, B6 | `agent/boutique-cartes` | `loading/market.rs`, `loading/coin_price.rs`, `core/shop.rs` | intégré (`adcaa06`) : B1 avancé, B2/B3/B5/B6 bloqués |
| C | `village-rendu` | V1, V2, V3, B4, H2 | `agent/village-rendu` | `loading/village.rs`, `core/anim.rs` | en cours |
| D | `pose-habitat` | H1 | `agent/pose-habitat` | `core/village.rs` | en cours |
| E | `compagnon-p6` | P1, P2, P3 | `agent/compagnon-p6` | `loading/companion.rs`, `core/breeding.rs` | en cours |
| F | `suite-niveau2` | U030, niveau 2, second dialogue, fin réelle | `agent/suite-niveau2` | `core/tutorial.rs`, `core/quests.rs`, `core/game.rs` | en cours |

## Vague 2 — ouverte le 30 décembre après le lot B

| Lot | Agent | Objet | Worktree | Fichiers réservés |
|---|---|---|---|---|
| G | `boutique-soldes` | **B3** (soldes de la barre P19) + déblocage de `005faf64` (B5/B6) | `agent/boutique-soldes` | `loading/market.rs`, `loading/coin_price.rs`, `core/shop.rs` |
| H | `recette-visuelle` | Recette de comparaison capture/capture privée, absente pour la nouvelle interface | `agent/recette-visuelle` | `tools/compare_captures.py`, `tools/orig_capture.py`, `tools/recette.py` |
| I | `sons-transitions` | **U015** transitions de panneaux, **U016** déclencheurs des sons d'interface | `agent/sons-transitions` | `core/audio.rs`, `core/transition.rs` |

Consignes à lire par chaque agent : `docs/prompts/relais-<lot>.md`.

## Commandes de lancement

Worktrees sous `/home/yatomi/code/perso/ice-age-village-reborn-agents/`.

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/village-rendu   && npx free-pi-cli@latest
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/pose-habitat    && npx free-pi-cli@latest
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/compagnon-p6    && npx free-pi-cli@latest
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/suite-niveau2   && npx free-pi-cli@latest
```

Nouvelle vague :

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/boutique-soldes  && npx free-pi-cli@latest
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/recette-visuelle && npx free-pi-cli@latest
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/sons-transitions && npx free-pi-cli@latest
```

Avec **freebuff**, remplacer la commande par `freebuff --cwd .`.

## Prompt unique à coller dans le CLI

```text
Travaille en français. Lis d'abord AGENTS.md, puis la consigne de ton lot
dans docs/prompts/ et exécute-la intégralement :

- lot hud-menu         -> docs/prompts/relais-hud-menu.md
- lot boutique-cartes  -> docs/prompts/relais-boutique-cartes.md
- lot boutique-soldes  -> docs/prompts/relais-boutique-soldes.md
- lot village-rendu    -> docs/prompts/relais-village-rendu.md
- lot pose-habitat     -> docs/prompts/relais-pose-habitat.md
- lot compagnon-p6     -> docs/prompts/relais-compagnon-p6.md
- lot suite-niveau2    -> docs/prompts/relais-suite-niveau2.md
- lot recette-visuelle -> docs/prompts/relais-recette-visuelle.md
- lot sons-transitions -> docs/prompts/relais-sons-transitions.md

Vérifie git status -sb et la branche courante (agent/<lot>) avant de commencer.
Respecte strictement la liste des fichiers autorisés et interdits de la
consigne : d'autres agents travaillent en parallèle sur des chemins disjoints.
N'invente aucune valeur. Commits par responsabilité sur ta branche.

Ne pousse pas, ne fusionne pas : c'est l'intégrateur qui fusionne. Termine
impérativement ta réponse par le SHA complet de ton dernier commit
(git rev-parse HEAD), le résultat de ./dev check et git log --oneline main..HEAD.
```

## Intégration

L'intégrateur fusionne **un SHA à la fois** depuis `main` propre, relit le
diff, câble les changements décrits comme « souhaités ailleurs » puis relance
`./dev check` :

```bash
./dev agent integrate <lot> <SHA complet>
```

Fichiers partagés (intégrateur uniquement) : `Cargo.toml`/`Cargo.lock`
racine, `.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`,
`UNKNOWNS.md`, `docs/progress/board.md`, `main.rs`.
