# Consigne · lot `boutique-categories` — B1 : les catégories de la boutique

Worktree `agent/boutique-categories`, créé sur `main` = `d4b2e25`. Tranche 1
ouverte. **Un seul écart : B1.**

Travaille en français. Lis `AGENTS.md` et `docs/evidence/B1-categories.md`
(30 lignes) — il donne les sources déjà établies. Détail si besoin :
`research/103-boutique-refonte.md`, `95-boutique-cartes.md`, `92-boutique.md`.

## Le retour du propriétaire (essai du 30 décembre)

> « Toutes les sections présentes à cette étape sont visibles, dont
> nouveautés, animaux et divertissements. »

Aujourd'hui **une seule** catégorie est dessinée : la catégorie courante, fiche
**173** (`00561270` → `005a1b2c`, visibilité type 7 parent 95, centrage
`005a1bcc`–`005a1c0c` avec `00542f48`, police `0x520`, alignement 3). Les
autres sections n'apparaissent pas du tout.

## Ce qui est déjà établi (ne pas refaire)

- `FUN_004cff30` construit la **liste active** `UI+0x10b0` : repère `−1`, puis
  la catégorie **8** (Nouveautés) **seulement si** la liste d'offres
  `UI+0xff0..+0xff8` n'est pas vide, puis `0, 1, 2, 10, 7` (cas 1 à 6 du
  `switch`).
- `FUN_0049437c` (table de saut `016587c0`) associe à chaque catégorie son
  **index visuel** `UI+0x11f20` et une **frame** `UI+0x9bc..` :
  `0→3/0x22, 1→4/0x23, 2→0/0x24, 7→1/0x25, 8→2/0x21, 10→5/0x26`.
- Les clés `.LANG` du catalogue, dans l'ordre des indices :
  `_decoration`(0), `_special`(1), `_new`(2), `_animals`(3), `_fun`(4),
  `_social`(5), `_habitat`(6), `_holiday`(7), `_vip`(8).
- ⚠️ Les fiches **84..89** de `19_019` (type 7, `x=30`, `l=188`, `h=55`,
  `y=158,247,336,425,516,603`, parent 95) ont été supposées porter les onglets :
  **le propriétaire a jugé le rendu faux et le code a été retiré**. N'y reviens
  qu'avec une preuve.

## Ce qu'il faut établir, puis dessiner

1. **Qui dessine la liste active** : quel lecteur parcourt `UI+0x10b0`
   (la liste de `004cff30`) — c'est la question restée ouverte (`U037`,
   `00561270` ne rattache `005a1b2c` qu'à la fiche 173). Cherche le lecteur qui
   consomme `UI+0x11f20` et les frames `UI+0x9bc..`.
2. **La géométrie** : position, taille, interligne, défilement (le
   propriétaire a signalé « agencement » et « défilement ») de chaque entrée de
   la liste active.
3. **Le libellé** : la clé `.LANG` de chaque entrée (voir la liste ci-dessus) et
   l'état de sélection (couleur, cadre, frame).
4. **Le rôle réel des fiches 84..89** : établis-le ou dis explicitement qu'elles
   ne servent pas à ça.
5. **Dessine** ce qui est sourcé (liste active, libellés, sélection), avec des
   tests déterministes (pour un profil neuf : les entrées attendues, leurs
   positions). **Le reste va en `UNKNOWNS`** — aucun libellé ni position
   inventés.

⚠️ Ne casse pas : la carte et sa face avant, le prix, l'icône d'information, la
croix de fermeture (lot `b7-croix` en cours sur le même fichier), les soldes.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans
   `research/196-boutique-categories.md` puis `git commit`. Jamais plus de
   3 étapes sans commit.
5. À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x4cff30 --show --lines 60
python3 tools/cases.py --addr 0x49437c --show --lines 60
python3 tools/cases.py --addr 0x561270 --show --lines 40
python3 tools/resumes.py --query catégorie | head -20
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh`.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/market.rs` ;
- `crates/reborn-core/src/shop.rs` ;
- un **nouveau** `research/196-boutique-categories.md` ;
- `docs/progress/relais-boutique-categories.md`.

**Interdits** : `hud.rs`, `quest.rs`, `intro.rs`, `village.rs`, `walkers.rs`,
`level_up.rs`, `companion.rs`, `birds.rs`, `ecran_demarrage.rs`, `loading.rs`,
`main.rs`, `crates/reborn-core/src/{tutorial,quests,village,anim,progression,breeding,audio}.rs`,
`crates/reborn-render/**`, `crates/reborn-formats/**`, `crates/reborn-import/**`,
`tools/**`, `Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`,
`AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`.

## Livrables

1. `cargo test --locked -p reborn-app market` pendant le travail.
2. Note `research/196-boutique-categories.md` + `docs/progress/relais-boutique-categories.md`.
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
