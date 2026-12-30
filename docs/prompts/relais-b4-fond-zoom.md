# Consigne · lot `b4-fond-zoom` — zoom du fond de la boutique et acteurs derrière

Worktree `agent/b4-fond-zoom`. Tranche 1 ouverte. **Un seul écart : B4.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-b4-fond-image.md` et `research/140-b4-fond-image.md`
(le lot précédent, fusionné : le fond d'eau est peint), puis
`research/133-b4-fond-boutique.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « C'est mieux pour l'arrière-plan, mais **l'image de fond n'est pas zoomée
> correctement** et **on voit les oiseaux et les personnages qui marchent
> derrière**, alors qu'on ne devrait pas. »

Deux défauts à corriger sur le même écran (boutique P19 ouverte) :

1. **l'échelle du fond** (l'eau répétée) n'est pas celle de l'original ;
2. **les acteurs (marcheurs, oiseaux) restent visibles derrière la boutique**
   alors que l'original ne les y montre pas.

## Ce que le lot précédent a établi

- En boutique, `0052adb0` prend son `else` (`UI+0x1204f` levé, `UI+0x11fe8`
  nul) et appelle **`0052b70c`**, qui **répète la frame 32 de `58_006`**
  (deux bandes d'eau 168 × 42) sur tout l'écran, à la place du sol.
- Ordre : l'eau (`0052b70c`) → objets triés (`0052bde0`/`00551f60`) →
  panneaux (`005f68d0`, P0 puis P19).
- `DAT_019ac320 = 0.7` (`00552ddc`) multiplie **les tuiles d'eau** et la
  projection des objets (`00869bcc`).
- Le fond est un pavage (`SHOP_BACKDROP_TILE` 168 × 42, coins (−48, 18) et
  (105, 18) dans `village.rs`).

## Pistes pour les deux défauts

1. **Zoom du fond** : le pavage doit-il être projeté avec `0.7` (le facteur de
   `00552ddc`), avec `zoom × UI+0x11e50`, ou avec l'échelle de scène
   (`004c78b8` = 0,5) ? Vérifie la valeur passée à `00869bcc` pour ces tuiles
   et la taille du pavé à l'écran. Si la frame fait 168 × 42 **à l'écran**, le
   pavage doit couvrir 1170 × 640 — compte les répétitions attendues.
2. **Acteurs derrière** : dans l'original, `0052b70c` remplace le sol, mais
   **la liste triée des objets (`00551f60`) contient-elle les marcheurs et les
   critters dans ce mode ?** Vérifie la garde qui les retire (probablement la
   même que celle qui change la couche du sol : `UI+0x1204f` levé) — et applique
   la même dans `village.rs` pour `walkers` et `birds`.
3. **Ne casse pas** : vérifie que le village revient normalement à la fermeture
   de P19 (le drapeau retombe, comme dans `004bcc38` cas `0x13`).

## Outils

```bash
python3 tools/cases.py --addr 0x52b70c --show --lines 90
python3 tools/cases.py --addr 0x869bcc --show
python3 tools/cases.py --called-by 0x52b70c
python3 tools/resumes.py --query fond
python3 tools/correspondance.py --lookup 0x52b70c
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).
⚠️ `/tmp` est un tmpfs de 7,5 Go : vérifie l'espace, supprime ta copie après.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`,
`research/143-b4-fond-zoom.md`, `docs/progress/relais-b4-fond-zoom.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `walkers.rs`, `birds.rs`,
`market.rs`, `coin_price.rs`, `companion.rs`, `level_up.rs`, `quest.rs`,
`crates/reborn-core/src/{tutorial,quests,village,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`,
boutique ouverte.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Correctif + tests déterministes (échelle du pavage, aucun acteur dessiné en
mode boutique, village intact à la fermeture), note `research/143-b4-fond-zoom.md`,
fichier de progression. Une valeur sans source = pas de code + `UNKNOWNS`.
Commits par responsabilité. **Ne pousse pas, ne fusionne pas** : termine par le
**SHA complet** (`git rev-parse HEAD`), le résultat de `./dev check`,
`git log --oneline main..HEAD` et la **commande de lancement du jeu** recopiée en
clair, avec ce que le propriétaire doit voir.
