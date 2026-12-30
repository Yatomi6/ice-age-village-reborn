# Consigne · lot `boutique-compteur` — le compteur débloqué / non débloqué de P19

Worktree `agent/boutique-compteur`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-boutique-refonte.md`, `research/95-boutique-cartes.md`,
`research/103-boutique-refonte.md` et la ligne **B1** de
`docs/progress/ecarts-tutoriel.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « Il y a un problème dans la boutique : **il n'est pas affiché le nombre
> d'entités unlocked / pas unlocked dans la section active**. »

C'est-à-dire : dans la **section (catégorie) active** de P19, l'original
affiche un **compteur** de ce qui est débloqué et de ce qui ne l'est pas — ce
compteur n'est pas rendu chez nous.

## Pistes pour l'identifier

- Les clés `.LANG` du cache qui portent « unlock » : `MarketUnlocked`,
  `Unlocked`, `Unlock`, `MarketItemUnlockLevel`, `MessageLevelUpUnlock`,
  `MessageHabitat_Unlocked_Without_Tutorial`, `VIP_ReachVIPToUnlock`… (lis-les
  **par identifiant**, le client ne contient pas le texte).
- La liste active `UI+0x10b0` (`004cff30`), la table des frames `0049437c` et
  les fiches de `19_019` (voir `research/95` et `103`). Cherche la fiche qui
  porte ce texte dans la section.
- `006aea64` (filtre/tri des offres) et `006afecc` : le compteur peut être
  calculé à partir de la même liste que le catalogue.

## Ce qu'il faut établir

1. **Quelle fiche / quel texte** affiche ce compteur, et **sa position** dans
   P19 (fiche, parent, ancrage).
2. **Le calcul** : combien de débloqués, combien de non débloqués, sur quelle
   base (niveau du joueur ? entrées de `21_002` ? le filtre de `006aea64` ?).
3. **Le format** : libellé `.LANG` exact, ordre (`n/m`, `%d/%d`, …), icône
   éventuelle.

## Outils

```bash
python3 tools/cases.py --addr 0x4cff30 --show
python3 tools/cases.py --addr 0x6aea64 --show
python3 tools/resumes.py --query débloqué
python3 tools/correspondance.py --lookup 0x6aea64
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).
⚠️ `/tmp` est un tmpfs de 7,5 Go : vérifie l'espace, supprime ta copie après.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/market.rs`,
`crates/reborn-core/src/shop.rs`,
`research/124-boutique-compteur.md`, `docs/progress/relais-boutique-compteur.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `village.rs`, `walkers.rs`,
`coin_price.rs`, `companion.rs`, `level_up.rs`,
`crates/reborn-core/src/{tutorial,quests,village,anim,progression,breeding,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`,
boutique ouverte.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Correctif + tests déterministes, note `research/124-boutique-compteur.md`,
fichier de progression. Une valeur sans source = pas de code + entrée
`UNKNOWNS`. Commits par responsabilité. **Ne pousse pas, ne fusionne pas** :
termine par le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD` et la **commande de lancement du
jeu** avec ce que le propriétaire doit voir.
