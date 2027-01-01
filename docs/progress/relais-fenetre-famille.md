# Relais · lot `fenetre-famille` — voile et taille de P24/P8 (point 15)

Base `e075a53`, branche `agent/fenetre-famille`. Sources : `005f68d0` (cas
`0x18` et `8`) + `FUN_00740224`, tables `19_024`, `19_008`, `28_002`,
`36_000`, `28_000` du cache privé, `006e1844` (facteur 1,33 sur `/28` entrée 2).
Voir `research/117`, `research/279`, `research/281`.

## Ce qui est établi

- La fenêtre bleue « vie de famille » est **P24 Intro** (`19_024`, id `0x18`,
  titre `Quest_Title_Breeding1`, FR « LA VIE DE FAMILLE ») ; **P8** (`19_008`,
  id `8`) porte le même titre et le même voile.
- `005536bc` : ancre de la fiche 1 à `(580·w/960, 333)` ; `28_002` frame 48
  (bornes `-271,-160,543,321`, `FillRect` bleu 488×300) à 1,33 → panneau
  722×427 u et bleu 649×399 u ; texte fiche 2 (556×275) centré sur le bleu
  (écart 0,07 u) ; bouton `28_000` f4 (310×72) centré à 2,1 u. En 1,0, le
  texte déborde du bleu : c'était l'état du 30 décembre, corrigé par
  `f0e1dc9` (HD 1,33) le 1er janvier.
- `005f68d0` : rectangle plein écran `0x66ffffff` avant `0055e500`, soit
  RGBA (255, 255, 255, 102) — blanc à 40 %. Aucun voile foncé pour P24/P8.

## Changements (`quest.rs` seulement)

- `SCRIM = (255, 255, 255, 0x66)` et `scrim_color()`.
- `Picture::sheet_scale` : 1,33 pour l'id 202, 1,0 sinon.
- `Panel::draw` : `draw_rectangle(0, 0, screen_width(), screen_height(),
  scrim_color())` au début, avant la boucle des fiches (Intro et Tasks).
- Tests : géométrie pure 1280×720 et 1920×1080 ; couleur du voile ; test
  ignoré cache `p24_scrim_capture` (pixels coins ≈ 102, bleu ≈ 41/172/255,
  captures).

## Vérification

- `cargo test --locked -p reborn-app quest` : 19 passés, 0 échec, 4 ignorés
  (dont `p24_scrim_capture` et `p24_geometry_fits_hd_scale_on_1280x720_and_1920x1080`).
- Suite non ignorée complète du binaire de test : 312 passés, 0 échec,
  32 ignorés.
- Captures du test ignoré (Xvnc GLX + Mesa, 1280×720 et 1920×1080), hors Git
  dans `target/fenetre-famille-captures/` (`target/` est ignoré) :
  `p24-intro-1280x720.png`, `p24-intro-1920x1080.png`,
  `p8-tasks-1280x720.png`, `p8-tasks-1920x1080.png`, `test-*.log`.

## Incertitudes / UNKNOWNS à reporter

- Aucune capture de l'original P24/P8 : taille et voile restent déduits de la
  source, pas mesurés sur une capture propriétaire.
- Le propriétaire a dit « un peu grisé » ; la source donne 40 % de blanc.
  Aucun voile sombre n'est sourcé pour P24/P8 (à ne pas inventer).
- P8 reçoit aussi le voile (source), pas seulement P24.
- `quest::origin` ignore encore les ancrages Y (bits 2/3) et le mot 28 /
  `DAT_019860d0` : sans effet à 640 (16:9, 1280×720 et 1920×1080), faux sur
  les six résolutions spéciales (`H_log` 720/768).
- Compatibilité `agent/codex-quetes-go` : le début de `Panel::draw` n'est pas
  touché par ce lot ; notre test ignoré passe `None` en dernier argument de
  `Panel::load` (compatible avec `habitat: Option<&str>` et avec la future
  signature `scene: Option<&Projection>`). Aucun champ GO/`completed` touché.

## Lancement

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
REBORN_P55_LANG=1 REBORN_DEBUG_MENU=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Attendu : niveau 2, dialogue Manny ↔ Sid, clic sur la bulle → « LA VIE DE
FAMILLE » (~63 % × 67 % de l'écran) sur village voilé blanc 40 % ; accepter →
P8 voilé de la même façon.
