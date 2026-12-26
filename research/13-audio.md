# 13 — Audio : pack `20000`–`20003`, `.mpc` (Musepack SV8), `soundpack`

Décodé le 26 déc. 2025.

## Conteneur du pack audio

Les 4 assets `assets/20000` à `20003` forment un seul **ZIP** avec données
préfixées :

- `20000` commence par un petit en-tête (`02 00 01 00 …`) suivi du descripteur
  **`soundpack` XML** en clair (56 Ko), aux offsets 19..56 231.
- La concaténation des 4 chunks contient un ZIP valide (signature `PK\x03\x04`
  à l'offset 56 237) avec **103 entrées** : 102 `.mpc` + `soundsInfo.dat`.

Le XML `soundpack` décrit **314 fichiers de sons** (315 entrées `<sound>`,
certaines répétées), classés par `bank` : `ANIMAL` (161), `UI` (65), `MC` (42),
`MUSIC` (18), `P_AMB` (15), `OBJECT` (8), `AMB` (6). Chaque entrée porte
`label`, `filename`, `loop`, `bus`, `group`.

Seuls **102 fichiers** sont embarqués dans ce pack de base ; les 212 autres
correspondent à des animaux/événements DLC ou des packs non installés.

## Format `.mpc`

Les `.mpc` sont du **Musepack SV8** (`MPCK`, `file` : `Musepack audio (MPCK)`,
`ffprobe` : `mpc8`, 32 kHz stéréo). Ils se décodent directement avec ffmpeg
(`-c:a pcm_s16le`, rééchantillonné ici à 44,1 kHz pour macroquad).

Exemple : `m_title.mpc` = 25,34 s, 65 kb/s, 32 kHz stéréo.

## Outil et cache

`tools/audio_extract.py [assets_dir] [cache_dir]` :

1. concatène `20000..20003`, extrait le XML et le ZIP en mémoire ;
2. convertit chaque `.mpc` en WAV 16-bit dans `~/iav-cache/audio/` (ffmpeg,
   uniquement à la construction du cache — jamais dans le dépôt) ;
3. écrit `~/iav-cache/audio/manifest.tsv` :
   `label`, `wav`, `loop`, `bus`, `bank`, `group`.

Résultat actuel : **381 WAV** dans `~/iav-cache/audio` (base 102 + pack DLC 279
supplémentaires, dont `sfx_roulette_tick.mpc` hors XML). Les fichiers non audio
du pack (`soundsInfo.dat`, `m_minigame_water.vxn`) sont copiés dans
`~/iav-cache/audio/extra/`.

## Client

`reborn-app` active la feature `audio` de macroquad et charge les **102 sons**
du cache (~5 s au démarrage). Musique/ambiance en boucle
(`sfx_amb_tundra_close`, `m_map_1`), SFX UI (achat, placement, pièce, clic) et
**SFX propres à chaque animal/décor** via `ElementDef::a0` (`sfx_aardvark`,
`sfx_beaver`…). Déclenchements branchés : achat/placement, collecte (clic +
`C`), navigation boutique (`P`).

## Reste à faire

- Le décodage de `soundsInfo.dat` et l'analyse des musiques, ambiances,
  déclenchements en jeu, groupes/canaux et priorités sont documentés dans
  [34-audio-jeu.md](34-audio-jeu.md). Les règles audio de l'original ne sont
  pas encore entièrement branchées dans le client réimplémenté.
- Brancher les SFX animaux (`sfx_*` de `21_001` / labels `ANIMAL`) et les sons
  d'interface des écrans futurs ; les xréfs UI déjà analysées sont recensées
  dans [30-interface-1to1.md §7](30-interface-1to1.md#7-sons-ui--déclencheurs-et-xréfs).
- Les 212 `.mpc` référencés au XML mais absents des packs ne sont pas dans
  l'APK (contenu DLC/serveur) ; l'extraction locale est complète.
