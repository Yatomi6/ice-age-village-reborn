# Orchestration — relais de la tranche 1

L'essai propriétaire du 30 décembre n'est pas concluant : la tranche 1 reste
**ouverte**. Les [16 écarts](../progress/ecarts-tutoriel.md) sont répartis en
lots indépendants, un agent et un worktree par lot, avec des chemins
d'écriture **disjoints** (un seul écrivain par chemin).

**Validé par le propriétaire le 30 décembre : M1 et M2** (cadenas *Amis*,
nurserie vide sans œuf). Retirés du reste à faire.

## Règles de cadrage (30 décembre, soir)

1. **Un écart = un lot.** Une consigne ne couvre qu'une seule ligne du
   [relevé](../progress/ecarts-tutoriel.md). Les lots à cinq écarts
   (`boutique-cartes`) ont produit de la reconnaissance sur cinq fronts et un
   seul point livré, faux.
2. **`./dev check` seulement à la fin.** Pendant le travail, la boucle est
   `cargo test --locked -p reborn-core <filtre>` (quelques secondes), pas le
   contrôle complet.

## Digests de preuves

Chaque écart a un **digest d'une page** dans
[`docs/evidence/`](../evidence/README.md) : ce qui est déjà établi (adresses,
champs, faits), ce qui reste ouvert, le fichier à modifier. La consigne d'un
lot commence par le digest au lieu des 6 notes `research/` (~2 000 lignes).
Un digest est un point de départ, jamais une preuve.

## Outils communs (30 décembre, soir)

**Chercher dans le dump, pas dans Ghidra.** Toutes les fonctions décompilées
sont dans `~/tmp/reborn-exports/all.txt` (hors dépôt, ~20 233 fonctions, voir
[105](../../research/105-dump-fonctions.md)). Un dump partagé, une recherche en
1,8 s, aucun verrou :

```bash
python3 tools/cases.py --addr 0x<adresse> --show --lines 40
python3 tools/cases.py --find 0x<constante>       # qui manipule cette valeur
python3 tools/cases.py --str Mainstore            # qui cite cette chaîne
python3 tools/cases.py --called-by 0x<adresse>    # qui appelle cette fonction
```

Ghidra ne sert que pour ce que le dump ne couvre pas : adresse absente,
décompilation en échec, appel indirect, nouvelle analyse. Le projet est
verrouillé en exclusif (`LockException`) : **un seul agent à la fois**, et
**jamais de copie** — la lecture `-readOnly` directe sur
`/home/yatomi/tmp/ghidra_proj_shop` prend 8 s.

## Règle de vérification

**Les agents ne vérifient pas visuellement.** Ils n'ont ni à capturer l'écran
ni à comparer à l'original : toutes les valeurs viennent des fichiers de
l'APK (binaire décompilé, tables, `.LANG`, assets). C'est **le propriétaire**
qui juge le rendu à l'écran et signale ce qui ne va pas. Le lot « recette
visuelle » ouvert puis annulé le 30 décembre est abandonné.

## Lots clos

| Lot | Écarts | Sort |
|---|---|---|
| `hud-menu` | M1, M2 | **validé propriétaire**, intégré |
| `boutique-cartes` | B1, B2, B3, B5, B6 | intégré (`adcaa06`) puis **rejeté par le propriétaire** : HUD boutique toujours faux → lot `boutique-refonte` |
| `pose-habitat` | H1 | intégré (`2d1e0b1`) : rejeu fidèle, case toujours `(8, 3)`, **écart ouvert** → lot `pose-case` |

## Lots en cours

| Lot | Écarts | Worktree | Fichiers réservés |
|---|---|---|---|
| `village-rendu` | V1, V2, V3, B4, H2 | `agent/village-rendu` | `loading/village.rs`, `core/anim.rs` |
| `compagnon-p6` | P1, P2, P3 | `agent/compagnon-p6` | `loading/companion.rs`, `core/breeding.rs` |
| `suite-niveau2` | U030, niveau 2, second dialogue, fin réelle | `agent/suite-niveau2` | `core/tutorial.rs`, `core/quests.rs`, `core/game.rs` |

## Vague 3 — ouverte le 30 décembre (3 agents)

| Lot | Objet | Worktree | Fichiers réservés |
|---|---|---|---|
| `boutique-refonte` | **B1** (HUD P19 faux : reprendre depuis la source, retirer ce qui n'est pas prouvé), **B3** (soldes), **B5/B6** ; B2 hors périmètre | `agent/boutique-refonte` | `loading/market.rs`, `loading/coin_price.rs`, `core/shop.rs` |
| `pose-case` | **H1** reprise : le filtre de `004bba68` (`UI+0xa14`, `w20`), `004c6014`, caméra `00497504` (U034–U036) | `agent/pose-case` | `core/village.rs`, `core/tutorial.rs` |
| `sons-transitions` | **U015** transitions de panneaux, **U016** déclencheurs des sons d'interface | `agent/sons-transitions` | `core/audio.rs`, `core/transition.rs` |

Consignes à lire par chaque agent : `docs/prompts/relais-<lot>.md`.

## Commandes de lancement

Worktrees sous `/home/yatomi/code/perso/ice-age-village-reborn-agents/`.

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/boutique-refonte  && npx free-pi-cli@latest
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/pose-case         && npx free-pi-cli@latest
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/sons-transitions  && npx free-pi-cli@latest
```

Lots encore en cours, si un agent se libère :

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/village-rendu  && npx free-pi-cli@latest
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/compagnon-p6   && npx free-pi-cli@latest
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/suite-niveau2  && npx free-pi-cli@latest
```

Avec **freebuff**, remplacer la commande par `freebuff --cwd .`.

## Prompt unique à coller dans le CLI

```text
Travaille en français. Lis d'abord AGENTS.md, puis la consigne de ton lot
dans docs/prompts/ et exécute-la intégralement :

- lot boutique-refonte -> docs/prompts/relais-boutique-refonte.md
- lot pose-case        -> docs/prompts/relais-pose-case.md
- lot sons-transitions -> docs/prompts/relais-sons-transitions.md
- lot village-rendu    -> docs/prompts/relais-village-rendu.md
- lot compagnon-p6     -> docs/prompts/relais-compagnon-p6.md
- lot suite-niveau2    -> docs/prompts/relais-suite-niveau2.md

Vérifie git status -sb et la branche courante (agent/<lot>) avant de commencer.
Respecte strictement la liste des fichiers autorisés et interdits de la
consigne : d'autres agents travaillent en parallèle sur des chemins disjoints.
N'invente aucune valeur : tout vient des fichiers de l'APK. Ne cherche pas à
vérifier visuellement, c'est le propriétaire qui juge le rendu.
Commits par responsabilité sur ta branche.

Termine aussi par la COMMANDE DE LANCEMENT du jeu, recopiée telle quelle :

    cd /home/yatomi/code/perso/ice-age-village-reborn
    REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh

avec la liste de ce que le propriétaire doit voir à l'écran.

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
