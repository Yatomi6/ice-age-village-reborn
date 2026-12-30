# Relais · lot `hud-barre-haut-7` — le facteur 0,85 n'existe pas

## Fait

- **U051 fermé (volet échelle)** : `FUN_0055e500` remet `UI+0x818 = 1.0` autour
  de la boucle ; `FUN_0054313c` (peintre des fiches type 1) n'applique une
  échelle (`fVar10`, `fVar11`) que si `word[28]` (`*(ushort*)(fiche + 0x38)`)
  porte les bits 0 / 1, avec pour valeurs `(UI+0x824) / DAT_019860d0` et
  `(UI+0x828) / DAT_019860d0`. `UI+0x824 = DAT_01986960 / 960` et
  `UI+0x828 = DAT_0198695c / 640` (all.txt 248789-248790) = `unit.x` / `unit.y`
  du client ; `DAT_019860d0` = facteur de `0052fad0` (`bar_scale`). `word[28]`
  est 0 pour les dix fiches de `BAR_ROWS` et pour 59/60 → **échelle 1,0**.
- **Le ≈ 0,85 est un artefact de mesure** : en-têtes du sprite `24_004` (cache
  local) : frame 269 bounds `(2, 0, 232, 57)` avec un module image 232 × 57 ;
  frame 3 bounds `(-219, 0, 428, 57)` avec un module 428 × 57 posé à −219
  (donc la fiche 5 en x = 683 occupe 464…892 u, et les deux plaques visibles
  de la référence, 512…705 et 706…879 u, tombent dans ces marges
  transparentes) ; frame 464 bounds `66 × 66` (module 46 × 48) ; frame 1
  `50 × 48` ; frame 45 `33 × 34` ; `42_003` frame 0 `72 × 72`. Le corps clair
  de la plaque (195 × 31) est centré comme la frame 269 (125,5 u / 26 u contre
  123 u / 28,5 u) : c'est la partie opaque avec ombre, pas une réduction.
- **Code** : `crates/reborn-app/src/loading/hud.rs` — `bar_paint_scale` applique
  la formule sourcée de `FUN_0054313c` (drapeaux `word[28]`, `unit / d`) dans la
  boucle de peinture des `BAR_ROWS` ; test déterministe
  `the_top_bar_frames_paint_at_their_native_size` (269 = 232 × 57, 464 =
  66 × 66, `42_003` 0 = 72 × 72, échelle 1,0 pour toute la barre, drapeau levé
  → `unit / d`). Aucune taille ni position inventée ; rien d'autre n'a changé
  (barre niveau 1, panneau 0xb, Sid, marche, caméra, achat du bébé intacts).
- `research/215-hud-barre-haut-7.md` (mesures, adresses, conclusion).

## Limites

- **Pas de capture du client** : ce poste n'a ni `xvfb-run` ni `Xvfb` (`./dev
  smoke` ne peut pas tourner), et le client n'a pas de mode d'export d'image
  hors écran (`REBORN_HUD_PREVIEW` ne fait que choisir la scène ; P55 reste
  ouverte au démarrage). La comparaison px à px du client en 1280 × 720 reste
  donc à faire sur une machine avec affichage ; les boîtes px de la référence
  sont dans `research/211`.
- **U052 ouvert** : `24_004` frame 464 (fond d'avatar) a un module image de
  46 × 48 dans des bounds de 66 × 66, et `42_003` frame 0 (image d'avatar) un
  module de 72 × 72. Le client peint le module à sa taille (46 × 48) ; la
  référence montre un disque d'environ 67 u. La façon dont le peintre d'origine
  étire ou non un module plus petit que ses bounds n'est pas décodée.
- Les positions des montants (table 619 / 800 u, référence 608 / 792 u) n'ont
  pas été re-contrôlées : la mesure de 211 vient des transitions de couleur sur
  une ligne et peut viser un glyphe décalé ; aucune correction sans source.

## UNKNOWNS à ajouter

| id | Sujet | Contenu | Suite |
|---|---|---|---|
| U051 | HUD / barre, facteur ≈ 0,85 sur les frames `24_004` 269 et 3 | **Fermé** : `FUN_0055e500` → `FUN_0054313c` ne met à l'échelle que sous `word[28]` bits 0/1 (`unit/DAT_019860d0`), mot qui vaut 0 pour les dix fiches de `BAR_ROWS` et 59/60 → échelle 1,0. Le 195/232 et 367/428 mesurés sont le corps opaque (avec marges et ombre) de la texture, pas une échelle (research/215). | — |
| U052 | HUD / barre, module image plus petit que les bounds (`24_004` 464 : 46 × 48 dans 66 × 66 ; avatar `42_003` 0 : 72 × 72) | Le client peint chaque module à sa taille native ; la référence montre un disque d'environ 67 u. Le peintre d'origine étire-t-il le module aux bounds de la frame ? Non décodé dans `FUN_0054313c`/`FUN_0078bf34`/`FUN_0078bdb4`. | Relire `FUN_0078bf34` / `FUN_0078bdb4` (0078bdb4 non lu) sur le rôle des bounds, puis comparer la capture du client. |
