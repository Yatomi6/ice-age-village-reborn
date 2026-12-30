# Consigne · lot `v1-manny` — la case de Manny n'est pas la bonne

Worktree `agent/v1-manny`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
[le digest V1](../evidence/V1-marcheurs.md), puis
`docs/progress/relais-v1-positions.md` et `research/125-v1-positions.md`
(le lot précédent, fusionné).

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « Ils ne sont pas sur leur bonne case : **Manny est plus en bas à gauche**,
> et **Sid semble bien**. »

Donc : **Sid est correct, Manny est décalé** — il devrait être plus bas et plus
à gauche qu'il ne l'est aujourd'hui.

## Ce que le lot précédent a établi

- **acteur 0 = Sid** (slot `46_005`), **acteur 1 = Manny** (slot `46_003`) ;
- origines `006cc798` : `(10,7)` pour Sid, `(4,13)` pour Manny (masque `0x801`) ;
- au premier tick, `0065d4f0` (masque `0x6f0`, surcharge `0x6f4`) les dépose sur
  **`(10,6)`** (Sid, `0x001`) et **`(4,6)`** (Manny, `0x802`) ;
- le monde vaut `project(case) + (0, 24)` : le **coin bas** de la case
  (`0073b304` pose l'emprise 1 × 1, `0073d0ec` ne la remplace pas) ;
- directions : `1 = haut-gauche, 2 = bas-droite, 3 = bas-gauche, 4 = haut-droite`.

## Ce qu'il faut reprendre

1. **La case finale de Manny.** `(4, 6)` est-elle vraiment ce que rend la
   chaîne pour l'acteur 1 ? Rejoue `0065d4f0` depuis `(4,13)` avec les masques
   `0x6f0` / `0x6f4` : la case `(4, 6)` est-elle libre, ou le balayage doit-il
   s'arrêter ailleurs (une case `0x802` = route) ?
2. **Le décalage « plus bas à gauche »** : en isométrique, « plus bas » = `x+y`
   plus grand, « plus à gauche » = `x−y` plus petit. Cherche la case voisine qui
   satisfait ces deux conditions à partir de `(4, 6)` — par exemple `(3, 7)` ou
   `(3, 6)` — et regarde laquelle la chaîne pourrait rendre si un paramètre
   différait (origine, marque de case, ordre du balayage).
3. **Vérifie l'origine de Manny** : `(4,13)` vient de l'acteur `+0x340` — est-ce
   le bon tableau pour l'acteur 1 (le tableau est `[ (10,7), (4,13), (7,9) ]`,
   un par acteur 0, 1 et 2) ? Une erreur d'indice décalerait Manny.
4. **La projection** : le `+ (0, 24)` du coin bas — vérifie qu'il s'applique aux
   deux acteurs de la même façon (sinon l'un des deux tombe plus haut).

⚠️ Sid étant bon, **ne change rien pour lui**. Toute modification doit laisser
la case de Sid intacte — ajoute un test qui le vérifie.

## Outils

```bash
python3 tools/cases.py --addr 0x6cc798 --show --lines 90
python3 tools/cases.py --addr 0x65d4f0 --show --lines 80
python3 tools/cases.py --addr 0x73c23c --show
python3 tools/resumes.py --query acteur
python3 tools/correspondance.py --lookup 0x65d4f0
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/walkers.rs`,
`crates/reborn-app/src/loading/village.rs`,
`research/153-v1-manny.md`, `docs/progress/relais-v1-manny.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `market.rs`, `coin_price.rs`,
`companion.rs`, `level_up.rs`, `quest.rs`, `birds.rs`,
`crates/reborn-core/src/{tutorial,quests,village,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Correctif + test déterministe (case de Sid inchangée, case de Manny corrigée),
note `research/153-v1-manny.md`, fichier de progression. Une valeur sans source
= pas de code + `UNKNOWNS`. Commits par responsabilité. **Ne pousse pas, ne
fusionne pas** : termine par le **SHA complet** (`git rev-parse HEAD`), le
résultat de `./dev check`, `git log --oneline main..HEAD` et la **commande de
lancement du jeu** recopiée en clair, avec ce que le propriétaire doit voir.
