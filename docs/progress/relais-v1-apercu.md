# Relais `v1-apercu` — l'habitat du paresseux dès le début du tutoriel

**Résultat : le dessin de l'habitat est redevenu conditionnel, le tri est
intact.** La régression venait du lot `v1-superposition` (commit `1fe3dae`) :
l'entrée de l'habitat était passée de `extra` (chaînée au dessin) à la liste
triée `ordered`, parcourue à toutes les étapes — donc l'aperçu se dessinait
dès `Stage::Tools`.

Sources : [134-v1-apercu.md](../../research/134-v1-apercu.md).

## La condition, par la source

`00714304` (aperçu, vtable `019341a0`) et `00709928` (habitat arrivé, vtable
`01933b30`) sont des **constructeurs sans drapeau de visibilité** : ils
posent `+0x284 = 3` par `0073b304` et l'empreinte `+0x288`/`+0x28c`.
La condition n'est pas dans l'objet mais dans **son entrée dans la liste** :
`004d5a1c` (panneau) crée l'aperçu, l'insère par `00497fc8` puis le retrie
(`0073b768`), et le garde en `panneau+0x468` ; les destructeurs `0073b398` /
`0070998c` le retirent. Hors de ces états, l'objet n'est pas dans la couche 0
du tout — il n'y a pas de test par image.

Les étapes où le panneau le tient sont donc celles que le client chaînait
avant la régression : `Placement`, `HabitatDelay(_)`, `Animal`,
`AnimalPanel`, `AnimalUpdate`, `AnimalDelay(_)`, `Exhausted`. Hors de là,
l'ancienne liste `extra` était vide.

## Correctif (`crates/reborn-app/src/loading/village.rs`)

- `habitat_stage(stage)` : une seule liste, les sept étapes ci-dessus ; `draw`
  s'en sert pour `extra` (pan et centre) comme pour le filtre.
- `drawn(stage, residents)` : un objet ordinaire est toujours dessiné ;
  l'entrée d'habitat (`Placement::residents`) n'est dessinée que pendant les
  étapes de pose. La boucle de `draw` l'écarte par `continue` **avant** le
  calcul du pivot.
- L'entrée **reste dans `keys`/`objects`** : le tri par clé (`0073dd6c`,
  priorité `0073b304`, moitié d'empreinte `0073d0ec`) continue de faire passer
  un marcheur devant ou derrière l'habitat. Seul le dessin est filtré.
- Les occupants et l'effet (`0070c830`, `0070b34c`) restent attachés à
  l'entrée (`if obj.residents`) : l'entrée étant déjà filtrée, ils ne peuvent
  plus se dessiner hors des étapes de pose.

## Test déterministe

`loading::village::tests::the_habitat_preview_is_not_drawn_before_placement` :
- faux pour l'habitat à `Tools`, `Shop`, `Market`, `OutsideCases`, vrai pour
  un objet ordinaire aux mêmes étapes ;
- vrai à `Placement`, `HabitatDelay(0)`, `Animal`, `AnimalPanel`,
  `AnimalUpdate`, `AnimalDelay(0)`, `Exhausted` ;
- insertion triée réelle (marcheur `0x03084001`, habitat `0x030b4000`) :
  l'entrée reste dans la liste, mais au début seul le marcheur est dessiné.

## Contrôles

- `cargo test --locked -p reborn-app loading::village` : 37 tests, 0 échec
  (dont le nouveau).
- Application lancée sur le cache (`REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1
  ./dev run /var/tmp/reborn-p55.qVWSpREh`, binaire `target/debug/reborn-app`),
  sans erreur : « Projection de contrôle de start.data, 762 placements dont 2
  marcheurs actifs. » puis « Tutoriel Habitat Shop (006faf54) » — l'étape où
  l'aperçu apparaissait à tort ; l'entrée y est désormais dans le tri sans être
  dessinée.
- Aucune capture (consigne) : le propriétaire juge l'écran.

## Ce qui reste ouvert

- La machine d'état de `004d5a1c` (10 348 octets) n'a pas été déroulée jusqu'à
  sa table d'états : on conserve la liste d'étapes déjà sourcée par les lots
  précédents, celle du client avant la régression.
- L'écart de superposition lui-même (habitat devant/derrière un marcheur) n'est
  pas re-vérifié ici : il relève du lot `v1-superposition`.

## Commandes

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
cargo test --locked -p reborn-app loading::
./dev check
```
