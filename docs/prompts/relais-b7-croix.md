# Consigne · lot `b7-croix` — la croix de fermeture de la boutique

Worktree `agent/b7-croix`, remis sur `main` = `7dee3c4`. Tranche 1 ouverte.
**Un seul écart : B7** (`docs/progress/ecarts-tutoriel.md`).

Travaille en français. Lis `AGENTS.md` puis, et seulement :
`docs/progress/ecarts-tutoriel.md` (ligne B7), `research/92-boutique.md`
(section de fermeture) et `docs/evidence/B4-fond-boutique.md`.

Toutes les valeurs viennent de l'APK. Tu peux **capturer ton propre écran** pour
vérifier (`DISPLAY=:0`, pas de `xvfb-run` : `./dev run … &` puis
`DISPLAY=:0 magick import -window root /tmp/shop.png`, hors dépôt).

## Le retour du propriétaire (essai du 30 décembre)

> « La **croix de fermeture de la boutique** n'est pas bien, **niveau UI**. »

Ce que montre l'écran d'origine : un bouton rond **blanc** avec une **croix
rouge** épaisse, placé en **haut à droite**, **par-dessus** le bord du panneau
P19 (la moitié du disque déborde du panneau vers l'extérieur, à cheval sur son
coin). Il est dessiné **au-dessus** de tout le reste.

## Ce qu'il faut établir

1. **La fiche du bouton** dans le panneau 19 (`19_019`) : index, planche
   (sans doute `36_0xx` ou `28_000`), frame(s) — état normal et état pressé ;
   y a-t-il une animation (`word[7]`) ?
2. **Sa géométrie** : position (ancre / coins), taille, et **le fait qu'elle
   déborde** du panneau (donc pas de `clip` sur P19).
3. **Son ordre de dessin** : elle passe après tout le contenu du panneau.
4. **Sa zone cliquable** : `00552bd4` ou l'équivalent — la zone doit suivre le
   disque, pas un rectangle plus petit.
5. **Ce que peint le client aujourd'hui** : `market.rs` ne contient sans doute
   aucune croix (ni dessin, ni hit). Vérifie le comportement actuel par le code
   et corrige.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/157-b7-croix.md` et **commite après chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Budget de contexte — règles absolues

1. **Chaque commande est bornée** : `| head -40`, `--lines 40`, `grep -m 5`,
   `sed -n '100,140p'`. Jamais plus de 40 lignes de sortie.
2. **Jamais** le corps d'une fonction décompilée en entier ; 40 lignes sur la
   zone utile, ou 40 instructions de désassemblage par tranche.
3. **Délègue toute exploration longue** à un `subagent` (`scout`, lecture
   seule) : question précise, réponse exigée en **10 lignes maximum**
   (adresses, valeur, confiance). Ne lis pas ses sorties intermédiaires.
4. **Écris après chaque constat** : 5 lignes dans `research/157-b7-croix.md`
   puis `git commit`. Jamais plus de 3 étapes sans commit.
5. **À la moitié de ta fenêtre** (ou après 15 échanges) : arrête, écris,
   commite, rends le relais avec ce qui est acquis.

## Outils

```bash
python3 tools/cases.py --addr 0x52adb0 --show --lines 60
python3 tools/cases.py --addr 0x5e0850 --show --lines 60
python3 tools/resumes.py --query boutique | head -20
python3 tools/correspondance.py --lookup 0x52adb0
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).

Le cache local contient les images du disque et de la croix : pour retrouver la
bonne frame, compare les tailles des frames des planches candidates.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/market.rs` ;
- un **nouveau** `research/157-b7-croix.md` (165–170 sont pris) ;
- `docs/progress/relais-b7-croix.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `village.rs`, `walkers.rs`,
`birds.rs`, `coin_price.rs`, `companion.rs`, `level_up.rs`, `quest.rs`,
`ecran_demarrage.rs`, `crates/reborn-core/**`, `crates/reborn-render/**`,
`crates/reborn-formats/**`, `crates/reborn-import/**`, `tools/**`,
`Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`, `main.rs`.

## Livrables

1. Correctif + tests déterministes (croix dessinée, débordante, cliquable,
   hits à la bonne position) ; `cargo test --locked -p reborn-app market`
   pendant le travail.
2. Note `research/157-b7-croix.md` + `docs/progress/relais-b7-croix.md`.
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
