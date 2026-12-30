# Consigne · lot `b4-fond-zoom-3` — le fond de la boutique : le cadrage revient

Worktree `agent/b4-fond-zoom-3`. Tranche 1 ouverte. **Un seul écart : B4.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-b4-fond-zoom-2.md` et `research/147-b4-fond-zoom-2.md`
(le lot précédent, fusionné), puis `relais-b4-fond-zoom.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « Ce n'est toujours pas bon. »

## Où en est le fond de la boutique

Le lot précédent a corrigé deux choses et en a écarté une :

- ✅ le **pas** du pavage (235,2 × 58,8) et la **tuile peinte** (168 × 0,7 =
  117,6 × 29,4) — le facteur de feuille 2,0 n'entre que dans le pas ;
- ✅ le **fond d'effacement** : le binaire efface en **bleu ciel**
  (`glClearColor(0x3e24a4a5, 0x3f2dadae, 1, 1)` = RVB **41, 173, 255**),
  le client effaçait en (18, 22, 28) ;
- ⛔ le **cadrage de P19** : `00552ddc(UI, 1)` pose `DAT_019860d0 × (−159, −370)`
  dans l'ancre, mais appliqué seul, le coin haut de la carte tombe à `y = 327`
  et **la moitié haute de l'écran reste au fond d'effacement** (noir avant,
  bleu maintenant). Le lot l'a donc **retiré**.

## Ce que le propriétaire a décrit de l'original (capture privée, hors dépôt)

La composition attendue, décrite par le propriétaire, du haut vers le bas :

| Zone | Contenu |
|---|---|
| **haut ≈ 45 % de la hauteur** | **ciel** : dégradé bleu, plus clair en haut, plus pâle vers l'horizon |
| **ligne d'horizon ≈ 45 %** | séparation nette ciel / mer |
| **dessous, ≈ 47 %** | **mer** bleu foncé texturée (vagues), jusqu'au bas |
| **bas ≈ 8 %** | **bande de neige / banquise**, avec des blocs de glace aux deux coins bas |
| **acteurs** | **aucun** : ni Manny ni Sid visibles derrière le panneau |

Le panneau P19 occupe le centre-droit (liste de catégories verticale à gauche,
grille 3 × 2 de fiches à droite) — le décor n'est donc visible qu'autour.

C'est **exactement** ce que produit le cadrage `00552ddc(UI, 1)` =
`(−159, −370)` : la carte descend, le haut reste au **clear bleu ciel** (le ciel),
l'eau pavée occupe le milieu, la neige est le bas de la carte. **Le ciel n'est
donc pas un défaut : c'est le décor.** À toi de confirmer par la source que la
neige et la mer viennent bien de la carte et le ciel du `glClear`.

## L'hypothèse à vérifier

**Ce bleu ciel en haut de l'écran est peut-être le bon résultat.** Le binaire
efface l'image en bleu ciel à *chaque* tour (`glClear` + `glClearColor`) : c'est
la couleur de **ciel**. Un fond de boutique composé d'une bande de ciel (le
clear) et de l'eau pavée en dessous est un décor parfaitement plausible — et
c'est ce que le lot précédent a vu de ses yeux puis a interprété comme un
défaut.

À trancher par la source, pas à l'œil :

1. **Le cadrage est-il vraiment appliqué à l'ouverture de P19 ?** `00552ddc(UI, 1)`
   est appelé en tête du cas `0x13` de `005e0850` — donc oui, l'ancre devient
   `(−159, −370)` et `00869bcc` projette depuis là. Réactive le cadrage et
   regarde ce que donne la composition complète (clear bleu ciel + eau
   pavée + P19 par-dessus).
2. **L'eau doit-elle couvrir le haut ?** Regarde la valeur `y` de l'origine de
   `0052b70c` et sa borne (`00662980`, `00663794` — les coins
   `(−48, 18)`/`(105, 18)` de `SHOP_BACKDROP_CORNERS`) : avec le cadrage, la
   carte commence plus bas — est-ce que la boucle part de l'origine **du coin
   projeté** ou du haut de l'écran ? Si la boucle part du coin et va jusqu'à
   l'écran, alors le ciel reste visible au-dessus : c'est cohérent.
3. **Et les acteurs ?** Le lot précédent a montré qu'aucune garde ne les retire ;
   c'est le **cadrage** (qui les pousse sous l'écran) et **P19 dessiné
   par-dessus** (fiche 83, `36_002` frame 0, 924 × 555 à `(14, 57)`) qui les
   cachent. Donc réactiver le cadrage doit aussi régler « on les voit ».
4. **Vérifie la couverture de P19 lui-même** : `36_002` frame 0 fait 924 × 555 à
   `(14, 57)` — ne couvre pas tout l'écran : c'est le ciel + l'eau qui passent
   autour. Décris la composition attendue dans ton relais (zones et couleurs),
   pour que le propriétaire puisse comparer sans capture.

## Ce qu'il faut livrer

Le cadrage de P19 **réactivé**, avec le clear bleu ciel, et le pavage d'eau
correct — puis une **description écrite** de la composition attendue (haut =
ciel, bas = eau, P19 par-dessus). Si la source montre que le ciel ne doit pas
apparaître, dis-le avec la preuve.

## Outils

```bash
python3 tools/cases.py --addr 0x52b70c --show --lines 90
python3 tools/cases.py --addr 0x552ddc --show --lines 60
python3 tools/cases.py --addr 0x869bcc --show
python3 tools/resumes.py --query boutique
python3 tools/correspondance.py --lookup 0x52b70c
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`,
`research/152-b4-fond-zoom-3.md`,
`docs/progress/relais-b4-fond-zoom-3.md`.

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

Correctif + tests déterministes (cadrage, couverture, aucun acteur visible),
note de recherche, fichier de progression. Commits par responsabilité.
**Ne pousse pas, ne fusionne pas** : termine par le **SHA complet**
(`git rev-parse HEAD`), le résultat de `./dev check`,
`git log --oneline main..HEAD` et la **commande de lancement du jeu** recopiée en
clair, avec ce que le propriétaire doit voir.
