# Consigne · lot `ocean-zoom-initial` — l'océan manque pendant le zoom initial

Worktree `agent/ocean-zoom-initial`, créé sur `main` = `07de9d0`. Tranche 1
ouverte. **Un seul écart : V3.**

Travaille en français. Lis `AGENTS.md` et `docs/evidence/V3-ocean.md`
(28 lignes) — il contient l'essentiel. Détail si besoin :
`research/90-ocean.md`, `91-couches.md`, `91-camera.md`.

## Le retour du propriétaire (essai du 30 décembre)

> « **Aucun océan n'est visible** au zoom initial du tutoriel. »

## Ce qui est déjà établi (ne pas refaire)

- L'eau est une **entrée de carte** : `ld_water` placé en `(16, −24)`,
  sprite **606**, animation 0 de `58_006` (jointure `start.data` + `21_001`).
- `FUN_0066545c` teste quatre noms exacts dont `ld_water` et pose le marqueur
  template `+0x141` ; dans le filtre `0073bc64`, un marqueur non nul mène au
  retour vrai en `0073bd34`, puis le dessin poursuit vers `0073be98`.
- Le zoom de P55 va de 1 à **2,2 en 1000 ms** autour de `(−56,147)` ;
  la projection applique le zoom et `UI+0x11e50` (`0073beac`–`0073c094`).
- Ordre des couches : nappe animée de `58_006` **avant** les berges de
  `58_000`, elles-mêmes avant les arbres ; aucun nom n'est exclu.
- ⚠️ **Une correction Rust qui retire ou redimensionne le sprite n'est pas
  sourcée.** Ne masque pas l'eau globalement.

## Ce qui manque, et ce que tu dois faire

**Le calcul d'alignement** : projette les **coins de `ld_water`** avec le zoom
courant, `UI+0x11e50` et le banc de projection (`007367f0`) **pendant tout le
zoom** (de 1 à 2,2 sur 1000 ms), et compare à la position que donne le client.

Concrètement :

1. Rejoue la projection du sprite de l'eau à `t = 0`, `250`, `500`, `750`,
   `1000` ms du zoom et donne, pour chacun, le **rectangle écran** (x, y, largeur,
   hauteur) et la **case de grille** qu'il occupe.
2. Compare avec ce que `village.rs` projette aujourd'hui (`plans`, `plot_layers`,
   `screen`/`GRID.project`) : le sprite est-il hors écran ? derrière un autre
   calque ? à la mauvaise échelle ? non posé du tout (entrée ignorée par le
   filtre) ?
3. **Établis la cause** (filtre, ordre de couches, projection, échelle) avec
   l'adresse qui la porte, puis corrige ce qui est sourcé.
4. Si la cause est introuvable dans la source : **ne retire rien**, `UNKNOWNS`
   chiffré avec le calcul qui manque.

Tests déterministes attendus : pour un zoom et un cadrage donnés, le rectangle
écran de `ld_water` est celui attendu (mêmes valeurs sur les cinq instants du
zoom) ; il n'est jamais vide.

⚠️ Fichiers partagés (`village.rs` avec la marche, la caméra, l'achat du bébé) :
modification **localisée**, commits par responsabilité, zones touchées citées
dans le relais.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans
   `research/191-ocean-zoom-initial.md` puis `git commit`. Jamais plus de
   3 étapes sans commit.
5. À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x73be98 --show --lines 60
python3 tools/cases.py --addr 0x73bc64 --show --lines 60
python3 tools/cases.py --addr 0x73beac --show --lines 40
python3 tools/resumes.py --query océan | head -20
python3 tools/resumes.py --query eau | head -20
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh`.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/village.rs` ;
- un **nouveau** `research/191-ocean-zoom-initial.md` ;
- `docs/progress/relais-ocean-zoom-initial.md`.

**Interdits** : `hud.rs`, `quest.rs`, `intro.rs`, `walkers.rs`, `level_up.rs`,
`market.rs`, `companion.rs`, `birds.rs`, `ecran_demarrage.rs`, `loading.rs`,
`main.rs`, `crates/reborn-core/**`, `crates/reborn-render/**`,
`crates/reborn-formats/**`, `crates/reborn-import/**`, `tools/**`,
`Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`.

## Livrables

1. `cargo test --locked -p reborn-app loading::village` pendant le travail.
2. Note `research/191-ocean-zoom-initial.md` + `docs/progress/relais-ocean-zoom-initial.md`.
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
