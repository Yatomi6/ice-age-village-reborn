# 235 — le minuteur de récolte de l'attraction du profil neuf

Le minuteur de production n'appartient pas à la classe de l'habitat mais à
**tout objet** porteur d'une durée de modèle : `0073dba0(obj)` lit
`[modèle+0xe8]` (pour nous `21_001` `ints[0]`, mêmes valeurs que
`0070f1f4`/`0073b5fc`) divisé par `[DAT_019ac2d8+0x920]`, et le compare au
temps écoulé depuis **`[objet+8]`**, l'instant de naissance de l'objet posé
par `0073d19c`. `0070f1f4` rend `2` dès que le restant est retombé à zéro ;
`0070fd9c` lève alors `+0x2a6` et `0070d28c` blitte la pastille `24_004`
animation `0x2e` (image 185) au point `0073c1b0` décalé par l'aframe
(`00856964`) puis par `DAT_019ac320 × zoom × [objet+0x350]`. La pastille est
donc la même pour un habitat et pour une attraction (research/130).
`crates/reborn-app/src/loading/village.rs` : `Placement::production_ms`
(`ints[0]` du modèle) et `attraction_start_ms`, posé à `p6_clock::now_ms()`
au chargement ; la pastille de l'attraction suit celle de l'habitat dans la
liste triée ; `harvest_attraction(now)` repose l'origine (`0073d19c`).
