# Consigne · lot `pastille-position-4` — la pastille est encore trop basse

Worktree `agent/pastille-position-4`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-pastille-position-3.md` et
`research/154-pastille-position-3.md` (le lot précédent, fusionné : la pastille
monte de 22 px), puis `relais-pastille-position-2.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « **C'est toujours trop bas.** »

Le lot `pastille-position-3` a appliqué le terme `h × DAT × zoom` avec
`h = −22` (la métrique `y` de la police de l'étiquette, indice `k = 1`). La
pastille est montée de 22 px à l'échelle 1 (15,4 px en boutique) — et c'est
**encore trop bas**.

## Pistes à reprendre, dans l'ordre

1. **La valeur de `h` n'est pas `−22`.** `0070bdd0` prend le **minimum** de
   trois candidats : `rect.y` du glyphe (`0078baac`), `m_dernière + m_0`,
   `m_dernière + m_1`. Le lot précédent a lu `m_1 = −22` **pour un glyphe
   latin générique** — mais le glyphe exact est `+0x132` **+ 2** (emballé par
   `0078b9a0`) : c'est un **autre indice** dans la table. Recalcule `h` avec ce
   glyphe, et vérifie aussi `rect.y` (le rectangle du glyphe, positif → il ne
   l'emporte pas) et `m_dernière` (dernière ligne).
2. **Le terme est peut-être `h × DAT × zoom` PLUS autre chose.** Relis
   `0070d28c` en entier (désassemblage brut, ELF `60d28c`) : il y a peut-être
   un second `fadd` (hauteur du sprite, module 221) que le lot n'a pas vu.
3. **L'ancrage du sprite de la pastille.** Le client dessine `Item::new(...,
   badge_point(...))` sans décalage : la bulle est-elle peinte **centrée** sur
   le point (comme `0078bf88` le fait avec les offsets de fmodule) ou depuis son
   coin haut-gauche ? Si elle doit être **centrée** (ou ancrée par le bas), il
   manque `61/2 ≈ 30` px — l'ordre de grandeur de ce qui reste.
4. **Compare avec le texte du nom** : la pastille doit se poser **au-dessus** de
   l'étiquette de nom. Le client ne dessine pas le texte du nom ; si tu peux
   calculer sa position (même table de métriques), la distance entre le haut
   du texte et la pastille donne le décalage manquant, sans capture.

## Ce qu'il faut livrer

Le décalage exact, avec la source (`fadd`/`fsub` reconstruits), et une
**description chiffrée** : attendu vs obtenu, en pixels, à l'échelle 1 et en
boutique. Ne modifie pas l'aframe `(0, −34)` sans preuve.

## Outils

```bash
python3 tools/cases.py --addr 0x70d28c --show --lines 60
python3 tools/cases.py --addr 0x70bdd0 --show --lines 120
python3 tools/cases.py --addr 0x78b9a0 --show
python3 tools/resumes.py --query pastille
```

Dump : `~/tmp/reborn-exports/all.txt`. Le désassemblage brut
`llvm-objdump -d --start-address=… --stop-address=…` sur
`~/apks/iav_work/lib/arm64-v8a/libiceage.so` (Ghidra = ELF + 0x100000) est plus
sûr que le pseudo-code pour les flottants. Ghidra : `-noanalysis` obligatoire,
`-readOnly` sur `/home/yatomi/tmp/ghidra_proj_shop`.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`,
`research/160-pastille-position-4.md`,
`docs/progress/relais-pastille-position-4.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `market.rs`, `coin_price.rs`,
`companion.rs`, `level_up.rs`, `quest.rs`, `walkers.rs`, `birds.rs`,
`crates/reborn-core/src/{tutorial,quests,village,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Correctif + test déterministe, note `research/160-pastille-position-4.md`,
fichier de progression. Commits par responsabilité. **Ne pousse pas, ne fusionne
pas** : termine par le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD` et la **commande de lancement du
jeu** recopiée en clair, avec ce que le propriétaire doit voir.
