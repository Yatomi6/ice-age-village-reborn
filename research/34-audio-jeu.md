# 34 — Système audio en jeu (`libiceage.so`, `soundpack` XML, `soundsInfo.dat`)

Analyse statique en lecture seule du binaire `libiceage.so` (Ghidra base `0x100000`),
du descripteur `soundpack` XML (APK `20000..20003` et AMZ `20.split_0001..0006`),
de `soundsInfo.dat` et du cache `~/iav-cache/audio/manifest.tsv`.

Complète [13-audio.md](13-audio.md).

## Sources et méthode

- Binaire : programme `libiceage.so` du projet Ghidra `iav`, base `0x100000`.
  Le projet a été copié vers `/home/yatomi/tmp/ghidra_proj_n1b` puis ouvert
  avec `analyzeHeadless -noanalysis -readOnly` et les scripts de
  `tools/ghidra/`. Les adresses ci-dessous sont les adresses Ghidra, sans
  relocalisation supplémentaire.
- Tables audio : XML `soundpack` inclus dans les assets `20000..20003` et dans
  les splits AMZ `20.split_0001..0006` ; les sections pertinentes sont
  `<groups>`, `<banks>`, `<events>` et `<sound>`. Le manifeste local
  `~/iav-cache/audio/manifest.tsv` fait le lien label → WAV, `loop`, bus,
  banque et groupe ; `~/iav-cache/audio/extra/soundsInfo.dat` est la table
  binaire des 102 fichiers du pack de base. Ces fichiers locaux n'ont pas été
  copiés dans le dépôt.
- Confiance **élevée** : appel ou condition visible dans la décompilation, ou
  valeur directement lue dans une table. **Moyenne** : interprétation d'un
  état/nom ou reconstruction affectée par le découpage Ghidra. Une limite
  explicite ci-dessous prévaut sur une interprétation plausible.

## 1. Architecture du gestionnaire audio (`DAT_019af7a8`)

Le moteur s'appuie sur le singleton global `DAT_019af7a8` (confiance : **élevée**,
décompilation Ghidra) :

- `+0x10` : contexte bas niveau du moteur audio Gameloft (`FUN_00ef*`).
- `+0xf0` : base de données issue du descripteur `soundpack` (résolution nom →
  id numérique via `FUN_00f3d95c`, métadonnées son via `FUN_00f3e58c`, banque via
  `FUN_00f3daf8`).
