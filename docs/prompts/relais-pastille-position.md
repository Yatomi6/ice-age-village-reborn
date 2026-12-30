# Consigne · lot `pastille-position` — la pastille « production prête » est mal placée

Worktree `agent/pastille-position`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-production-prete.md` et `research/130-production-prete.md`
(le lot précédent, fusionné : la pastille est dessinée), puis
`research/114-suite-panneau-b.md` pour le style de la note.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « **La pastille n'est pas bien positionnée.** »

La pastille est là (animation `0x2e` de `24_004`, image 185, bornes
`(−29, −30, 60 × 61)`, échelle 1,0) mais elle n'est pas au bon endroit
au-dessus de l'habitat.

## Ce que le lot précédent a posé

`0070d28c` (slot `+0x80`) : `y = y_projeté + DAT_019ac320 × zoom × [objet+0x350]`,
`x = x_projeté` ; le point est celui de `0073c1b0` (pivot du corps, `0073c23c`).

## Les questions à reprendre

1. **La valeur `[objet+0x350]`** : qui l'écrit, et que vaut-elle pour un habitat
   du profil neuf ? (Le lot ne cite pas sa valeur.) Cherche ses écritures ;
   c'est vraisemblablement la hauteur du modèle ou de l'empreinte.
2. **Le signe et le facteur** : `y_projeté + DAT_019ac320 × zoom × …` — est-ce
   bien un **plus** (vers le haut de l'écran, `y` diminue) ? Vérifie le signe
   dans l'assembleur, et si `DAT_019ac320` (= 0,7 en boutique, 1 hors boutique)
   est vraiment dans ce produit.
3. **Le point de référence** : `0073c1b0` renvoie-t-il `x_projeté`/`y_projeté`
   au **centre** du sprite de l'habitat ou à sa **base** ? Compare avec la
   projection utilisée pour dessiner le corps (`screen(obj.world, ...)` dans
   `village.rs`).
4. **Les bornes de l'image** : l'image 185 a des bornes `(−29, −30, 60 × 61)` —
   est-ce que le dessin les applique (l'ancrage n'est pas le coin mais le
   centre du module) ? Un décalage constant de 29/30 px se voit tout de suite.
5. **L'échelle** : 1,0 sans `004c78b8` (0,5) ni `UI+0x11e50` — vérifie que
   l'animation `0x2e` ne réclame pas un facteur.

Si la valeur n'est pas démontrable : ne l'invente pas, dis ce qui reste et
propose `UNKNOWNS`.

## Outils

```bash
python3 tools/cases.py --addr 0x70d28c --show --lines 60
python3 tools/cases.py --addr 0x73c1b0 --show
python3 tools/cases.py --find 0x350 --limit 12
python3 tools/resumes.py --query production
python3 tools/correspondance.py --lookup 0x70d28c
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`,
`research/149-pastille-position.md`,
`docs/progress/relais-pastille-position.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `market.rs`, `coin_price.rs`,
`companion.rs`, `level_up.rs`, `quest.rs`, `walkers.rs`, `birds.rs`,
`crates/reborn-core/src/{tutorial,quests,village,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
(la pastille apparaît quand la production est terminée).
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Correctif + test déterministe (position de la pastille par rapport au pivot),
note `research/149-pastille-position.md`, fichier de progression. Commits par
responsabilité. **Ne pousse pas, ne fusionne pas** : termine par le **SHA
complet** (`git rev-parse HEAD`), le résultat de `./dev check`,
`git log --oneline main..HEAD` et la **commande de lancement du jeu** recopiée en
clair, avec ce que le propriétaire doit voir.
