# Consigne · lot `levelup-etoiles-5` — l'écran de montée de niveau, mesuré sur la capture

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-levelup-etoiles-3.md` (60 lignes) et
`research/171-levelup-etoiles-4.md` (26 lignes : le lot -4 a conclu « aucune
capture » — c'est faux maintenant).

## La source : la capture du propriétaire (30 décembre)

> `/tmp/pi-clipboard-7a5d70b3-2ebe-4644-8e81-99b7a28f09a2.png`

**Hors dépôt**, 1914 × 1048 — l'écran de **montée de niveau** dans le jeu
original. À citer par ce chemin dans la note, jamais à copier dans Git.
Repère : le cadre Waydroid occupe les bords ; la zone utile est `x ≈ 25..1888`.

Le propriétaire : « **c'est toujours comme avant**, voici à quoi ça doit
ressembler » — donc notre rendu ne correspond pas à cette image.

## Ce que le modèle dit aujourd'hui

- Fond `30_001` frame 0, **783 × 591**, ancré à (−391, −295) → **24 px de marge
  en haut et 25 en bas** à 960 × 600 (marges de 18 % × 7,7 %), soit 81,56 % ×
  92,34 % du canevas logique 1024 × 640.
- Mot `LEVEL` + chiffres : `36_004` ; planche `28_002` 183 ; bouton CONTINUE
  `28_000` 27 ; 11 étincelles `24_001` (fiches 62–72, blanc crème) ; textes
  `MainContinue` / `MessageLevel_%i`.
- **Aucun élément bleu** dans la table `19_011`.

## Ce qu'il faut faire

1. **Mesurer la capture** (ramenée au canevas 960 × 600, ± n px) :

   | Grandeur | Modèle | Mesuré |
   |---|---|---|
   | boîte du panneau (x0,y0,x1,y1) | 783 × 591 centré | ? |
   | part de l'écran couverte | 81,56 % × 92,34 % | ? |
   | boîte du mot `LEVEL` | — | ? |
   | boîte des chiffres | — | ? |
   | planche, bouton CONTINUE | — | ? |
   | étincelles : nombre, positions | 11 | ? |
   | **élément bleu** : présent ? taille, position | aucun | ? |

   Outils : `magick capture.png -resize 96x48\! txt:-`, `-fuzz N% -trim`,
   `-crop`, comptage par masques de couleur (crème (229,220,190), orange
   (235,178,89), bleu (65,162,223)/(114,191,245)).

2. **Corrige ce que la mesure contredit** dans
   `crates/reborn-app/src/loading/level_up.rs` — la capture est une mesure de
   l'original, elle **prime sur la lecture du code**. Chaque valeur retenue
   porte sa provenance « mesure, ± n px » et un test déterministe.
3. **Si la mesure confirme le modèle** : dis-le, puis cherche où est l'écart
   côté rendu (échelle, ordre de dessin, cadrage du canevas, taille de fenêtre).
4. Rien d'inventé : le non-mesurable va en `UNKNOWNS`.

⚠️ Ne casse pas : le panneau 0xb par-dessus P0, la barre du HUD, le dialogue de
Sid, la marche, la caméra.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`).
- Écris 5 lignes dans `research/208-levelup-etoiles-5.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/level_up.rs`, `research/208-levelup-etoiles-5.md`,
`docs/progress/relais-levelup-etoiles-5.md`.

**Interdits** : tout le reste.

## Livrables

`cargo test --locked -p reborn-app level_up` pendant le travail ; **`./dev check`**
une seule fois à la fin ; **ne pousse pas, ne fusionne pas**. Termine par : SHA
complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
