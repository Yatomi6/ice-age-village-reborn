# Relais · lot `hud-barre-haut-6` — mesure de la référence et lyse de `0055332c`

## Fait

- **Mesure de la référence propriétaire** (`/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_22-48-26-waydroid.png`,
  1455 × 110, hors dépôt) : boîtes px puis unités de table (÷ 1,6375). Tableau
  complet dans `research/211-hud-barre-haut-6.md`.
- **U050 levé (volet vertical)** : `005536bc` n'écrit `*param_4` / `*param_5`
  que si `DAT_019860d0 != 1.0`, et son appelant `0055332c` les initialise à 0
  (`local_84 = 0 ; local_88 = 0`). En résolution standard : **dx = 0 et dy = 0**.
  La piste « décalage vertical `param_5` » du relais 5 est donc écartée.
- **Sizes** : `0055332c` met à l'échelle des **champs** de largeur/hauteur de la
  fiche (`iVar6`/`iVar9` lus dans `DAT_0165b720`/`DAT_0165b740`), pas la frame ;
  en standard le facteur vaut 1.0. Les fiches type 1 de `BAR_ROWS` (lues dans
  `blobs/19_000.bin`) ne portent aucun champ de taille : le client les peint à
  la taille native de la frame, comme la source.
- **Aucune modification de `hud.rs`** : aucun écart n'a de source. Rien n'est
  inventé (règle d'or).
- `research/211-hud-barre-haut-6.md` (mesures + lyse).

## Limites

- L'écart de taille subsiste et reste **chiffré sans source** : la plaque
  (`24_004` 269) et le fond de la barre (`24_004` 3) apparaissent à ≈ 0,85 de la
  taille de leur frame dans la référence, l'avatar (`24_004` 464) à ≈ 1,0.
  U051.
- Les positions de la référence ne peuvent pas être comparées au client en px
  depuis `main.rs` (interdit ce lot) : la comparaison est faite en unités de
  table, la capture du client n'a pas été prise (budget de 20 appels épuisé).
- La découpe ne couvre que les 888 premières unités : le bouton « + » des glands
  et le bord droit de la barre ne sont pas mesurables dans cette image.

## UNKNOWNS à ajouter

| id | Sujet | Contenu | Suite |
|---|---|---|---|
| U050 | HUD / barre, décalage `005536bc` | **Fermé** : `*param_4`/`*param_5` ne sont écrits que si `DAT_019860d0 != 1.0` ; l'appelant `0055332c` les met à 0 → dx = dy = 0 en résolution standard. | — |
| U051 | HUD / barre, facteur ≈ 0,85 sur les frames `24_004` 269 et 3 | La référence montre la plaque (195 u pour une frame de 232) et les plaques-monnaie (368 u pour 428) à ≈ 0,85 de leur frame, l'avatar 464 à ≈ 1,0. Aucune source trouvée dans `005536bc`/`0055332c` ni dans les fiches de `BAR_ROWS`. | Chercher un facteur de dessin dans `FUN_0055e500` (chemin de peinture) ou dans le blob fantôme de la barre. |
