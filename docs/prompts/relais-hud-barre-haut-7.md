# Consigne · lot `hud-barre-haut-7` — trouver le facteur 0,85 et rendre la barre comme la référence

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-hud-barre-haut-6.md` (38 lignes, lot **intégré**) et
`research/211-hud-barre-haut-6.md` (53 lignes : la mesure).

## Le retour du propriétaire (essai du 30 décembre, après `663db8e`)

> « Il faut que ça **continue de chercher** et fasse **les modifications** pour
> avoir le HUD comme sur l'image fournie précédemment. »

Référence (hors dépôt, 1455 × 110) :
`/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_22-48-26-waydroid.png`
— la découpe de la barre du HUD au niveau 2.

## Où en est la recherche

- **U050 fermé** : `005536bc` n'écrit `param_4`/`param_5` que si
  `DAT_019860d0 ≠ 1.0` ; `0055332c` les met à 0 → **dx = dy = 0** en résolution
  standard.
- **U051, l'écart qui reste** : sur la référence, la plaque (`24_004` **269**) et
  les plaques-monnaie (`24_004` **3**) apparaissent à **≈ 0,85** de la taille de
  leur frame (195 u pour une frame de 232 ; 368 u pour 428), l'avatar
  (`24_004` **464**) à **≈ 1,0**. Aucune source trouvée dans `005536bc` /
  `0055332c` ni dans les fiches de `BAR_ROWS`.
- **Piste laissée par le lot -6** : chercher un **facteur de dessin** dans
  `FUN_0055e500` (le chemin de peinture des fiches) ou dans le **blob fantôme**
  de la barre.
- La découpe ne couvre que les 888 premières unités : le bouton « + » des
  glands et le bord droit ne sont pas mesurables dedans.

## Ce qu'il faut faire

1. **Trouver le facteur 0,85** : relis `FUN_0055e500` au chemin de peinture
   (échelle appliquée à la frame ? champ de la fiche ? facteur de feuille
   `+0x254` ? `DAT_019860d0` ?) et, si besoin, le chargement du blob de la
   barre. Donne l'adresse et la valeur exacte ; si c'est per-type (plaque vs
   avatar), dis-le.
2. **Applique-le dans `hud.rs`** (`bar_*`), avec un test déterministe : taille
   peinte de la plaque 269 = 232 × 0,85 = 197 u (à ajuster selon la valeur
   trouvée), avatar 464 = 1,0.
3. **Compare enfin des images** : capture ton client en 1280 × 720
   (`xvfb-run -a -s "-screen 0 1280x720x24"`, `magick import -window root`,
   hors dépôt), découpe la barre, mets-la côte à côte avec la référence et
   donne les écarts restants en px (± n px).
4. **Corrige aussi les positions** que cette comparaison révèle (les boîtes px
   de la référence sont dans `research/211` : plaque, étoile de niveau,
   montants 59/60, boutons +, VIP, avatar).
5. Ce qui reste sans source : `UNKNOWNS` chiffré. **Aucune taille ni position
   inventée.**

⚠️ Ne casse pas : la barre au niveau 1, le panneau 0xb par-dessus P0, la
réplique de Sid, la marche, la caméra, l'achat du bébé.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée en entier.
- Écris 5 lignes dans `research/215-hud-barre-haut-7.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x55e500 --show --lines 90
python3 tools/cases.py --addr 0x55332c --show --lines 60
magick /home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_22-48-26-waydroid.png \
  -format "%[fx:w]x%[fx:h]\n" info:
```

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/hud.rs`, `research/215-hud-barre-haut-7.md`,
`docs/progress/relais-hud-barre-haut-7.md`.

**Interdits** : tout le reste.

## Livrables

`cargo test --locked -p reborn-app hud` pendant le travail ; **`./dev check`**
une seule fois à la fin ; **ne pousse pas, ne fusionne pas**. Termine par : SHA
complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
