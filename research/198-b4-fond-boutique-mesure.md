# 198 — B4 : mesure du fond boutique
Capture propriétaire `/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_17-29-27-waydroid.png` (hors dépôt), 1914 × 1048 ; viewport actif x=25..1887, y=0..1047.
`loading.rs` fixe `REFERENCE_HEIGHT=640` ; le facteur est 1048/640 = 1,6375 et la largeur logique active ≈1138.
Le cadre P19 sourcé 924 × 555 à (14, 57) se projette à ≈1513 × 909 px, autour de (193, 93), à ±15 px.
La transition ciel/eau est progressive vers y≈520–540 ; l’origine codée y=327 se projette à 535,5 px, compatible avec la capture.
À x=50, le ciel passe de RGB (42,163,229) à y=0 à (103,204,237) à y=250 : la capture ne montre pas le `SKY` uniforme du client.
À x=1800, un nuage est visible à y=400 ; aux deux marges, la neige apparaît vers y=990 après l’eau encore visible à y=950.
`village.rs:1531–1603` efface avec `SKY`, peint `/58` eau en boutique et saute les boucles `ground_frames` / `plot_layers`.
Le dump situe `004cff30` entre `004cfef0` et `004d0208` dans `00494228`; l’extrait borné de `0051ad10` n’attribue pas les décors périphériques à une passe.
À proposer en U044 : identifier les passes/assets du ciel, des nuages et du bord neige/rochers ; le pas horizontal 235,2 × 1,6375 ≈ 385 px est source-cité mais non mesurable directement (bandes latérales ≈168/181 px).