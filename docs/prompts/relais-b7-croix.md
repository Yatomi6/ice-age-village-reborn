# Consigne · lot `b7-croix` — la croix de fermeture de la boutique

Worktree `agent/b7-croix`. Tranche 1 ouverte. **Un seul écart : B7** (nouvelle
ligne de [`ecarts-tutoriel.md`](../progress/ecarts-tutoriel.md)).

Travaille en français. Lis `AGENTS.md` (règles absolues),
`research/92-boutique.md`, `research/83-p19.md`,
[le digest B4](../evidence/B4-fond-boutique.md).

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « La **croix de fermeture de la boutique** n'est pas bien, **niveau UI**. »

Ce que montre l'écran d'origine : un bouton rond **blanc** avec une **croix
rouge** épaisse, placé en **haut à droite**, **par-dessus** le bord du panneau
P19 (la moitié du disque déborde du panneau vers l'extérieur, à cheval sur son
coin). Il est dessiné **au-dessus** de tout le reste.

## Ce qu'il faut établir

1. **La fiche du bouton** dans le panneau 19 (`19_019`) : index, planche
   (sans doute `36_0xx` ou `28_000`), frame(s) — l'état normal et l'état
   pressé ; y a-t-il une animation (`word[7]`) ?
2. **Sa géométrie** : position (ancre / coins), taille, et **le fait qu'elle
   déborde** du panneau (donc pas de `clip` sur P19).
3. **Son ordre de dessin** : elle passe après tout le contenu du panneau.
4. **Sa zone cliquable** : `00552bd4` ou l'équivalent — la zone doit suivre le
   disque, pas un rectangle plus petit.
5. **Ce que peint le client aujourd'hui** : `market.rs` ne contient sans doute
   aucune croix (ni dessin, ni hit). Vérifie le comportement actuel par le
   code et corrige.

## Outils

```bash
python3 tools/cases.py --addr 0x52adb0 --show --lines 120
python3 tools/cases.py --addr 0x5e0850 --show --lines 120
python3 tools/resumes.py --query boutique
python3 tools/correspondance.py --lookup 0x52adb0
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).

Le cache local contient les images du disque et de la croix : pour retrouver la
bonne frame, compare les tailles des frames des planches candidates.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/market.rs`,
`research/157-b7-croix.md`,
`docs/progress/relais-b7-croix.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `village.rs`, `walkers.rs`,
`birds.rs`, `coin_price.rs`, `companion.rs`, `level_up.rs`, `quest.rs`,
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

Correctif + tests déterministes (croix dessinée, débordante, cliquable, hits à
la bonne position), note `research/157-b7-croix.md`, fichier de progression.
Commits par responsabilité. **Ne pousse pas, ne fusionne pas** : termine par le
**SHA complet** (`git rev-parse HEAD`), le résultat de `./dev check`,
`git log --oneline main..HEAD` et la **commande de lancement du jeu** recopiée en
clair, avec ce que le propriétaire doit voir.
