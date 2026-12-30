# Relais — lot `quete-objectifs` (objectifs de quête)

Consigne : [relais-quete-objectifs.md](../prompts/relais-quete-objectifs.md).
Preuves, tables et adresses : [176](../../research/176-quete-objectifs.md).

## Résultat

- La liste d'objectifs du propriétaire est **P8** (`19_008`, 23 fiches),
  dessinée par `0055e500` / `00561d64` / `00569a10` / `006ce860` et déjà
  implémentée dans `crates/reborn-app/src/loading/quest.rs` (`Panel`,
  `TaskList`). Ce fichier est **interdit** à ce lot : aucune correction n'y
  a été appliquée. La couche P0 (`19_000`) ne porte que le tiroir GOALS
  (fiches 39–51), non dessiné par le client.
- `hud.rs` : `position()` appliquait la branche `x*width/960 − x` aux fiches
  39 à 51 du tiroir GOALS ; la source `005536bc` (drapeau 0) garde `x` de
  table. Bras `39..=51 => 0` ajouté + test `quest_drawer_anchors_keep_table_x`.
- `cargo test --locked -p reborn-app hud` : 46 tests passés, 0 échec.

## Reste à appliquer dans `quest.rs` (intégrateur)

1. **Coche accomplie** : fiche 14 (`24_004` frame 285, bornes −40, −35,
   83 × 66), position `relative + (1567, 262)` (`006ce860`, condition
   `cible ≤ compteur`). Inatteignable sur le profil neuf (0/1).
2. **Zones de texte** : fiche 17 (527 × 86, en cours non sautable), fiche 16
   (423 × 86, accomplie), fiche 15 (350 × 86, sautable) — `006ce860`,
   `uVar25` = 0x11 / 0x10 / 0xf. Profil neuf : fiche 17.
3. **Bouton GoTo** (fiches 19/20, `Quest_GoToBTN`) : bloqué par `0050d0e4`
   (U038). **Bouton Skip** (fiches 21/22, `MainSkip` / `Quest_SkipBTN`) :
   `006d03fc`, hors profil neuf.

## Entrées `UNKNOWNS` proposées

- **U040** — Tiroir de quêtes GOALS de P0 (`19_000`, fiches 39 à 51) :
  contenu et texte des six entrées (icônes sprite 4 frame 358, zones
  parallèles 62 × 64), décalage et animation de glissement (`UI+0xa28`),
  sens de `word[7] = 1` sur les libellés. Source attendue : `004cfbf8`,
  `004e501c`–`004e5058`, `4d0208`, `6c89b0` ; [176](../../research/176-quete-objectifs.md).
- **U041** — P8 (`19_008`) : coche fiche 14 et variantes de zone de texte
  15/16 absentes de `quest.rs` (source `006ce860` connue, fichier interdit
  à ce lot) ; conditions de clic des boutons GoTo 19/20 et Skip 21/22
  (`006cddc0`, `0050d0e4`, `006d03fc`, `UI+12010`), renvoi U038.

## Vérification

`cargo test --locked -p reborn-app hud` puis `./dev check` en fin de lot.
Comme la consigne le demande, pas de capture ni de validation visuelle.

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/quete-objectifs
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
