# F — Sortie du tutoriel : niveau 2, second dialogue, fin réelle

**Détail** : [84-suite-dialogue.md](../../research/84-suite-dialogue.md), [92-marcheurs.md](../../research/92-marcheurs.md) (§ « Suite de la file Habitat »), [82-file-habitat-animal.md](../../research/82-file-habitat-animal.md).
**Fichiers à modifier** : `crates/reborn-core/src/tutorial.rs`, `quests.rs`, `game.rs`.

## Déjà établi

- `004a9a58` et `004d1930` appellent `004e7784` avec le **niveau** en `+280`
  du profil `UI+4c0` ; `006c9ea4` passe `−1`.
- En `004e77c0`, le cas 2 récupère les acteurs 0 et 1 par `006c5240`. Seul le
  **premier** est repositionné en `(8, 7)` par `0073cdfc`.
- Les directions 3 et 2 passent par `0071ed54`.
- Une attente de **1000 ms** précède le test de `004e7874`, puis la séquence
  du second dialogue (`84-suite-dialogue.md`).

## Ouvert

- **`Exhausted` n'est pas une fin** : il ne marque que la fin de la file locale
  `Habitat` + `Animal`. La fin de la file `Animal` ne démontre **ni** le
  changement de niveau **ni** l'activation de la séquence finale.
- Le déclencheur réel de la suite, ce qui écrit le niveau 2, ce qui clôt le
  tutoriel.
- Les contrôles U030 non validés : apparition des deux occupants, orientation,
  effets de pose, raccords du sol.

⚠️ N'ajoute aucun complément de progression inventé : les sauvegardes
`IceAge*` restent la référence (U019).
