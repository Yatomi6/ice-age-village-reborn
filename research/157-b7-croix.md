# 157 — B7 : la croix de fermeture de la boutique (P19)

Écart B7 du [tableau des écarts](../docs/progress/ecarts-tutoriel.md) : « la
croix de fermeture de la boutique n'est pas correcte au niveau UI ». Toutes les
valeurs viennent de la table `19_019` du cache privé
(`/var/tmp/reborn-p55.qVWSpREh`), comparée à la croix déjà décodée de P6
([117](117-p6-croix.md)). Aucune valeur déduite d'une capture.

## 1. La fiche est la 184 de `19_019`

Découpage de `19_019.bin` (type 1 → 30 mots, type 7 → 16 mots ; id = mot 1,
parent = mot 27). Quatre fiches seulement n'ont pas le parent 95 du panneau :
134 (id 92, racine de la colonne à défilement), **184 (id 179)** et 185/223
(id 201 et 184, planche 401).

La fiche **184** porte : `id 179`, `x 758`, `y 28`, racine 0, mot +0x0a = `4`,
frame `157`, animation `-1` (frame fixe), `+0x14 = 1` (visible), mot 20 = `0`
(aucune frame appuyée). Le mot 4 est la planche `24_004` (`0066637c` :
`24 + 2 * (4 / 100) = 24`, `4 % 100 = 4`), la même planche que la colonne à
défilement (fiche 134) et que les boutons au repos. `x 758` la place hors du
cadre du panneau (racine 0, pas le nœud 134) : le disque **déborde du coin
haut-droit** de P19.

## 2. Les fiches 185 et 223 ne peignent rien

Elles portent toutes deux le mot 401, soit `32_001` par la même règle
(`24 + 2 * 4 = 32`). Or **toute la famille `32_0xx` est vide dans le cache** :
`meta/32_000.bin` à `32_006.bin` pèsent 75 octets, en-tête seul, sans aucune
frame. Première tentative sur la fiche 185 (x 715, frame 38) : `Sprite::load`
échouait sur la frame absente, `Market::load` rendait `None` et le client
retombait sur la coquille de diagnostic (« écran P55 indisponible ») — P19 ne
s'ouvrait plus du tout. La croix est donc la fiche 184.

## 3. Dessin : après tout le contenu, sans découpe

La fiche 184 n'est pas dans la liste statique `STATIC_ROWS` : `market.rs` la
peint en dernier, après le titre, les soldes, le compteur et les cartes, hors
de toute découpe (elle déborde du panneau). Planche 24, frame 157, à
`pos(184, w)` (racine 0, x 469), donc elle suit la mise à l'échelle de largeur
comme les autres fiches.

## 4. Zone cliquable : le disque de la frame

`00552bd4` n'est pas découpée par le dump. La règle retenue est celle que la
fiche impose : les bounds de la frame 157 décrivent le disque peint, donc le
test est le **disque inscrit** dans ces bounds (`disc_hit`), pas le rectangle —
les coins restent hors zone. Le clic rend `market::Release::Close` ; le
changement d'étape (`Stage::Market` → village) appartient à `hud.rs`, fichier
interdit à ce lot : la branche `_ => return false` y absorbe encore `Close`.

## 5. Tests et vérification

Deux tests déterministes sans cache dans `market.rs` :
`la_zone_de_la_croix_suit_le_disque` et
`la_croix_reste_hors_du_panneau_et_au_dessus` (fiche 184, planche 4, frame 157,
hors de `STATIC_ROWS`). `cargo test --locked -p reborn-app market` : 4 passés.
Lancé à la main, le client va de nouveau jusqu'à P19 (« Contrôle P19 depuis
[4, 7] vers (4,7), sans achat »), ce que la version précédente ne faisait plus.
La confirmation visuelle de la croix reste l'essai du propriétaire.
