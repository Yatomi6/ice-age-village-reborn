# Consigne · lot `chargement-images` — les images de chargement du lancement

Worktree `agent/chargement-images`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`research/76-demarrage.md` (démarrage, écrans de chargement),
`research/78-dialogue-p55.md`, la ligne **U014** et **U024** de `UNKNOWNS.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « Je ne vois que le logo et **ça passe directement aux dialogues du tutoriel**,
> alors qu'il y a une **image skydive** et l'**image de chargement avec la barre
> de chargement** normalement. »

Trois choses manquent au lancement entre le logo et P55 :

1. l'**image « skydive »** (le dessin d'ouverture du jeu) ;
2. l'**image de chargement** ;
3. la **barre de chargement** (progression).

## Ce que la recherche dit déjà

- `FUN_004a5568` est la machine à états des écrans **1..11** du lancement
  (`U014`) ; le trajet `U028` va `1→2→3→4→5→3→7` jusqu'à `0048c6b4` qui ouvre
  P55.
- **`FUN_00492a4c` contient la progression de chargement** (`research/76`
  § 2.3-2.4) ; la correspondance exacte avec l'écran de chargement initial
  reste à établir.
- Les **astuces de chargement** existent : `MessageLoadingScreenHint1..23`
  (clé `MessageLoadingScreenHint`) ; la sélection est décodée (table `21_000`
  clé 847 = 23, MT19937 `FUN_0072ac9c`, graine `time(NULL)`, `U024`).
- Le cache privé contient `~/iav-cache/splash/logo.png` et
  `background.json` (un dégradé : `start [4,191,251]` → `end [3,143,250]`).

## Ce qu'il faut établir, dans l'ordre

1. **L'image skydive** : quel asset (nom, fichier, taille) ?
2. **L'image de chargement** et **la barre** : quel asset, quelle frame, quelle
   géométrie (rectangle de la barre, remplissage, %), et quel texte d'astuce.
3. **L'ordre exact des écrans** au lancement, avec leur durée ou leur condition
   de sortie : logo → ? → ? → P55. Les écrans 1..11 de `FUN_004a5568` donnent la
   liste ; `U028` donne le trajet.
4. **Le moment où la barre progresse** : ce qui l'alimente (`FUN_00492a4c`) et
   à quelle vitesse.

Livre les écrans manquants avec leur source ; si un maillon n'est pas
démontrable, dis lequel et propose `UNKNOWNS`.

## Outils

```bash
python3 tools/cases.py --addr 0x4a5568 --show --lines 120
python3 tools/cases.py --addr 0x492a4c --show
python3 tools/resumes.py --query chargement
python3 tools/correspondance.py --lookup 0x4a5568
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/intro.rs`,
`crates/reborn-app/src/loading/hud.rs`,
un nouveau fichier sous `crates/reborn-app/src/loading/` (préfixe `splash`),
`research/156-chargement-images.md`,
`docs/progress/relais-chargement-images.md`.

**Interdits** : `loading/village.rs`, `walkers.rs`, `birds.rs`, `market.rs`,
`coin_price.rs`, `companion.rs`, `level_up.rs`, `quest.rs`,
`crates/reborn-core/src/{tutorial,quests,village,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
depuis le lancement.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Correctif + tests déterministes (ordre des écrans, progression), note
`research/156-chargement-images.md`, fichier de progression. Commits par
responsabilité. **Ne pousse pas, ne fusionne pas** : termine par le **SHA
complet** (`git rev-parse HEAD`), le résultat de `./dev check`,
`git log --oneline main..HEAD` et la **commande de lancement du jeu** recopiée en
clair, avec ce que le propriétaire doit voir.
