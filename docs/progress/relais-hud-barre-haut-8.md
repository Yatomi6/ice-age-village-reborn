# Relais · lot `hud-barre-haut-8` — la référence est re-mesurée, `619 / 800` confirmés

## Fait

- **Re-contrôle par masque de couleur** (research/219) : la référence fait
  **1455 × 110** px exactement, `unit = 1,6375`. Boîtes px de chaque élément
  extraites par composantes connexes sur les pixels bruts (masques vert /
  bleu / or), plus de transitions d'une ligne.
- **Résultat central** : les corps mesurés **tombent dans les frames de la
  table** avec leurs marges transparentes (plaque 269 (7, 0) 232 × 57 → corps
  20…222 / 4…46 ; fond 3 (683, 0) bounds (−219, 0, 428, 57) → 464…892, contenu
  mesuré 512…879) ; les montants 59/60 `bar_amount_center` = **619 / 800** et le
  texte clair mesuré à **623 / 794** (± 4 u). Le « 608 / 792 » de research/211
  visait le fond bleu des barres-monnaie : **infirmé**. **Aucun décalage par
  fiche à appliquer** : rien dans `word[26]`, `word[10]`, `delta` ni le groupe
  `103` ne décale ces fiches.
- **Échelle 1,0 confirmée une troisième fois par la mesure** : les boutons « + »
  (`24_004` 45, frame 33 × 34) mesurent 53 px = **32,4 u**, et leurs centres
  tombent à 689 / 863 u.
- **U052 lu côté source** : `FUN_0078bf34` = thunk de 8 octets vers
  `FUN_0078bf88` (529 lignes). `FUN_0078bdb4` (44 lignes) montre que les
  **bounds** ne servent qu'à l'**alignement** (`bounds − scale · module`, signe
  selon `param_11` bits 0/1), la taille transmise étant `module · scale`. La
  mise à l'échelle finale se jouerait dans `FUN_0078bf88`, non lu ce lot.
- **Code** : `crates/reborn-app/src/loading/hud.rs` — test déterministe
  `the_top_bar_amount_centers_match_the_reference` (619 / 800 u avec les lignes
  réelles 59 et 60). Aucune position ni taille inventée, aucun chemin de
  peinture modifié : barre niveau 1, panneau 0xb, Sid, marche, caméra, achat du
  bébé intacts.

## Limites

- **U052 toujours ouvert** : la mesure montre le disque d'avatar à **65 u**
  (106 px) = les **bounds** 66 × 66, alors que le module de `24_004` 464 est
  46 × 48 et que le client peint le module. Le peintre d'origine étire donc ce
  module aux bounds, mais `FUN_0078bf88` (rect de destination) n'a pas été lu ;
  le peintre de la barre n'a pas accès à `module` / `bounds` de la frame.
- **Pas de capture du client** ce lot : comparaison px à px du client en
  1280 × 720 impossible ici (pas de `Xvfb`), la référence seule a été mesurée.

## UNKNOWNS à ajouter

| id | Sujet | Contenu | Suite |
|---|---|---|---|
| U052 | HUD / barre, module plus petit que les bounds (`24_004` 464 : 46 × 48 dans 66 × 66) | `FUN_0078bdb4` : les bounds **alignent** le module (`bounds − scale·module`, signe `param_11` bits 0/1), taille transmise `module · scale`. Mesure de la référence : disque **65 u** (106 px, ± 1 u) = les bounds, ni le module (46 u) ni `42_003` 0 (72 u). Le module est donc étiré aux bounds. | Lire `FUN_0078bf88` (0x0078bf88, 529 lignes) sur le rect de destination, puis exposer `module`/`bounds` au peintre de la barre. |
| U053 | HUD / barre, écart de position signalé par le propriétaire | **Fermé sans correction** : re-mesure par masque de couleur (research/219), les corps tombent dans les frames de la table et les montants sont à 623 / 794 u pour 619 / 800 u de table (± 4 u). Le « 608 / 792 » de research/211 était le fond bleu des barres. | — |
