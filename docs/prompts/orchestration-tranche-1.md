# Orchestration du 30 décembre 2026 — relais de la tranche 1

L'essai propriétaire n'est pas concluant : la tranche 1 reste **ouverte**.
Les [16 écarts](../progress/ecarts-tutoriel.md) sont répartis en **six lots
indépendants**, un agent et un worktree par lot, avec des chemins d'écriture
**disjoints** (un seul écrivain par chemin).

| Lot | Agent | Écarts | Worktree | Fichiers réservés |
|---|---|---|---|---|
| A | `hud-menu` | M1, M2 | `agent/hud-menu` | `loading/hud.rs`, `core/progression.rs` |
| B | `boutique-cartes` | B1, B2, B3, B5, B6 | `agent/boutique-cartes` | `loading/market.rs`, `loading/coin_price.rs` |
| C | `village-rendu` | V1, V2, V3, B4, H2 | `agent/village-rendu` | `loading/village.rs`, `core/anim.rs` |
| D | `pose-habitat` | H1 | `agent/pose-habitat` | `core/village.rs` |
| E | `compagnon-p6` | P1, P2, P3 | `agent/compagnon-p6` | `loading/companion.rs`, `core/breeding.rs` |
| F | `suite-niveau2` | U030, niveau 2, second dialogue, fin réelle | `agent/suite-niveau2` | `core/tutorial.rs`, `core/quests.rs`, `core/game.rs` |

Consignes à lire par chaque agent : `docs/prompts/relais-<lot>.md`.

## Commandes de lancement

Worktrees créés sous `/home/yatomi/code/perso/ice-age-village-reborn-agents/`.

```bash
# Lot A — hud-menu
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/hud-menu && npx free-pi-cli@latest
# puis coller le prompt ci-dessous

# Lot B — boutique-cartes
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/boutique-cartes && npx free-pi-cli@latest

# Lot C — village-rendu
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/village-rendu && npx free-pi-cli@latest

# Lot D — pose-habitat
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/pose-habitat && npx free-pi-cli@latest

# Lot E — compagnon-p6
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/compagnon-p6 && npx free-pi-cli@latest

# Lot F — suite-niveau2
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/suite-niveau2 && npx free-pi-cli@latest
```

Avec **freebuff**, remplacer la commande par `freebuff --cwd .`.

## Prompt unique à coller dans le CLI

```text
Travaille en français. Lis d'abord AGENTS.md, puis la consigne de ton lot
dans docs/prompts/ et exécute-la intégralement :

- lot hud-menu     -> docs/prompts/relais-hud-menu.md
- lot boutique      -> docs/prompts/relais-boutique-cartes.md
- lot village       -> docs/prompts/relais-village-rendu.md
- lot pose          -> docs/prompts/relais-pose-habitat.md
- lot compagnon-p6  -> docs/prompts/relais-compagnon-p6.md
- lot suite         -> docs/prompts/relais-suite-niveau2.md

Vérifie git status -sb et la branche courante (agent/<lot>) avant de commencer.
Respecte strictement la liste des fichiers autorisés et interdits de la
consigne : cinq autres agents travaillent en parallèle sur des chemins
disjoints. N'invente aucune valeur. Commits par responsabilité. Ne pousse
pas. À la fin, rends le résultat de ./dev check et git log --oneline main..HEAD.
```

## Après les six lots

L'intégrateur fusionne **un SHA à la fois** depuis `main` propre, relit le
diff, câble les changements décrits comme « souhaités ailleurs » puis relance
`./dev check` :

```bash
./dev agent integrate <lot> <SHA>
```

Fichiers partagés (intégrateur uniquement) : `Cargo.toml`/`Cargo.lock`
racine, `.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`,
`UNKNOWNS.md`, `docs/progress/board.md`, `main.rs`.
