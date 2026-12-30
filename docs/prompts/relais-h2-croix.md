# Consigne · lot `h2-croix` — la croix rouge disponible pendant la pose guidée

Worktree `agent/h2-croix`. Tranche 1 ouverte. **Un seul écart : H2.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
[le digest H2](../evidence/H2-croix.md), puis
`research/81-marche-placement.md`, `research/85-effets.md`,
`docs/progress/relais-h1-emplacement.md` (le lot voisin, en parallèle).

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « **La croix rouge ne devrait pas être disponible pendant le placement, car
> c'est le tutoriel.** »

Pendant la **pose guidée** du tutoriel, l'annulation ne doit pas être
accessible : dans l'original, la croix n'est pas là (ou pas cliquable). Notre
client l'affiche et/ou la laisse cliquer.

## Ce qu'il faut établir, séparément

1. **La visibilité** : quelle condition masque la croix pendant la pose guidée ?
   Cherche l'écriture du champ correspondant et ses appelants
   (`tools/cases.py --find`, puis `--called-by`).
2. **La zone cliquable** : indépendante de la visibilité. Une croix invisible
   mais cliquable reste un défaut — vérifie le test d'appui.
3. **L'état inverse** : la **pose libre** (hors tutoriel) où la croix doit être
   disponible. C'est le test qui prouve que tu n'as pas juste supprimé le
   bouton.

## Point de départ

Le circuit de pose complet est dans le digest H1 : `004d68c0`, `00498d84`,
`004da8c4`, `00531dc4`, `0065d4f0` ; le panneau de pose est P19 (voir
`research/95-boutique-cartes.md`, `103-boutique-refonte.md`) et la croix est
dans une de ses fiches. `research/81-marche-placement.md` note que `004d1394`
annule `UI+11ff5` — ce qui ne prouve pas le solde.

## Outils

```bash
python3 tools/cases.py --addr 0x4d1394 --show
python3 tools/cases.py --called-by 0x4d1394
python3 tools/resumes.py --query annulation
python3 tools/correspondance.py --lookup 0x4d1394
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).
⚠️ `/tmp` est un tmpfs de 7,5 Go : vérifie l'espace, supprime ta copie après.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`,
`crates/reborn-app/src/loading/market.rs`,
`crates/reborn-core/src/tutorial.rs`,
`research/128-h2-croix.md`, `docs/progress/relais-h2-croix.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `coin_price.rs`, `companion.rs`,
`level_up.rs`, `walkers.rs`,
`crates/reborn-core/src/{quests,village,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

⚠️ Le lot `h1-emplacement` (autre agent) touche `village.rs` et
`tutorial.rs` : garde ton diff **minimal**.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Correctif + tests déterministes (croix absente en pose guidée, présente en
pose libre, zone cliquable cohérente), note `research/128-h2-croix.md`, fichier
de progression. Une valeur sans source = pas de code + entrée `UNKNOWNS`.
Commits par responsabilité. **Ne pousse pas, ne fusionne pas** : termine par le
**SHA complet** (`git rev-parse HEAD`), le résultat de `./dev check`,
`git log --oneline main..HEAD` et la **commande de lancement du jeu** avec ce
que le propriétaire doit voir.
