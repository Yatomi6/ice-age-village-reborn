# Consigne · lot `hud-barre-superieure` — la barre du haut du HUD (V5)

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-hud-barre-haut-8.md` (dernier lot intégré) et
`research/219-hud-barre-haut-8.md` (la mesure de la référence).

## Le retour du propriétaire (essai du 30 décembre)

> « Le HUD est **mal agencé** » et « il manque **énormément de choses** pour
> l'HUD ». Écart **V5**.

La référence est la découpe de la barre au niveau 2 (hors dépôt) :
`/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_22-48-26-waydroid.png`
(1455 × 110, `unit = 1,6375`).

## Ce qui est établi (ne pas refaire)

- La barre est peinte depuis `19_000`, groupe 103 : fiches **5, 6, 7, 11, 12,
  13, 15, 67, 93, 94** (racine 7) ; montants dans les fiches **59/60** (centres
  **619 / 800 u** confirmés par la mesure, texte clair à 623 / 794 ± 4 u).
- **Échelle 1,0** pour toutes ces fiches (`word[28]` = 0 ; `FUN_0054313c` n'échelle
  que sous ses bits 0/1). `dx = dy = 0` en résolution standard (`005536bc`).
- **`U052` ouvert** : `24_004` frame 464 (fond d'avatar) a un module **46 × 48**
  dans des bounds **66 × 66** ; la référence montre un disque de **65 u** → le
  peintre d'origine **étire le module aux bounds** (`FUN_0078bf88`, 529 lignes,
  non lu).
- La visibilité suit **l'étape du tutoriel** (`bar_visible(stage)`), pas le
  niveau.

## Ce qu'il faut faire — mesurer NOTRE écran contre la référence

La capture de notre écran est maintenant possible et invisible :

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

1. **Tableau `élément → référence → chez nous → écart px`** pour les dix fiches
   de la barre et les deux montants (boîtes, centres, tailles). Ramène tout au
   canevas 960 × 640.
2. **Corrige l'agencement** que ce tableau révèle, avec les valeurs mesurées
   (provenance « mesure ± n px »).
3. **Traite `U052`** : lis `FUN_0078bf88` sur le rect de destination (le sprite
   est-il étiré aux bounds ?) et peins l'avatar comme l'original.
4. **Liste les éléments manquants** de la barre : pour chacun, dis ce que la
   source donne (fiche, planche, frame, clé `.LANG`) et ajoute-le ; sinon
   `UNKNOWNS` chiffré.
5. Tests déterministes à chaque correction.

⚠️ Ne casse pas : la barre absente avant la boutique et pendant « clique
l'habitat », le panneau 0xb par-dessus P0, la réplique de Sid, la marche, la
caméra, l'achat du bébé.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/244-hud-barre-superieure.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
grep -n "BAR_ROWS\|bar_position\|bar_amount_center\|bar_paint_scale" crates/reborn-app/src/loading/hud.rs | head
python3 tools/cases.py --addr 0x78bf88 --show --lines 40
magick /home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_22-48-26-waydroid.png \
  -resize 100x8\! txt:- | head -20
```

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/hud.rs`, `research/244-hud-barre-superieure.md`,
`docs/progress/relais-hud-barre-superieure.md`.

**Interdits** : tout le reste.

## Livrables

`cargo test --locked -p reborn-app hud` pendant le travail ; **`./dev check`**
une seule fois à la fin ; **ne pousse pas, ne fusionne pas**. Termine par : SHA
complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
