# Consigne · lot `hud-barre-haut-8` — poser la barre exactement sur les boîtes mesurées

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-hud-barre-haut-7.md` (53 lignes, lot **intégré**),
`research/211-hud-barre-haut-6.md` (les boîtes px de la référence) et
`research/215-hud-barre-haut-7.md` (49 lignes).

## Le retour du propriétaire (essai du 30 décembre, après `02ec815`)

> « Toujours pas bon pour l'HUD malgré la référence que j'ai donnée. »

Référence (hors dépôt, 1455 × 110) :
`/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_22-48-26-waydroid.png`

## Ce que les lots 6 et 7 ont établi

- `U050` fermé : `dx = dy = 0` en résolution standard.
- `U051` fermé : **échelle 1,0** pour les dix fiches de `BAR_ROWS` et 59/60
  (`word[28]` = 0 ; `FUN_0054313c` n'échelle que sous les bits 0/1). Le
  « 0,85 » était le corps opaque de la texture, pas une réduction.
- **`U052` ouvert** : `24_004` frame 464 (fond d'avatar) a un module image de
  **46 × 48** dans des bounds de **66 × 66** ; l'avatar `42_003` frame 0 un module
  72 × 72. Le client peint le module à sa taille native, la référence montre un
  disque d'environ **67 u**. La façon dont le peintre d'origine **étire le module
  aux bounds** n'est pas décodée (`FUN_0078bf34`, `FUN_0078bdb4` non lu).
- **Les positions du tableau ne collent pas à la référence** : les montants sont
  posés à 619 / 800 u par la table, la référence les montre à **608 / 792 u**
  (relevé de `research/211`, non re-contrôlé). Idem pour la plaque et l'étoile.

## Ce qu'il faut faire

1. **Ré-contrôle la référence** : extrais proprement les **boîtes de chaque
   élément** (plaque, étoile de niveau, deux montants, deux boutons +, plaque
   VIP, avatar) sur la découpe 1455 × 110 — détection par masque de couleur
   (`magick … -fuzz N% -opaque`), **pas** par transitions d'une seule ligne.
   Donne un tableau `élément → boîte px → unités de table (÷ 1,6375)` et
   compare aux valeurs de table.
2. **Tranche l'écart** (position de table vs position mesurée) par la source si
   possible : y a-t-il un décalage par fiche (`word[26]`/`word[10]` = parent,
   `delta`, un offset de groupe `103`) que nous ignorons ? Sinon la mesure fait
   foi : applique-la avec provenance « mesure, ± n px ».
3. **Décode `U052`** : lis `FUN_0078bf34` et `FUN_0078bdb4` sur le rôle des
   **bounds** vs **module** — le sprite est-il étiré aux bounds ? Si oui, peins
   l'avatar (et tout module plus petit que ses bounds) à la taille des bounds.
4. **Applique** dans `hud.rs` (positions et tailles), tests déterministes à
   l'appui.

⚠️ Ne casse pas : la barre au niveau 1, le panneau 0xb par-dessus P0, la
réplique de Sid, la marche, la caméra, l'achat du bébé.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/219-hud-barre-haut-8.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x78bf34 --show --lines 60
python3 tools/cases.py --addr 0x78bdb4 --show --lines 60
magick /home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_22-48-26-waydroid.png \
  -fuzz 8% -fill white -opaque "#ffffff" -fill black +opaque white -trim \
  -format "%wx%h+%X+%Y\n" info:
```

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/hud.rs`, `research/219-hud-barre-haut-8.md`,
`docs/progress/relais-hud-barre-haut-8.md`.

**Interdits** : tout le reste.

## Livrables

`cargo test --locked -p reborn-app hud` pendant le travail ; **`./dev check`**
une seule fois à la fin ; **ne pousse pas, ne fusionne pas**. Termine par : SHA
complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
