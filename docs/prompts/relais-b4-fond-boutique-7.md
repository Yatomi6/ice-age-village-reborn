# Consigne · lot `b4-fond-boutique-7` — le décor autour de la boutique (B4)

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-b4-fond-boutique-5.md` et
`research/198-b4-fond-boutique-mesure.md`, puis `research/205-b4-fond-boutique-5.md`.

## Le retour du propriétaire

> « Le **fond derrière la boutique** ne ressemble toujours pas à l'original »
> (écart **B4**).

Référence (hors dépôt, 1914 × 1048, viewport actif `x 25..1888`) :
`/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_17-29-27-waydroid.png`
(écran `SHOP`).

## Ce qui est établi (ne pas refaire)

- P19 (924 × 555 à (14, 57)) et l'**eau animée** `58_006` anim 2 sont justes ;
  l'origine d'eau `y = 327` est cohérente avec la capture ; le viewport suit le
  rapport d'aspect (`width = size[0] × 640 / size[1]`, facteur mesuré 1,6375).
- Ce qui **manque** (mesuré sur la capture) :
  - le **ciel n'est pas uniforme** : (42,163,229) en `y = 0` → (103,204,237) en
    `y = 250` (le client efface avec `SKY` = (41,173,255) uniforme) ;
  - un **nuage** vers `x = 1800, y = 400` ;
  - une **bordure neige/rochers** dès `y ≈ 990` (le bas n'est pas de l'eau) ;
  - les **marges d'eau** font ≈168 px à gauche, ≈181 px à droite (de `y ≈ 535`
    à `950`).
- Les lots 4 et 5 ont relu sans succès `00494228`, `004cff30`, `004d0208`,
  `00497640`, `0051ad10`, `0052adb0` : ils initialisent/sélectionnent P19, ils
  ne peignent pas ce décor. Le chemin `Stage::Market` du client
  (`village.rs` ~l. 1531-1603) **saute `ground_frames` et `plot_layers`**.

## Ce qu'il faut faire — méthode qui marche : comparer les images

1. **Capturer notre boutique** (écran virtuel, invisible) :
   ```bash
   eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
   REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
   sleep 10
   import -window root /tmp/shop.png
   bash tools/infra/ecran-virtuel.sh stop
   ```
2. **Comparer** avec la référence, zone par zone (ciel en haut, marges
   latérales, bas) : ce que montre l'original, ce que montre notre image.
3. **Trouver l'asset par comparaison** : balaie les textures du cache
   (`textures/*.png`) en cherchant celles dont la **couleur moyenne** correspond
   au ciel dégradé, au nuage, à la neige/rochers ; donne les candidats (id,
   taille, moyenne). Puis cherche qui charge ces planches dans le binaire.
4. **Vérifie l'hypothèse des couches sautées** : les `ground_frames` et
   `plot_layers` que `Stage::Market` saute sont-ils exactement ce décor
   (neige/rochers, ciel) ? Si la source le dit, peins-les en boutique.
5. **Corrige** ce qui est sourçable (assets, passes, positions mesurées ± n px) ;
   sinon `UNKNOWNS` chiffré. **Aucun calque inventé.**

⚠️ Ne casse pas : P19 et ses cartes, l'eau animée, la croix, les soldes, le
HUD, le village hors boutique, la réplique de Sid, la marche, la caméra.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/252-b4-fond-boutique-7.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
sed -n '1520,1610p' crates/reborn-app/src/loading/village.rs
magick /home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_17-29-27-waydroid.png \
  -crop 1914x120+0+0 +repage -resize 100x6\! txt:- | head -8
ls /var/tmp/reborn-p55.qVWSpREh/textures | head -20
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh`.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`, `research/252-b4-fond-boutique-7.md`,
`docs/progress/relais-b4-fond-boutique-7.md`.

**Interdits** : tout le reste.

## Livrables

`cargo test --locked -p reborn-app loading::village` pendant le travail ;
**`./dev check`** une seule fois à la fin ; **ne pousse pas, ne fusionne pas**.
Termine par : SHA complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