- `+0xf8` / `+0x100` : `std::map<int, SoundHandle>` des instances actives
  (indexées par l'id du son).

### API wrapper (`0x74171c`–`0x742a10`)

| Adresse | Signature reconstituée | Rôle | Confiance |
|---|---|---|---|
| `0x74171c` | `IsPlaying(mgr, name)` | Résout l'id (`0xf3d95c`) puis appelle `0x741748` | élevée (Ghidra) |
| `0x741748` | `IsPlayingById(mgr, id)` | Cherche le handle dans `mgr+0xf8`, appelle `0xef685c` | élevée (Ghidra) |
| `0x7417fc` | `SetVolume(vol, mgr, name)` | Applique le volume au handle actif (`0xef5454`) | élevée (Ghidra) |
| `0x741920` | `GetState(mgr, name)` | État du handle (`0` absent, `1` lecture, `2` pause, `4` arrêté — déduit des appelants `0x641148`/`0x64174c`) | moyenne-élevée (Ghidra) |
| `0x741a10` | `Pause(mgr, name)` | Met en pause via `0x741a3c` | élevée (Ghidra) |
| `0x741b0c` | `Resume(mgr, name)` | Reprend via `0x741b3c(0.0f, mgr, id)` → `0xef5b68` | élevée (Ghidra) |
| `0x741c44` | `Stop(mgr, name, fade_ms)` | Arrête avec fondu `fade_ms / 1000.0` (`DAT_0165865c = 1000.0`) via `0xef5a08` puis nettoie le handle (`0xf91af0`) | élevée (Ghidra) |
| `0x741dfc` | `PlayIfNotPlaying(out, vol, mgr, name, loop, fade_ms)` | Appelle `0x741ed0` seulement si `!IsPlayingById` | élevée (Ghidra) |
| `0x741ed0` | `Play(out, vol, mgr, name, loop_override, fade_ms)` | Joue le son si non muet (`*PTR_DAT_01984ac8 == 0` et `0x496fc4() == 0`) et non déjà actif ; `loop_override == -1` utilise le flag XML `loop`, `1` force la boucle, `0` force le one-shot ; appelle `0xef5794` | élevée (Ghidra) |
| `0x742118` | `GetSoundId(mgr, name)` | Retourne l'id interne via `0xf3d95c` | élevée (Ghidra) |
| `0x7422e8` | `SetGroupVolume(vol, fade, mgr, group, enable)` | Règle le volume/activation d'un groupe (`0xef6b50`) | élevée (Ghidra) |
| `0x742a10` | `IsMusicEnabled(mgr)` | `FUN_00ef6dd0(ctx, "MUSIC") > 0.0f` | élevée (Ghidra) |

Les appels de gameplay observés fournissent généralement `vol=1.0` (ex.
`FUN_00641148` (`0x641148`) pour les nappes, `FUN_006a3608` pour Kung Fu
Scrat, `FUN_006db16c` pour Sid Diving). `SetVolume` change le gain d'un son
actif ; le crossfade tundra fixe explicitement les gains de close/far à
`f` et `1-f`. La restauration du curseur musique calcule
`*(int*)(state+0x93c) / 100.0` pour le groupe `MUSIC` (`FUN_0064174c`).
`Stop(..., fade_ms)` convertit les millisecondes en secondes avec
`fade_ms / 1000.0` (`FUN_00741c44`, `DAT_0165865c`). Confiance élevée
(décompilation Ghidra, appels aux adresses indiquées).

Pour les règles §§4–6 : une ressource nommée est attestée par sa ligne
`<sound label="…">` du XML et son entrée label/WAV dans `manifest.tsv`;
un événement aléatoire est attesté par `<event label="…">` et ses sons
candidats. Les noms de fichiers du pack de base sont également recoupables
dans `soundsInfo.dat`. Les lignes ci-dessous indiquent ces tables avec les
adresses Ghidra ; si l'entrée manque, cette absence est signalée.

> **Correction par rapport à `30-interface-1to1.md`** : `FUN_00741c44` est un
> **arrêt avec fondu en millisecondes** (`Stop`), pas une lecture temporisée.
> Ainsi, dans `FUN_004bcc38` (`case 0xc/0x12`), `FUN_00741c44(mgr, "m_title", 300)`
> **arrête** `m_title` avec un fondu de 300 ms.

## 2. Format `soundsInfo.dat` (décodé)

Source : `~/iav-cache/audio/extra/soundsInfo.dat` (2 485 octets, extrait du pack
de base APK `20000..20003`). Confiance : **élevée** (parsing exact jusqu'à
l'octet 2 485/2 485).

- `u16_be` : nombre d'entrées (`102`).
- Pour chaque entrée :
  - `u8` : longueur du nom de fichier ;
  - `ascii[len]` : nom `.mpc` (ex. `m_map_2.mpc`) ;
  - `u8[3]` : 3 octets de flags.

Seulement **2 combinaisons** de flags existent sur les 102 entrées :

| Flags | Nombre | Entrées | Interprétation |
|---|---|---|---|
| `(2, 2, 3)` | 14 | `m_map_1..8`, `m_title`, `m_storytelling`, `m_minigame_kungfu_fight_{intro,loop,loose,win}` | Musiques (streaming/canal musique) |
| `(1, 2, 3)` | 88 | Tous les autres `.mpc` du pack de base | SFX / boucles courtes |

## 3. Hiérarchie des groupes, banques, priorités et polyphonie

Source : XML `soundpack` dans `20000..20003` (APK) et `20.split_0001..0006`
(AMZ). Les deux versions sont **identiques** sur `<config>`, `<groups>`,
`<banks>` et `<events>` (formatage entier vs flottant uniquement : `1` vs `1.0`).
Confiance : **élevée** (XML lu directement).

Pour faire la correspondance vers les fichiers, `soundpack/<sound>` donne le
`label`, `filename`, `loop`, `bus`, `bank` et `group`; les mêmes colonnes
label/WAV/loop/bus/banque/groupe sont dans `~/iav-cache/audio/manifest.tsv`
(381 enregistrements, 381 WAV uniques). Le manifeste est sans ligne d'en-tête ;
un enregistrement local a une banque vide. Les règles de lecture en jeu
ci-dessous citent séparément les adresses d'appel Ghidra et la ligne/table
audio qui identifie la ressource. Confiance élevée pour la correspondance
extraite ; la banque vide ne permet pas d'inférer une catégorie.

### Configuration (`<config>`)

`apiversion="1.1.0"`, `console="iPhone"`, `descriptorversion="0.0.0"`,
`mixingrate="Default"`, `nameofgame="Ice Age"`, `outputmode="Default"`.

### Groupes de mixage (`<groups>`, 15 entrées)

Tous les groupes sont rattachés à `bus="Master"`, `enable="yes"`, `gain="0.0"`.

| Groupe | Parent | `mode3d` | Autre attribut |
|---|---|---|---|
| `master` | — | — | `killonresume="yes"` |
| `SFX` | `master` | `yes` | |
| `VFX` | `master` | `no` | |
| `MUSIC` | `master` | `no` | |
| `m_int` | `MUSIC` | `no` | |
| `m_env` | `MUSIC` | `no` | |
| `sfx_ui` | `SFX` | `no` | |
| `sfx_3D` | `SFX` | `yes` | |
| `sfx_3D_relative` | `SFX` | `relative` | |
| `sfx_3D_pitched` | `SFX` | `yes` | |
| `sfx_3D_pitched_relative` | `SFX` | `relative` | |
| `sfx_prod_elements` | `SFX` | `no` | |
| `sfx_prod_elements_m` | `SFX` | `no` | |
| `sfx_amb` | `SFX` | `no` | |
| `voices` | `VFX` | `no` | |

### Banques, limites de lecture simultanée et priorités (`<banks>`, 9 entrées)

Toutes les entrées `<sound>` du XML (383 dans AMZ) portent `priority="1.0"` et
`loadingflags="none"`. La gestion des collisions repose donc sur les banques :

| Banque | Parent | `maxplaybacks` | `priority` | `behaviour` |
|---|---|---|---|---|
| `default` | — | 10 | 1 | `do nothing` |
| `MUSIC` | `default` | 1 | 1 | `do nothing` |
| `MC` | `default` | 4 | 1 | `steal oldest` |
| `OBJECT` | `default` | 3 | 1 | `steal oldest` |
| `AMB` | `default` | 2 | 1 | `do nothing` |
| `P_AMB` | `default` | 1 | 1 | `do nothing` |
| `NPC` | `default` | 4 | 1 | `steal oldest` |
| `UI` | `default` | 4 | 1 | `steal oldest` |
| `ANIMAL` | `default` | 10 | 1 | `steal oldest` |

### Événements aléatoires (`<events>`, 14 entrées)

Tous de `type="random"` :

| Label | `params` | Sons candidats |
|---|---|---|
| `m_map` | 1 | `m_map_1..m_map_8` |
| `env_p_amb_dino` | 1 | `sfx_p_amb_dino_01..03` |
| `env_p_amb_mammoth` | 1 | `sfx_p_amb_mammoth_01..03` |
| `env_p_amb_sloth` | 2 | `sfx_p_amb_sloth_01..04` |
| `env_p_amb_tiger` | 2 | `sfx_p_amb_tiger_01..04` |
| `evt_scrat` | 4 | `sfx_scrat_run_01..06` |
| `evt_scrat_moves ` *(espace final)* | 4 | `sfx_scratch_moves_1..7` |
| `evt_kungFuScrat_punch` | 1 | `sfx_scrat_punch_01..02` |
| `evt_kungFuScrat_kick` | 1 | `sfx_scrat_kick_01..02` |
| `evt_kungFuScrat_warCry` | 1 | `sfx_scrat_war_cry_01..03` |
| `evt_scrat_swipes` | 1 | `sfx_swipe_1..3` |
| `evt_pirana_hit` | 3 | `sfx_pirana_hit_1..6` |
| `evt_egg_shakes` | 2 | `sfx_shake_1..4` |
| `evt_dive_stroke` | 2 | `sfx_dive_stroke_01..04` |

## 4. Musiques par écran / état

| Écran / État | Son(s) | Règle observée | Provenance (Ghidra + table audio) | Confiance |
|---|---|---|---|---|
| Village principal / Dino World | `m_map` → `m_map_1..8` | Boucle de mise à jour avec 7 flags de blocage (`+0x17d1`, `+0x17d6`, `+0x17d2`, `+0x17f8`, `+0x17f9`, `+0x1be0`, `+0x17a9`). Si `+0x12013 != 0`, restaure le volume du groupe `MUSIC` à `*(int*)(state+0x93c) / 100.0`. Si une piste `m_map_1..8` est en pause (état `2`), elle est reprise (`Resume`). Sinon délai aléatoire `rand(0..1) * 10000.0 + 5000.0` ms (**5–15 s**), puis si état écran dans `{0,1,6,7,33,47}` (masque `0x8000000000c3` + `0x21`) ou drapeau monde `+0x4e8+0xa8`, appel à `FUN_004bf960(this, 0)` qui lance `m_map` (volume `1.0`). | `FUN_0064174c` (`0x64174c`), `FUN_004bf960` (`0x4bf960`), `DAT_016587b8 = 10000.0`, `DAT_016587bc = 5000.0`; XML `<event label="m_map">` et `<sound label="m_map_1..8">`, manifeste WAV correspondants | élevée |
| Arrêt musiques carte | `m_map_1..8` | `Stop(name, 300)` sur chacune des 8 pistes (fondu 300 ms) | `FUN_004dfb14` (`0x4dfb14`); XML `<sound label="m_map_1..8">`, manifeste WAV correspondants | élevée |
| Écran/état `case 0x22` | `m_title` | `PlayIfNotPlaying`, volume `1.0`, boucle selon XML, si le son n'est pas déjà actif | `FUN_005e0850` (`0x5e0e34`) ; soundpack `<sound label="m_title">`, banque `MUSIC`, groupe `m_env`, `loop=yes` | élevée sur l'appel, moyenne sur le nom d'écran (état `0x22` non identifié ici) |
| Fermeture / retour du menu | `m_title` | Arrêté avec fondu `300 ms` dans `FUN_004bcc38` (`case 0xc/0x12`) et `fade=0` dans `FUN_00523e30` ; `FUN_0053a504` l'arrête aussi avec `300 ms` | `0x4bcdb0`, `0x523e54`, `0x53a59c` ; soundpack `<sound label="m_title">` | élevée |
| Intro / narration | `m_storytelling` | Chaîne référencée mais xréfs dans une zone non découpée en fonctions | `FindStr` chaîne `0x16648bb`, xréfs `0x4afe94..0x4afef4`; XML `<sound label="m_storytelling">`, entrée `soundsInfo.dat` | moyenne |
| Kung Fu Scrat — intro → combat | `m_minigame_kungfu_fight_intro`, `m_minigame_kungfu_fight_loop` | L'intro est lancée au démarrage ; transition combat : `Stop(intro, 300)` + `Play(loop, 1.0, -1, 0)` | `FUN_006a171c` (`0x6a171c`), `FUN_006a3608` (`0x6a3608`); XML `<sound>` de ces labels, banque `MUSIC`, manifest WAV correspondants | élevée |
| Kung Fu Scrat — victoire | `m_minigame_kungfu_fight_win` | `Stop(loop, 300)` + `Play(win)` + `Play(sfx_piranha_falling)` | `FUN_006a2bfc` (`0x6a2bfc`); XML `<sound>` des labels, manifest WAV correspondants | élevée |
| Kung Fu Scrat — défaite | `m_minigame_kungfu_fight_loose` | `Stop(loop, 300)` + `Play(loose)` + `Play(sfx_scrat_fails)` | `FUN_006a2924` (`0x6a2924`); XML `<sound>` des labels, manifest WAV correspondants | élevée |
| Kung Fu Scrat — sortie | `loop`, `win`, `loose` | `Stop(..., 300)` sur les 3 pistes à l'état `7` | `FUN_006a3608` (`0x6a3608`); XML `<sound>` des trois labels, manifest WAV correspondants | élevée |
| Sid Diving — intro | `m_intro_1` | Joué si absent (`IsPlaying == 0`) ; coupé (`fade=0`) à la transition NIS | `FUN_006db16c`, `FUN_006de31c`, `FUN_006de600`; XML `<sound label="m_intro_1">`, manifeste WAV | élevée |
| Sid Diving — jeu | `m_minigame_water` (`.vxn`) | Lancé à la fin du NIS (`sfx_dive_nis_end` + `m_minigame_water`), maintenu actif dans la boucle de jeu | `FUN_006de600`, `FUN_006db16c`; asset `.vxn` dans `audio/extra/`, sans entrée `<sound>`/manifest | élevée |
| Sid Diving — victoire | `m_win` | Joué si absent pendant l'état de fin/victoire | `FUN_006db16c` (`0x6db16c`, chaîne `DAT_01672685`); label/fichier à identifier dans le soundpack/manifest | moyenne |
| Sid Diving — défaite | `sfx_lose` (`m_lose.mpc`) | Joué si absent **et** `IsMusicEnabled()` (`0x742a10`) | `FUN_006db16c` (`0x6db16c`), `0x742a10`; XML `label="sfx_lose"`, filename `m_lose.mpc`, manifest `sfx_lose` | élevée |

> **Anomalie originale repérée (`FUN_0064174c`)** : dans le test de reprise de
> `m_map_4` (état `2`), il manque un `return` / `goto LAB_00641a18`, ce qui fait
> enchaîner le test sur `m_map_5`. Les autres pistes `m_map_1..3` et `5..8`
> retournent immédiatement.

## 5. Ambiances et sons environnementaux

Gérés par `FUN_00641148` (cadencé à **1 000 ms** via `+0x180`, mêmes 7 flags de
blocage que `FUN_0064174c`) et arrêtés par `FUN_004dfbcc` (fondu **200 ms**) :

- **Nappe continue village** (`+0x11fe8 == 0`) :
  - Lance `sfx_amb_tundra_close` et `sfx_amb_tundra_far` en boucle (`loop=-1`,
    XML `yes`) si absents, ou les reprend si état `2`.
  - Crossfade piloté par le zoom : `fVar7 = (zoom - min_zoom) / (max_zoom - min_zoom)`
    borné dans `[0.0, DAT_01658630]` ; `close = fVar8`, `far = 1.0 - fVar8`
    (`fVar8 = 0.0` si `+0x1be3 != 0`).
  - *Quirk à vérifier en exécution* : `DAT_01658630` vaut `100.0f` (alors que
    `1.0 - fVar8` suppose une plage `[0, 1]`). Probablement un clamp interne ou
    une constante partagée avec le pourcentage de volume.
  - **Provenance/confiance** : `FUN_00641148` (`0x641148`), `FUN_004dfbcc`
    (`0x4dfbcc`); XML `<sound>` labels `sfx_amb_tundra_close` et
    `sfx_amb_tundra_far`
    (`loop=yes`, banque `AMB`, groupe `sfx_amb`) et manifest WAV ; élevée,
    sauf l'échelle du clamp (moyenne).
- **Nappe continue Dino World** (`+0x11fe8 != 0`) :
  - Lance/reprend `sfx_amb_dino_world` (`loop=-1`, XML `yes`).
  - **Provenance/confiance** : `FUN_00641148` (`0x641148`),
    `FUN_004dfbcc` (`0x4dfbcc`); XML `<sound label="sfx_amb_dino_world">`,
    manifest (`AMB`, `sfx_amb`, `loop=yes`) ; élevée.
- **Ambiances ponctuelles** (`env_p_amb_*`) :
  - Intervalle aléatoire : `20 000 + rand() % 10 000` ms (**20–30 s**) entre deux
    déclenchements.
  - Condition d'écran : état `10`, ou masque `{0,1,6,7,33,47}`.
  - Si au moins un dinosaure (`ani_trex`, `ani_triceratops`, `ani_baryonyx`,
    `ani_pteranodon`, `ani_stegosaurus`) est présent dans le village : joue
    `env_p_amb_dino` (forcé one-shot `loop=0`).
  - Sinon : 50 % (`rand() % 100 < 50`) `env_p_amb_mammoth`, 50 % `env_p_amb_sloth`
    (forcés one-shot `loop=0`).
  - Note : `env_p_amb_tiger` n'est pas déclenché dans `FUN_00641148`, mais
    `sfx_p_amb_tiger_01..03` sont bien arrêtés dans `FUN_004dfbcc`.
  - **Provenance/confiance** : `FUN_00641148` (`0x641148`),
    `FUN_004dfbcc` (`0x4dfbcc`); XML `<event>` et `<sound>` pour
    `env_p_amb_{dino,mammoth,sloth,tiger}`, manifest (`P_AMB`, `sfx_amb`) ;
    élevée pour cadence et choix, moyenne pour l'interprétation des événements.
- **Éléments environnementaux** (`FUN_007217d4`, `short +0x32 == 5`) :
  - Village (`+0x11fe8 == 0`) : `sfx_ice_tunnel`.
  - Dino World (`+0x11fe8 != 0`) : `sfx_geyser`.
  - **Provenance/confiance** : `FUN_007217d4` (`0x7217d4`); XML
    `<sound label="sfx_ice_tunnel/geyser">`, manifest WAV ; élevée.
- **Tremblement de terre** : `sfx_earthquake_loop` référencé à `0x6f477c` et
  `0x6f481c` (hors fonction découpée Ghidra).
  - **Provenance/confiance** : xréfs `0x6f477c`, `0x6f481c`; XML
    `<sound label="sfx_earthquake_loop">`, manifest (`P_AMB`, `sfx_amb`,
    `loop=yes`) ; moyenne, le déclenchement exact n'étant pas reconstruit.

## 6. Déclenchements `sfx_*` et événements notablement confirmés

| Contexte | Son(s) / Événement | Détail | Provenance (Ghidra + table audio) | Confiance |
|---|---|---|---|---|
| Kung Fu Scrat (actions) | `evt_kungFuScrat_warCry`, `evt_kungFuScrat_punch`, `evt_kungFuScrat_kick`, `evt_pirana_hit` | Coups / cris / impacts ; `sfx_piranha_bite`, `sfx_scrat_cryout`, `sfx_piranha_appear_01`, `sfx_gong` passent par `PlayIfNotPlaying` (`0x741dfc`) | `FUN_006a3608` (`0x6a3608`), `FUN_006a2d8c`; XML `<event>` correspondants et `<sound>`/manifest des candidats | élevée |
| Kung Fu Scrat (chute piranha) | `sfx_piranha_falling`, `sfx_piranha_falldown` | Déclenchés sur transition d'animation | `FUN_006a2bfc` (`0x6a2bfc`), `FUN_006a3608` (`0x6a3608`); XML `<sound>` et manifest WAV | élevée |
| Sid Diving (gameplay) | `sfx_dive_nis_start`, `sfx_dive_nis_end`, `sfx_dive_underwater_amb`, `sfx_countdown`, `sfx_dive_fish_hit` | `sfx_dive_underwater_amb` et `sfx_countdown` sont maintenus actifs pendant la phase de jeu | `FUN_006de31c`, `FUN_006de600`, `FUN_006db16c` (`0x6db16c`); XML `<sound>` et manifest WAV (`sfx_dive_underwater_amb` en boucle) | élevée |
| Nurserie / œuf | `evt_egg_shakes` | Joué à la fin du cycle d'animation ; cooldown `(+0x1b4) / (stage * 2 + 2)` | `FUN_00681ed0` (`0x681ed0`); XML `<event label="evt_egg_shakes">` et sons candidats, manifest WAV | élevée |
| Roue de loterie | `sfx_lottery_wheel_tik`, `sfx_lottery_wheel_slows_stops`, `sfx_post_lottery` | `FUN_008194c8` force `loop=1` sur `sfx_lottery_wheel_tik` (bien que `loop="no"` en XML), puis `Stop(..., 0)`. `FUN_00819a58` et `FUN_006b7420` le jouent en one-shot par cran. Arrêt : `sfx_lottery_wheel_slows_stops`. | `FUN_008194c8`, `FUN_00819838`, `FUN_00819a58`, `FUN_006b7420`, `FUN_00817d14`; XML `<sound>`/manifest (tick avec espace final au XML, voir §7) | élevée |
| VIP | `sfx_ui_gold_vip_cue` | Joué lors de l'événement VIP (`+0x66`) | `FUN_00530dc8`, `FUN_00527efc`; XML `<sound label="sfx_ui_gold_vip_cue">`, manifest WAV | élevée |
| Événement communautaire | `sfx_ui_commevent_win` | Joué à la victoire de l'événement | `FUN_007dc548` (`0x7dc548`); XML `<sound label="sfx_ui_commevent_win">`, manifest WAV | élevée |
| Boutique verrouillée / achat | `sfx_shop_object_locked`, `sfx_shop_object_buy` | Références à ces labels lors des états verrouillé/achat ; fichiers non trouvés dans les packs locaux | `FUN_004d1da8`, `FUN_004e2bd0`, `FUN_0088d7ac`, `0x488d40`; absence de lignes correspondantes dans XML/manifest | moyenne (références; le fichier audio n'est pas disponible localement) |

Les déclenchements UI génériques (`sfx_ui_open`, `sfx_ui_close`, `sfx_ui_back`,
`sfx_ui_select`, `sfx_ui_confirm`, `sfx_ui_denied`, quêtes, nurserie,
collections, boutique, etc.) sont recensés avec xréfs et niveaux de confiance
dans [30-interface-1to1.md §7](30-interface-1to1.md#7-sons-ui--déclencheurs-et-xréfs).
Cette table est la provenance détaillée pour les sons UI ; ici, les événements
spécifiques aux mini-jeux et à l'environnement sont complétés par les lignes
ci-dessus.

## 7. Correspondance `libiceage.so` ↔ pack `.mpc` / `manifest.tsv`

Bilan du croisement automatique (138 chaînes audio uniques détectées dans
`libiceage.so` vs 381 WAV dans `~/iav-cache/audio/manifest.tsv`) :

- **120** labels `sfx_*` / `m_*` présents dans le binaire et dans `manifest.tsv`.
- **Écarts XML / ZIP dans le pack AMZ** (`20.split_0001..0006`) :
  - `sfx_roulette_tick .mpc` (espace final dans le XML) vs `sfx_roulette_tick.mpc`
    dans le ZIP — d'où sa classification « hors XML » par `tools/audio_extract.py`.
  - `m_lose.mpc` est déclaré **deux fois** dans le XML : `label="sfx_lose"`
    (`bank="OBJECT"`, `group="sfx_prod_elements"`) et `label="m_lose"`
    (`bank="MUSIC"`, `group="m_env"`). `tools/audio_extract.py` dédupliquant par
    `filename`, seul `sfx_lose` figure dans `manifest.tsv`.
  - `m_minigame_water.vxn` : format Gameloft **`VoxN` `0.0.1`** (`56 6f 78 4e 10 00 00 00 30 2e 30 2e 31 ...`, 670 463 octets), copié brut dans `~/iav-cache/audio/extra/`, non converti en WAV.
- **Chaînes présentes dans `libiceage.so` mais absentes de `manifest.tsv`** :
  - `m_map` : nom d'événement aléatoire (`<event>` XML), pas un fichier.
  - `m_minigame_water` : fichier `.vxn` (présent dans `extra/`).
  - `sfx_dive_stroke_0` : préfixe de formatage pour `sfx_dive_stroke_01..04`.
  - `sfx_scrat_run_07` (`FUN_006d937c`) : absent du pack AMZ (seuls `01..06` existent).
  - `sfx_shop_object_buy` (`0x488d40`) et `sfx_shop_object_locked` (`FUN_004d1da8`,
    `FUN_004e2bd0`, `FUN_0088d7ac`) : absents du pack AMZ/APK.

## 8. Limites

- Les fonctions hors découpage automatique Ghidra (`m_storytelling` à
  `0x4afe94..0x4afef4`, `sfx_earthquake_loop` à `0x6f477c/0x6f481c`,
  `sfx_shop_object_buy` à `0x488d40`) n'ont pas été désassemblées
  manuellement.
- Le format audio `VoxN` (`m_minigame_water.vxn`) n'est pas encore décodé.
- L'unité exacte de `DAT_01658630` (`100.0f`) dans le crossfade `tundra_close` /
  `tundra_far` (`FUN_00641148`) reste à vérifier dans `FUN_00ef5454` (et en jeu).
- Les SFX par animal/décor stockés dans la table XOR32 `21_001.bin`
  (`ElementDef::a0`) n'ont pas été recoupés individuellement dans ce lot.
