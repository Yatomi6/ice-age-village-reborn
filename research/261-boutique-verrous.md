# 261 — P19 : habillage d'un article verrouillé (voile bleu + cadenas)

Lot `boutique-verrous`, problème G du [retour du 1er janvier](../docs/progress/problemes-2027-01-01.md).
Sources : table `19_019` du cache local, atlas `28_001` / `24_004`, capture de
référence privée `/tmp/ref-serre-boutique.png` (hors dépôt). La décompilation
de `005faf64` n'a pas abouti (le processus du décompilateur meurt sur les
29 132 octets) : les constantes de teinte et de décalage restent donc une
**mesure de capture** consignée en U071.

## Ce qui déclenche l'habillage

Comme le libellé `MarketItemUnlockLevel` déjà dessiné, l'article est verrouillé
quand `offre+0x64` (palier `21_002.category`) est supérieur au niveau du
profil (`+0x280`, `006044d4`, `00604ee4`, [259](259-boutique-libre.md)).
C'est la même condition pour Animaux, Attractions, Décorations et Habitats.
Au niveau 1, les offres de palier 0 ou 1 restent disponibles (par exemple 454
offres `category=0` et 3 `category=1` dans `21_002`), toutes les autres
(164 offres, paliers 2 à 90) sont verrouillées. Le catalogue libre trie les
offres disponibles en premier ; le premier article verrouillé de la section 2
n'apparaît donc qu'après quelques cartes (la capture de contrôle le place à la
ligne suivante).

## Voile bleu

- La carte est la fiche `32` de `19_019` : planche `201` (fichier `28_001`)
  frame `0`, bornes 214 × 258. L'atlas est un masque gris/blanc.
- Sur la capture de référence, un article verrouillé a le fond uniformément
  **RVB (35, 150, 200) = #2396C8**, sans transparence (`alpha = 1`) ; les
  bords plus sombres de la carte sont ceux de la frame 0, teintée.
- Position : la teinte s'applique uniquement au fond de la carte, pas à la
  vignette de l'objet, ni au bouton d'information. Elle est appliquée par
  `Card::draw` (`Sprite::draw_tinted`).
- Les cartes disponibles gardent la frame 0 non teintée.
- **Titre** : sur la capture verrouillée il est blanc (255, 255, 255), alors
  que `00601a24` dessine les titres disponibles en bleu `(34, 150, 201)`.
  `market.rs` choisit donc le blanc quand `lock` est présent.

## Cadenas

- C'est le **même cadenas** que le tiroir P0 (fiche 102 de `19_000`,
  [93](93-tiroir-tutoriel.md)) : planche `4` = `24_004`, frame `280`,
  module `263`, image `70 × 80` à `1133:439`.
- Sur la capture de référence : contenu visible 65 × 73, dessiné à l'échelle
  **0,5** (environ 33 × 37 unités sur une carte de 214 unités de large), centré
  en X sur le libellé de verrou (`card center − 7` unités, comme la corde
  `anchor + pos(99) − reference − 3`), et **52 unités au-dessus du centre de la
  carte**. Constantes `LOCK_SCALE`, `LOCK_DX`, `LOCK_DY` dans `market.rs`.
- Le cadenas ne disparaît pas quand le prix est remplacé par le libellé
  `MarketItemUnlockLevel` : les deux marques coexistent, comme sur la capture.
- Aucune valeur par défaut n'est inventée : la teinte exacte et les deux
  décalages sont mesurés sur la capture et inscrits en U071 tant que la
  constante n'est pas lue dans `005faf64`.

## Clic

`Market::price_at` ignore les cartes dont `lock` est non nul : un article
verrouillé ne s'achète pas. Le bouton d'information des animaux reste
cliquable (retournement de carte), comme les cartes disponibles. Aucun nouvel
écran ni achat n'est ajouté.

## Contrôles

- `cargo test --locked -p reborn-app` : test déterministe
  `le_cadenas_ne_marque_que_les_articles_verrouilles` (cadenas absent sans
  verrou, présent avec) et contrôle de capture `market_locked_capture`
  (ignoré, cache privé) qui ouvre la section 2 au niveau 1 et vérifie qu'il y
  a au moins un article verrouillé et un disponible.
- Capture comparée : `market-locked4.png` (hors dépôt) ; le fond de la carte
  verrouillée y vaut RVB (33, 142, 189), soit (35, 150, 200) × 241/255 — l'écart
  vient de la valeur 241 du masque ETC1 extrait, pas de la teinte.
