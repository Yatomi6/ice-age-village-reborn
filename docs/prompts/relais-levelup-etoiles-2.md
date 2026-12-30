# Consigne · lot `levelup-etoiles-2` — panneau plein écran et étoiles d'XP

Worktree `agent/levelup-etoiles-2`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-levelup-etoiles.md` et `research/155-levelup-etoiles.md`
(le lot précédent, fusionné), puis `relais-levelup-couverture.md` et
`relais-levelup-finition.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « Le panneau doit normalement **prendre tout l'écran**, et **les étoiles
> bleues d'XP doivent apparaître**. »

## Point 1 — le panneau doit couvrir tout l'écran

Le lot précédent a conclu que la source donne **81,56 % × 92,34 %** (fiche 0 de
`19_011`, sprite `30_001` étiré par `0054313c` avec `UI+0x824/0x828`) et n'a
rien retiré. **Le propriétaire maintient que l'écran est entièrement couvert.**

Cherche ce qui couvre **le reste** :

- un **voile** plein écran avant le panneau — `005f68d0` a été écarté pour
  `0x0b` mais vérifie les **autres** producteurs de rectangle plein écran
  (couleur d'écran, `glClear` d'une passe, écran de fond) ;
- une **autre fiche** de `19_011` étirée (au-delà de la fiche 0), ou une
  planche de fond (le fond du panneau peut être **deux** sprites : un décor
  plein écran + le cadre du panneau) ;
- la **scène du village** : est-elle encore dessinée derrière le panneau 0xb ?
  Si le binaire met l'écran en pause ou éteint la scène, la couverture « pleine »
  vient de là ;
- l'ordre exact : `005e0850` cas `0xb` → `00526f88` → `00497640(0xb)` →
  `004e7784` — relis-le en entier ; dit ce qui est peint, dans quel ordre.

## Point 2 — les étoiles bleues d'XP

Le lot précédent a inventorié les **couronnes d'étoiles bleues** :
`24_001` anims **7–19** (petites étoiles 8 × 7, frames 25–32, 34–43, 45–54,
55–66, 110–128, 129–148) et `36_004` frames **23, 24 (83 × 77), 42 (65 × 66),
61 (47 × 46)**.

Elles sont portées par :

- `19_094` fiche 2 (anim 9, panneau **0x5e**) ;
- `19_101` fiches 1–8 (anims 12–19, panneau **0x65**) ;
- `19_106` fiche 93 (anim 9, panneau **0x6a**).

Le lot a conclu « aucune source pour 0xb ». **Le propriétaire dit qu'elles
apparaissent au moment de la montée de niveau** : cherche donc

- **le lien entre le panneau 0xb et ces panneaux** : `00526f88` → `00497640(0xb)`
  → `004e7784` ouvre-t-il **ensuite** 0x5e / 0x65 / 0x6a ? (une cascade :
  0xb → gain d'XP → 0x65 ?) ;
- **l'animation de la barre d'XP** : les étoiles bleues peuvent être celles qui
  volent depuis la barre du HUD vers le compteur (cherche l'émetteur qui lit
  `24_001` anim 7–19 dans `005e0850` ou dans le HUD) ;
- le **gain d'XP** du panneau : `award_exit_xp` / `003f1d5c` — quelle suite
  d'écrans déclenche-t-il après `0xb` ?

⚠️ Ne peins que ce que la source montre. Si le lien est trouvé et démontré
(adresse + table), livre-le avec test ; sinon `UNKNOWNS` et dis clairement ce
qui manque.

## Outils

```bash
python3 tools/cases.py --addr 0x526f88 --show --lines 140
python3 tools/cases.py --addr 0x4e7784 --show --lines 120
python3 tools/cases.py --addr 0x497640 --show --lines 80
python3 tools/cases.py --addr 0x5f68d0 --show --lines 80
python3 tools/resumes.py --query étoile
python3 tools/resumes.py --query niveau
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
`-noanalysis` obligatoire, `-readOnly` sur `/home/yatomi/tmp/ghidra_proj_shop`.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/level_up.rs`,
`crates/reborn-app/src/loading/hud.rs`,
`research/162-levelup-etoiles-2.md`,
`docs/progress/relais-levelup-etoiles-2.md`.

**Interdits** : `loading/intro.rs`, `main.rs`, `village.rs`, `walkers.rs`,
`birds.rs`, `market.rs`, `coin_price.rs`, `companion.rs`, `quest.rs`,
`crates/reborn-core/src/{tutorial,quests,village,anim,progression,breeding,shop,audio}.rs`,
`crates/reborn-import/**`, `tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
jusqu'à la montée de niveau.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Correctif + tests déterministes, note `research/162-levelup-etoiles-2.md`,
fichier de progression. Commits par responsabilité. **Ne pousse pas, ne fusionne
pas** : termine par le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD` et la **commande de lancement du
jeu** recopiée en clair, avec ce que le propriétaire doit voir.
