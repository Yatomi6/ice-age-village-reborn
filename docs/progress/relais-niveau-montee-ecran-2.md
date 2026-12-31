# Relais niveau 2 — capture du panneau 0xb

Test ignoré hors cache. Depuis le worktree, lancer
`REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh REBORN_TEST_CAPTURE=/tmp/niv231.png bash tools/agent.sh env cargo test --locked -p reborn-app level_up_capture -- --ignored`.
Le tampon graphique du panneau seul est lu à 400 ms, sans village ni P0.
Référence de 228 recadrée à 1863 × 1048. Coordonnées locales x,y et dimensions en pixels.
Masques orange (R > 210, 90 < G < 180, B < 100), vert (G > 140, G > R, B < 90).
Cartes et éclats relevés visuellement à environ 5 px près, recouvrements compris.

| Élément | Référence | Avant | Δ x,y |
|---|---|---|---|
| Cadre | 205,364 1455×652 | 356,560 170×166 | +151,+196 |
| LEVEL | 533,178 597×164 | 568,219 556×114 | +35,+41 |
| 2 | 1213,178 123×164 | 1261,225 87×106 | +48,+47 |
| Carte 1 | 435,639 178×166 | 436,639 178×166 + cadre parasite | +1,0 |
| Carte 2 | 639,639 178×166 | 639,639 178×166 | 0,0 |
| Carte 3 | 843,639 178×166 | 843,639 179×166 | 0,0 |
| Carte 4 | 1045,639 179×166 | 1046,639 179×166 | +1,0 |
| Carte 5 | 1248,637 179×166 | 1249,637 179×167 | +1,0 |
| CONTINUE | 733,879 395×104 | 537,827 381×92 | −196,−52 |
| Éclat haut gauche | 230,400 80×108 | 1154,145 ≈100×155 | +924,−255 |
| Éclat bas | 596,723 58×94 | 1051,290 ≈90×125 | +455,−433 |
