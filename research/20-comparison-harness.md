# 20 — Harnais de comparaison des captures (original vs Reborn)

Décidé le 26 décembre 2026 (action 3 du plan `18-plan-decompilation-1to1.md`).
Objectif : mesurer objectivement l'écart visuel entre le jeu original (émulateur
Android / Waydroid) et le client Reborn, sans dépendance externe.

## Outil

`tools/compare_captures.py` (Python 3 stdlib uniquement : `zlib`, `struct`,
`json`) :

```bash
python3 tools/compare_captures.py ORIGINAL.png REBORN.png [--diff diff.png]
                                  [--threshold 8] [--crop X,Y,W,H]
```

- décode les PNG 8 bits RGB/RGBA/gris/palette non entrelacés ;
- exige la même résolution, sinon code retour 1 + JSON d'erreur ;
- calcule `mae` (erreur absolue moyenne par canal), `psnr`, `diff_ratio`
  (fraction de pixels dont l'écart max par canal dépasse `--threshold`),
  `max_diff` ;
- `--diff` écrit une image de différence (pixels divergents en rouge, original
  assombri ailleurs) ;
- `--crop X,Y,W,H` pour ne comparer qu'une zone (HUD, panneau, sprite).

Vérifié sur les captures de référence `~/apks/iav_screen*.png` :

```
iav_screen.png vs iav_screen.png        -> mae 0.0, psnr inf, diff_ratio 0.0
iav_screen.png vs iav_screen_xp.png     -> mae 5.86, psnr 20.94, diff_ratio 0.1619
```

## Protocole de capture

1. **Original** : lancer le jeu dans Waydroid/émulateur en résolution native
   connue, capturer l'écran (ex. `waydroid shell screencap -p > orig.png`).
2. **Reborn** : lancer `cargo run --release -p reborn-app`, forcer le même écran
   (`REBORN_MODE=...`), capturer avec `grim` (Hyprland) ou l'outil de capture
   du compositeur.
3. Normaliser : même résolution (redimensionner la capture Reborn ou crop la
   zone utile), même échelle (`F` = échelle native).
4. Lancer `compare_captures.py` et attacher le JSON + l'image de différence à la
   note de validation.

## Limites actuelles

- Aucun critère de succès chiffré n'est fixé tant que l'interface 1:1 n'est pas
  calée (phase suivante du plan).
- Les captures automatiques depuis Waydroid ne sont pas encore scriptées
  (conteneur actuellement `FROZEN` sur la machine) ; le harnais fonctionne dès
  que les deux PNG existent.
- Les captures de référence disponibles (`~/apks/iav_screen*.png`, 938×522)
  servent de base de comparaison ; les captures Reborn correspondantes restent
  à produire écran par écran.
