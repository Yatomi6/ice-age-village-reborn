# Consigne · lot `v1-batiments` — les occupants marchent sur les bâtiments fixes

Worktree `agent/v1-batiments`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
[le digest V1](../evidence/V1-marcheurs.md), puis
`docs/progress/relais-v1-collision.md` et `research/113-v1-collision.md`
(le lot précédent : la collision est jugée fidèle, le tri de dessin corrigé).

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « Ça ne va toujours pas : les entités qui marchent vont sur des emplacements
> **où il y a des bâtiments fixes**. »

Le lot précédent a établi que la grille est correctement appliquée (15 000
images simulées, aucune case non franchissable foulée) — **donc ce sont les
masques eux-mêmes qui laissent passer certains éléments**.

## Trois suspects, dans `crates/reborn-app/src/loading/walkers.rs`

1. **La table `(2, _)` contient la valeur `2`** (index `model.v144 = 2`) :

   ```rust
   (2, _) => Some([0x46, 0x44, 2, 6, 0x46, 0x46, 0x46, 0x200].get(usize::from(model.v144))…)
   ```

   or `passable()` dit `cell == 2` → **franchissable**. Identifie **quels
   éléments** prennent ce `2` (nom, type, sous-type, `v144`) sur la carte du
   profil neuf : est-ce un bâtiment fixe ?
2. **L'empreinte est inversée** dans `village_cells` :
   `width: u32::from(model.height), height: u32::from(model.width)`. Vérifie le
   sens réel (largeur/hauteur du modèle vs rectangle de la grille) sur un
   bâtiment non carré.
3. **Les plots** : `grid.release(Rect{7×7}, 0x400)` *avant* les objets. Si un
   bâtiment est posé **par le joueur** (hors `map.objects`), ou si l'ordre
   libère ce que l'objet venait d'occuper, la case redevient franchissable.

## Ce qu'il faut livrer

L'identification précise : **quel élément du cache est traversé, et pourquoi**
(masque, `v144`, `type_`, `subtype`, `occupation`). Ensuite le correctif sourcé
et son test. Si le binaire ne permet pas de trancher, la preuve du chemin
manquant + une entrée `UNKNOWNS`.

## Outils

```bash
python3 tools/cases.py --addr 0x665054 --show      # 00665054 : collision modèle
python3 tools/cases.py --addr 0x73b570 --show      # 0073b570 : masque
python3 tools/cases.py --addr 0x71f2d8 --show      # passable (recréée, hors dump)
python3 tools/resumes.py --query bâtiment
python3 tools/cases.py --find 0x284 --limit 12
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/walkers.rs`,
`crates/reborn-app/src/loading/village.rs`,
`research/116-v1-batiments.md`, `docs/progress/relais-v1-batiments.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `market.rs`, `coin_price.rs`,
`companion.rs`, `crates/reborn-core/src/{tutorial,quests,village,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Correctif + tests déterministes (un bâtiment fixe bloque le pas ; une route
reste franchissable), note `research/116-v1-batiments.md`, fichier de
progression. Commits par responsabilité. **Ne pousse pas, ne fusionne pas** :
termine par le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check` et `git log --oneline main..HEAD`.

**Commande de lancement du jeu** (à recopier dans ta réponse finale, avec ce que le propriétaire doit voir) :

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
