# Consigne · lot `hud-barre-superieure-4` — ce qui manque encore à la barre du haut

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-hud-barre-superieure-3.md` (8 lignes) et
`research/248-hud-barre-superieure-3.md` (29 lignes : **la capture hors écran de
notre barre existe désormais**).

## Le retour du propriétaire (essai du 31 décembre, après `698adb6`)

> « Il y a toujours un **gros problème de position des UI** pour la barre du
> haut. »

## Ce que le lot -3 a établi (à ne pas refaire)

- La **capture hors écran** de notre barre existe : test ignoré
  `hud_barre_capture` (`Stage::Exhausted`, niveau 2), `REBORN_TEST_CAPTURE`,
  `REBORN_TEST_W` / `REBORN_TEST_H` pour la taille.
- À la géométrie de la référence (**1455 × 1048**, `unit = 1,6375`) **les
  positions coïncident** (± 15 px sur chaque zone : plaque, étoile, avatar,
  pilules, montants, boutons « + »).
- Sur un canevas plus large (1280 × 720 → 1137 u ; 1914 × 1048 → 1169 u) la
  barre **s'arrête à 873 u**, soit 77 % de la largeur : les x de table sont
  **absolus** (`word[28] = 0`), ils ne suivent pas la largeur d'écran.
- Le **chiffre de niveau** apparaît dans l'étoile ; le **titre reste absent**
  (clé `.LANG` `MessageHUD_Name` trouvée, aucun glyphe manquant en `1_001`) —
  piste : une autre police.
- Manquent : **fond continu** (fiches 0/1/3, `24_004` 539 / `28_001` 35, hors
  `BAR_ROWS`), **anneau blanc** du disque d'avatar, **ombre portée**.

## Ce qu'il faut faire, dans cet ordre

1. **Le positionnement horizontal** : est-ce que l'original **étire** la barre
   (ancrage à droite, échelle par largeur) ou la laisse à ses x absolus ?
   Cherche dans `005536bc` la branche « drapeau 1 » (`(largeur·x)/0x3c0 − x`),
   un éventuel ancrage **à droite** (`largeur − x`) ou une échelle du groupe.
   Tranche par la source ; si la source ne dit rien, `UNKNOWNS` (l'écart n'est
   alors pas corrigeable).
2. **Le titre** : trouve la **police** de la couche texte du titre (ce n'est
   pas `1_001` si le texte ne s'affiche pas alors que les glyphes existent) —
   liste les polices du cache, teste le rendu hors écran, compare à la
   référence (310 px pour `unit = 1,6375`).
3. **Le fond continu, l'anneau blanc et l'ombre portée** : cherche leurs
   sources (`19_000` fiches 0/1/3, `UI+0x12005/0x12006`, `004c92c4`), et ne les
   peins que si c'est établi.
4. **Compare la bande finale** à la référence `screenshot-2026-12-30_22-48-26-waydroid.png`
   par superposition (même `unit`), et donne le tableau des écarts.

⚠️ Ne casse pas : la barre absente avant la boutique et pendant « clique
l'habitat », le panneau 0xb par-dessus P0, la réplique de Sid, la marche, la
caméra, l'achat du bébé.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/250-hud-barre-superieure-4.md` et **commite
  après chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
grep -n "hud_barre_capture\|REBORN_TEST_W\|bar_text_rows\|BAR_TITLE" crates/reborn-app/src/loading/hud.rs | head
python3 tools/cases.py --addr 0x5536bc --show --lines 90
```

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/hud.rs`, `research/250-hud-barre-superieure-4.md`,
`docs/progress/relais-hud-barre-superieure-4.md`.

**Interdits** : tout le reste.

## Livrables

`cargo test --locked -p reborn-app hud` pendant le travail ; **`./dev check`**
une seule fois à la fin ; **ne pousse pas, ne fusionne pas**. Termine par : SHA
complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
