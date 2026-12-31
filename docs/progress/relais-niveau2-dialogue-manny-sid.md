# Relais · lot `niveau2-dialogue-manny-sid`

Preuve : [research/222](../../research/222-niveau2-dialogue-manny-sid.md) (assembleur
`/home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so`, hors dépôt, ELF
`0x3e7784`–`0x3e7850`). Base : `agent/niveau2-dialogue-manny-sid` = `c82a06e`.

## Établi

1. **Retour 1 (« mauvais côté », « pas assez gros ») : le client est fidèle.**
   `0073cdfc` n'est appelé que pour l'acteur 0 (case `(8, 7)`) ; Manny (acteur 1)
   ne reçoit que la marche, la cible et l'arrêt — `place_second_story` fait déjà
   cela. Aucune écriture de zoom dans le bloc : aucun changement codé, pour ne pas
   inventer de valeur.
2. **Retour 2 (immobile mais sur une frame de marche) : corrigé.** C'était
   `update_holding` (`walkers.rs`) : il rendait `world` et `direction` mais
   laissait la machine d'état rechoisir une direction après `IDLE_MS` (4001 ms)
   et reposer un index de marche.

## Modification (`walkers.rs` seul)

- `update_holding` saute `tick` pour l'index de l'acteur gelé (0071ee64 ne tourne
  pas pour lui : l'image entière d'avant est conservée), au lieu de ne rendre que
  position + direction.
- Test `a_held_walker_keeps_its_stop_frame_beyond_idle_ms` : après `story_stop`
  (index d'arrêt `6` pour Sid, direction 3), six images à 1000 ms laissent
  l'index et la direction `0` intacts.

## Vérifications

- `cargo test --locked -p reborn-app loading::` : **152 réussis**, 0 échec, 2 ignorés.
- `./dev check` : une seule exécution en fin de lot (voir le rapport de fin de lot).
- Aucun essai graphique ici : le propriétaire juge à l'écran.

## Entrées `UNKNOWNS` à ajouter (fichier hors périmètre)

- U045 — dialogue niveau 2 : le propriétaire voit Manny et Sid « du mauvais côté »
  et « pas assez gros », alors que `004e7784` cas 2 (ELF `0x3e7784`–`0x3e7850`) ne
  repositionne que Sid (`0073cdfc`, case (8,7)) et n'écrit aucun zoom. Suspecter
  l'ancre `00499958` (zoom global `DAT_019ac320` contre `passage.last_zoom`, cf.
  U044) ou la position de départ de Manny. Aucune capture privée pour trancher.
- U046 — `0071ee64` est-il sauté pour l'acteur gelé dans son ensemble (animation,
  cible, horloges) ou seulement position + direction ? Le client saute désormais
  tout `tick` pour cet acteur ; l'essai à l'écran du propriétaire tranchera.

## Commandes

```bash
cargo test --locked -p reborn-app loading::
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
./dev check
```
