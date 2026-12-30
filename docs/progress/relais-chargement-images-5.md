# Relais — chargement-images-5

## Résultat

- **Correction après retour propriétaire** (« l'écran studios ne contient pas
  Gameloft ») : `splash/logo.png` = `res/drawable/data_downloader_spash_logo.png`
  est le logo **GAMELOFT + « 25 »** ; il appartient à `gi_layout_logo.xml` et
  n'est pas l'écran studios (Fox Digital Entertainment / Blue Sky Studios).
- L'image studios **n'existe pas** dans l'APK ni dans les données extraites :
  aucun `res/drawable*` `fox`/`blue`/`sky`/`studio`, aucune chaîne
  `blue sky`/`fox_digital` dans les 8 DEX ni dans le dump natif, aucune des
  275 textures extraites ne porte ces logos (balayage luminance + montage des
  12 meilleures candidates), `blobs/` sans PNG. Les variantes
  `data_downloader_title_logo` (défaut et `xlarge`) et `gi_logo_tittle_horiz`
  sont toutes des logos Gameloft.
- `draw_studios` ne peint donc plus que le **fond blanc** observé par le
  propriétaire (provenance : essai propriétaire, recherche 162) ; le chargement
  de `splash/logo.png` dans `EcranDemarrage::load` est retiré.
- Phases `Studios` (1 000 ms), Gameloft et chargement : séquence et rendu des
  deux phases validées **inchangés**.
- Détail : [recherche 173](../../research/173-chargement-images-5.md).

## Vérifications

- `bash tools/agent.sh env cargo test --locked -p reborn-app demarrage` :
  3 tests réussis (ordre Gameloft → Studios → Chargement → P55 ; minima de
  1 000 ms par phase ; géométrie de la barre).
- `rustfmt --edition 2021 --config skip_children=true --check` sur le fichier
  modifié : à relancer, puis `./dev check` une fois.
- Aucune comparaison visuelle à l'original ni essai propriétaire dans ce lot.

## Interdits respectés

- Seuls `crates/reborn-app/src/loading/ecran_demarrage.rs`,
  `research/173-chargement-images-5.md` et ce relais sont modifiés. Aucun
  asset propriétaire dans le dépôt (copies de travail temporaires supprimées).

## Inconnues à transmettre à l'intégrateur

- **U014** : l'image de l'écran studios (Fox Digital Entertainment + Blue Sky
  Studios, fond blanc) est absente de l'APK et des données extraites ; le
  client n'affiche que le fond blanc. Préciser que
  `data_downloader_spash_logo.png` est le logo Gameloft + « 25 ».
- **U026** (maintenir ouvert) : minima Linux de 1 000 ms par phase, durée
  native inconnue.
- **U028** (maintenir ouvert) : ordre visuel Gameloft → studios → chargement →
  P55 observé, chemin natif non établi.
- **Import (hors périmètre)** : `reborn-import` extrait encore
  `splash/logo.png` sans usage dans le client.
