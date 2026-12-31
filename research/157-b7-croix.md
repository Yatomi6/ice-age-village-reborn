# 157 — B7 : la croix de fermeture de la boutique (P19)

Écart B7 du [tableau des écarts](../docs/progress/ecarts-tutoriel.md) : « la
croix de fermeture de la boutique n'est pas correcte au niveau UI ». Toutes les
valeurs viennent de la table `19_019` du cache privé
(`/var/tmp/reborn-p55.qVWSpREh`), comparée à la croix déjà décodée de P6
([117](117-p6-croix.md)). Aucune valeur déduite d'une capture.

## 1. La fiche est la 185 de `19_019`

Découpage des fiches de `19_019.bin` (type 1 → 30 mots, type 7 → 16 mots ; id =
mot 1, parent = mot 27). Quatre fiches seulement n'ont pas le parent 95 du
panneau : 134 (id 92, racine de la colonne à défilement), 184 (id 179), **185
(id 201)** et 223 (id 184, idem 184 mais frame 39 et mot 20 = 311).

La fiche 185 porte : `id 201`, `x 715`, `y 24`, racine 0, mot +0x0a = `401`,
frame `38`, animation `-1` (frame fixe), `+0x14 = 1` (visible) et **mot 20 = 0**
(aucune frame appuyée). Le mot 401 est la planche `32_001` : le chemin se
calcule comme dans `0066637c` (200–299 → `/28`), ici `24 + 2 * (401 / 100) = 32`
et `401 % 100 = 1`, soit `32_001` — une planche distincte de `201` (`28_001`),
la planche des cartes d'information, donc aucun mélange de clés.

C'est la position de l'écran d'origine : `x 715`, `y 24`, hors du cadre du
panneau (racine 0, pas le nœud 134), donc le disque **déborde du coin
haut-droit** du panneau P19. La fiche 223 (id 184, `x 560`) est un autre bouton
de la barre haute, pas la croix.

## 2. Dessin : après tout le contenu, sans découpe

La croix n'est pas dans la liste statique `STATIC_ROWS` : `market.rs` la peint
en dernier, après le titre, les soldes et le compteur, avec `set_clip(None)` —
elle passe donc au-dessus de tout le reste et n'est pas rognée par la découpe
du panneau. Planche 401, frame 38, à `pos(185, w)` (racine 0, x 469), ce qui la
fait suivre la mise à l'échelle de largeur comme les autres fiches.

## 3. Zone cliquable : le disque de la frame

`00552bd4` n'est pas découpée par le dump. La règle retenue est celle que la
fiche impose : les bounds de la frame 38 (carrés) décrivent le disque peint ;
le test est donc le **disque inscrit** dans ces bounds (`disc_hit`), pas le
rectangle — les coins restent hors zone. Le clic sur la croix rend
`market::Release::Close` ; le changement d'étape (`Stage::Market` → village)
appartient à `hud.rs`, fichier interdit à ce lot : la branche `_ => return
false` y absorbe encore `Close`.

## 4. État antérieur du client

`market.rs` ne contenait ni dessin ni test de la croix : ni la fiche 185, ni la
planche 401 n'y apparaissaient (elle n'était donc pas peinte du tout). Ajout :
validation stricte de la fiche au chargement (30 mots, type 1, planche 401,
frame 38, animation -1, mot 20 nul, parent 0), frame 38 chargée dans la couche
401, dessin final, test de hit et `Release::Close`.

## 5. Tests

Deux tests déterministes sans cache dans `market.rs` :
`la_zone_de_la_croix_suit_le_disque` (le centre et les bords du disque sont
cliquables, les coins du carré non) et `la_croix_reste_hors_du_panneau_et_au_dessus`
(fiche 185, planche 401, frame 38, hors de `STATIC_ROWS`). Vérifié par
`cargo test --locked -p reborn-app market` : 4 tests passés.
La vérification à l'écran n'a pas été obtenue (fenêtre du jeu masquée par le
terminal, `xvfb-run` absent de la machine) : l'essai du propriétaire reste la
preuve visuelle.
