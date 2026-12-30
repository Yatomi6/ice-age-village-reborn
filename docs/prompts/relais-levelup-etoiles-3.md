# Consigne · lot `levelup-etoiles-3` — suite du panneau `0xb`

Worktree `agent/levelup-etoiles-3`, créé sur `main` = `7c0f0fa`. Tranche 1
ouverte. **Un seul point : l'écran de montée de niveau.**

Travaille en français. Lis `AGENTS.md` (règles absolues), puis **dans cet
ordre et sans relire le reste** :

1. `docs/progress/relais-levelup-etoiles-2.md` (relais du lot précédent,
   **intégré** : `7c0f0fa`) ;
2. `research/162-levelup-etoiles-2.md` (l'inventaire complet : ne le refais pas) ;
3. `docs/prompts/relais-levelup-etoiles-2.md` seulement si un chiffre manque.

Le lot précédent a été **interrompu par la fenêtre de contexte**. Son
inventaire est acquis : ne refais ni le balayage des 113 tables `19_*.bin`, ni
le relevé des couleurs, ni la chaîne `00526f88 → 00497640(0xb) → 005e0850`.
Écris tôt dans `research/167-levelup-etoiles-3.md` et commite par petits pas
pour ne pas reperdre le fil.

## Ce qui reste, en deux questions

### 1. La couverture plein écran — **nouvelle piste : le canevas logique**

Le lot précédent conclut que la source ne donne que **81,56 % × 92,34 %**
(`30_001` frame 0 = 783 × 591, seule fiche étirée, aucun voile) et n'a rien
trouvé de plus. **La piste qui n'a pas été instruite est la suivante, et elle
tient debout :**

- le code (client comme notes) prend **960 × 640** comme canevas logique
  (`stretch()` divise par 960 en largeur et par 640 en hauteur,
  `crates/reborn-app/src/loading/level_up.rs` ~l. 95) ;
- or la capture de l'original fait 1168 × 730, soit **960 × 600** exactement
  (1,2167), déjà établi en `research/163` §5. **600 ≠ 640** ;
- si l'original projette le canevas 960 × 640 sur un écran 960 × 600 en
  **rognant 20 px en haut et 20 px en bas** (mise à l'échelle par la largeur,
  centrage vertical), le fond 783 × 591, posé à `y = 24,5` dans le canevas,
  tombe entre `y = 4,5` et `y = 595,5` de l'écran visible : **98,5 % de la
  hauteur au lieu de 92,34 %**. C'est exactement « le panneau prend tout
  l'écran » pour l'axe vertical.

À établir, chiffres en main :

1. **Le mapping canevas → écran dans le binaire** : facteur d'échelle
   (`DAT_01986960`, `DAT_0198695c`, `DAT_019860d0`), rognage ou bandes
   (lettrage), `glScissor`/`glViewport` (`0073f004`, `0073f140`), et ce que
   devient `y = 0..640` sur un écran 1,6:1. Relis `005f68d0` / `005f4b2c` /
   `0073f208` sous cet angle, pas celui du voile.
2. **La mesure sur la capture de l'original** : marge réelle autour du panneau
   en haut, en bas, à gauche, à droite (masques de couleur, comme en 163 §5.1 ;
   précision ± n px, ramenée au canevas 960 × 600). Une marge verticale
   d'environ 4 px valide le rognage ; une marge de ~25 px le réfute.
3. **Le client fait-il le même mapping ?** Cherche la projection du canevas
   logique dans la fenêtre (`crates/reborn-app/src/`, `reborn-render`) : si le
   client **ajuste** (fit) au lieu de **rogner** (crop), c'est le mapping qu'il
   faut corriger, et **pas** la géométrie du panneau.

Si le rognage est confirmé, corrige le mapping (fichier autorisé ci-dessous) et
prouve-le par un test déterministe (canevas 960 × 640, écran 960 × 600, marge
attendue).

### 2. Les étoiles bleues — **nouvelle piste : l'émetteur hors fiches**

`research/162` a établi l'inventaire et laissé **une piste précise** :

- `36_004` (le sprite du titre du panneau) porte **trois animations d'étoile
  bleue de 19 frames : anim 9 (23–41), anim 10 (42–60), anim 11 (61–79)** ;
- `24_001` anims 7–19 = petites étoiles bleues (8 × 7) ;
- **aucune fiche** de `19_011` ne les cite, aucune écriture de `word[7]` de
  `005e0850` cas `0xb` ne les pose.

Cherche donc **le code hors fiches** :

1. Les **autres créateurs de lecteur** : `operator_new(0x38)` suivi de
   `00856494(lecteur, &sheet(...), 0, 0)` — `004c8b64` en crée un pour le fond
   de la boutique ; cherche les mêmes créations dans `005e0850` cas `0xb`,
   `004d1858` (CONTINUE), `005f4b2c`, et dans les lecteurs d'**effet**
   (`+0x118` de `46_000`, cf. `research/85`).
2. Les appels `0085664c(lecteur, anim, boucles, force)` avec `anim ∈ {9, 10, 11}`
   et tout `006e17c8("/36", 4)` / `006e17c8("/24", 1)` — qui les demande ?
3. `004e7784` (non décompilé, 35 700 octets) : le lot 162 n'a scanné que ses
   cibles `BL`. Sous cet angle, désassemble-le par tranches
   (`llvm-objdump --start-address`) et cherche les mêmes motifs
   (`0x38` + `856494`, constantes `9`, `10`, `11`, adresses de `36_004`).
4. La **barre d'XP du HUD** (`19_000`) : les étoiles peuvent être celles qui
   volent vers le compteur au moment du gain (`UI+0xb08` = palier). Regarde qui
   anime les fiches du HUD pendant `UI+0x8f4 = 2` (le fondu de 350 ms).

**Livre** : si un émetteur est trouvé (adresse + table + condition), implémente
l'animation avec un test déterministe ; sinon, liste les deux entrées
`UNKNOWNS` déjà proposées par le lot 162 (couverture, étoiles) telles quelles
dans ton relais, avec les nouvelles mesures négatives.

## Outils

```bash
python3 tools/cases.py --addr 0x5e0850 --show --lines 200
python3 tools/cases.py --addr 0x856494 --show --lines 60
python3 tools/cases.py --addr 0x85664c --show --lines 40
python3 tools/cases.py --dossier 0x36
python3 tools/resumes.py --query étoile
/usr/bin/llvm-objdump -d --start-address=0x4e7784 --stop-address=0x4f0c00 \
  ~/apks/iav_work/lib/arm64-v8a/libiceage.so | head -200
```

(Adresse Ghidra = vaddr ELF + `0x100000`.) Dump : `~/tmp/reborn-exports/all.txt`.
Ghidra seulement s'il ne répond pas — `-noanalysis` obligatoire, `-readOnly`
sur `/home/yatomi/tmp/ghidra_proj_shop`.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/level_up.rs` ;
- la projection du canevas si elle est ailleurs : **demande-le dans ton relais**
  plutôt que d'écrire hors périmètre (`crates/reborn-render/**` et
  `crates/reborn-app/src/main.rs` sont interdits) ;
- un **nouveau** `research/167-levelup-etoiles-3.md` (165 et 166 sont réservés
  aux lots `b4-eau-animee-2` et `pastille-position-6`) ;
- `docs/progress/relais-levelup-etoiles-3.md`.

**Interdits** : `loading/intro.rs`, `loading/village.rs`, `loading/hud.rs`
(sauf nécessité absolue : demande dans le relais), `loading/market.rs`,
`coin_price.rs`, `companion.rs`, `quest.rs`, `walkers.rs`, `birds.rs`,
`crates/reborn-core/**`, `crates/reborn-import/**`, `tools/**`,
`Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md`, `docs/progress/board.md`, `docs/prompts/**`.

## Méthode et livrables

Reproduis avec `bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
jusqu'à la montée de niveau. Pendant le travail :
`cargo test --locked -p reborn-app level_up`. **`./dev check` seulement à la fin.**

Correctif + tests déterministes, note `research/167-levelup-etoiles-3.md`,
fichier de progression. Commits par responsabilité. **Ne pousse pas, ne fusionne
pas.** Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement recopiée en clair avec ce que le propriétaire doit
voir.
