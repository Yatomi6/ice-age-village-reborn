# 222 · `niveau2-dialogue-manny-sid` — dialogue Manny ↔ Sid après le niveau 2

Sources : `llvm-objdump -d` sur `/home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so`
(ELF `0x3e7784`–`0x3e7850`, base Ghidra = 0x100000) et `crates/reborn-app/src/loading/walkers.rs`.
`004e7784` reste non décompilable (timeout) ; son cas 2 est relu en assembleur.

1. **Position des acteurs : le client est déjà fidèle.** `3e7810` `0073cdfc(x22, 8, 7)`
   ne touche **que** l'acteur 0 (Sid) ; acteur 1 (Manny, `x23`) ne reçoit que
   `3e783c` `0071ed54(1, 2)`, `3e7844` `0071b24c`, `3e7850` `0071ed8c(1, 1)` — aucune
   case, aucun monde. `place_second_story` fait exactement cela (`at = None` pour
   l'acteur 1). Aucune écriture de zoom (`DAT_019ac320`, `UI+0x11e50`) dans le bloc :
   le cadrage n'est pas modifié ici, donc rien à corriger sans inventer.
2. **Cause du 2ᵉ retour (frame de marche sous un acteur immobile)** : `update_holding`
   ne rendait que `world` et `direction` puis laissait `tick` → `state_machine`
   rechoisir une direction au-delà de `IDLE_MS` (`0xfa1`, 4001 ms) et `0071b45c`
   reposer un index de **marche** (`1`/`0`). La position rendue cachait le pas ;
   l'animation restait une frame de marche. `0071ee64` ne tourne pas du tout pour
   l'acteur gelé : `update_holding` saute maintenant `tick` pour son index (image
   entière d'avant), ce qui garde aussi l'index d'arrêt `6` (Sid, direction 3).
3. **Test** `a_held_walker_keeps_its_stop_frame_beyond_idle_ms` : `story_stop` →
   index `6`, puis 6 images à 1000 ms avec `update_holding(…, Some(0))` : index et
   direction `0` inchangés (avant le correctif, l'index repassait à 1).
   `cargo test --locked -p reborn-app loading::` : 152 réussis, 0 échec.
4. **Reste ouvert** (aucune valeur inventée) : « mauvais côté de l'écran » et « pas
   assez gros » ne s'expliquent ni par `004e7784` cas 2 ni par un zoom de scène
   écrit dans ce bloc. Suspecter l'ancre `00499958` (zoom `DAT_019ac320` global
   contre `passage.last_zoom`, cf. U044) ou la position de départ de Manny dans le
   village (`0073bdf4`), non couverte par ce lot.
