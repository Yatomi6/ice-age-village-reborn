# 52 — Validation après R9 (scènes, menus, boutons, focus, transitions, sons)

Note V11 du 26 décembre 2026, branche `agent/validation-post-r9`, base
`78735779bde2a950e7c53c760317dd647467b6ae` (« Intègre V10/R9, attribue R10
(visuels 1:1) et V11 (validation post-R9) »), qui contient V10 (`ba99ed6`) et
la fusion R9 (`86624ba` : `85839c6`). Rapport priorisé :
[docs/validation/rapport-v11.md](../docs/archive/validation/rapport-v11.md).
Aucun asset, sauvegarde, texte `.LANG`, son ni capture n'entre dans le dépôt :
captures et journaux restent locaux dans `~/iav-validation/post-r9/`.

## 1. Protocole exécuté

- **Binaire** : `target/debug/reborn-app` issu de `bash tools/agent.sh env
  ./dev agent check` (réussi sur la base, avant et après la passe
  documentaire), lancé par
  `bash tools/agent.sh env target/debug/reborn-app "$HOME/iav-cache"`.
- **Profil isolé** : `~/.local/state/reborn/agent/validation-post-r9/saves/`
  vidé avant chaque session (niveau 1, 500 pièces, 0 gland, 0/37 succès,
  32 collections, 1 320 quêtes, active `Decoration1`). Dossier resté vide en
  fin de passe (aucune sauvegarde `S` écrite).
- **Données** : cache partagé `~/iav-cache` en lecture seule ; extraction
  `~/iav-extracted` lue pour vérifier les clés `.LANG` ; manifeste audio
  `~/iav-cache/audio/manifest.tsv` (381 sons).
- **Affichage** : Hyprland 0.56.2 (Wayland), fenêtre
  `miniquad-application` « Ice Age Village: Reborn — atlas viewer » isolée
  sur le bureau 8, flottante en `0,26`, `1280×720` puis `938×522`. Captures
  `grim -g "0,26 1280x720"` puis `"0,26 938x522"` ; garde
  `activeworkspace == 8` et `activewindow.pid == PID` avant/après chaque
  capture, réessai automatique sinon.
- **Clavier** : fenêtre retrouvée par PID dans `hl.get_windows()`, focus par
  `hl.dispatch(hl.dsp.focus({window=w}))`, état de touche par
  `hl.dsp.send_key_state({mods, key, state, window=w})`. Touches nommées
  (`Return`, `Escape`, `P`, `G`, `N`, `O`, `K`, `H`, `V`, `E`, `B`, `L`,
  `M`, `F6`, `I`) ; flèches en keycodes xkb `code:113` (gauche), `code:114`
  (droite), `code:116` (bas), comme en V10 ; `Maj+F6` nécessite
  `Shift_L` maintenu (down, pause 0,3 s, `F6` down/up, `Shift_L` up) : la
  chaîne `mods="SHIFT"` seule dans le même envoi ne déclenche pas
  `is_key_down(LeftShift)`.
- **Souris** : les clics `mouse:272` de `hl.dsp.send_key_state` ciblent la
  fenêtre focalisée et atterrissent en surface-local `(1,1)`, pas sous le
  curseur. Un périphérique virtuel **uinput absolu** hors dépôt
  (`/tmp/v11_mouse.py`, `EV_ABS` `ABS_X/ABS_Y` 0..1919/0..1079, `BTN_LEFT`)
  positionne le curseur global exactement (vérifié par `hyprctl cursorpos`)
  puis envoie le clic : la fenêtre reçoit de vrais événements pointeur aux
  coordonnées visées. Helpers hors dépôt : `/tmp/v11_helpers.sh`,
  `/tmp/v11_mouse_cmd.py`, `/tmp/v11_launch.sh`, `/tmp/v11_launch938.sh`.
  Les clics sont rejoués seulement si bureau 8 + notre PID + curseur à ±2 px.
- **Incident de bureau partagé** : un autre agent (R10) exécutait des
  instances sur Xvnc et a changé le bureau actif pendant la passe. Un clic
  synthétique initial (57,56) a atteint une autre fenêtre avant la mise en
  place de la garde ; aucune fenêtre tierce fermée ou modifiée
  intentionnellement. Toutes les preuves retenues ont été reprises avec la
  garde active.

## 2. Captures locales retenues (hors Git)

- Dossier final : `~/iav-validation/post-r9/final/` — 45 PNG, 27 à
  1280×720 (`01-` à `27-`) et 18 à 938×522 (`30-` à `47-`), 14 Mio.
- Captures brutes et transitions : `~/iav-validation/post-r9/captures/`
  (dont `66-` à `72-trans-*`, `16-` à `26-938-*`, `31-` à `74-`).
- Journaux : `~/iav-validation/post-r9/logs/client-1280.log` (21 lignes,
  contient `leave main menu panels 0xc/0x12`, `collected
  fun_stonedrawingwall (+230 coins)`, `buy refused: ani_aardvark (...)`,
  `buy refused: ani_beaver (...)`), `client-938.log` (12 lignes),
  `client.out`/`client.err`.

Faits observés (tous sur le binaire de la base V11) :

| Preuve | Constat |
|---|---|
| `01-titre-1280`, `30-titre-938x522` | Titre localisé, fond original, 0 magenta |
| Titre → village | Clic centre (1280) et `Entrée` (938) ; `leave main menu` journalisé ; fondu `enter_fade` |
| `03-aide-clic-menu-*` | Clic réel sur `Menu` (ref 8,6,68,32) → aide R9 |
| `04-aide-lien-boutique-*`, `33-...` | Clic réel sur le lien `Boutique` → boutique |
| `05-`/`06-boutique-*`, `34-`/`35-` | Clic onglet `Animaux` (onglet 3) et ligne 3 → sélection/détail changés |
| `42-`/`43-boutique-fleche-*` | `code:114` (droite) change d'onglet ; `code:113`+`code:116` sélectionnent une autre ligne |
| `07-`/`08-`/`09-boutique-*` | Clics `Suiv.`, `Info` (affiche `ani_aardvark sprite 8 anim 2`), `Cat.±`, `Acheter` (refus immédiat verrou) |
| `10-statut-*`, `36-` | `B` : résumé niveau/XP/pièces/glands/objets/succès ; clic `Succès`/`Déblocages` ouvre les panneaux |
| `11-vip-*`, `37-`, `44-`/`45-` | `V` : lignes brutes `VIP_LEVEL_1 coin_level_up_1 15`… ; 3×`Bas` fait défiler de 3 entrées |
| `12-evenements-*`, `38-` | `E` : thèmes bruts `XMAS`, `HALLOWEEN`…, « calendrier indisponible » ; clic `Collections` ouvre Collections |
| `13-`/`14-`/`15-`/`16-aide-*`, `40-` | `F6` révèle `Retour`, 2e `F6` passe à `Boutique`, `Entrée` ouvre Boutique ; `Maj+F6` maintient `Shift_L` → focus inverse `Événements` |
| `17-`/`18-quetes-*` | Clic ligne 3 puis `Suiv.` changent sélection/détail ; `Quest_SkipBTN` brut |
| `19-`/`20-nurserie-*` | Clic emplacement 2 → sélection |
| `21-`/`22-collections-*` | Clic ligne 3 → sélection/détail |
| `23-succes-1280`, `24-minijeux-1280`, `41-minijeux-938x522` | `K` et `M` ; mini-jeux verrouillés niveau 1, boutons `1`/`2`/`Retour` |
| `25-`/`26-transition-*` | Fondu/glissement du panneau visible ; boutons d'action hors fondu (opaques ou disparus immédiatement) |
| `46-`/`47-village-focus-*` | `F6` sur village : cadre or sur la barre haut puis l'élément suivant |

## 3. Mesures locales

### 3.1 Pixels magenta

45/45 captures finales : **0 pixel magenta** (`R≥200, B≥200, G≤60`), mesuré
avec `tools/compare_captures.py::read_png`. Confirme V9/V10 et R7.

### 3.2 Différences exactes entre états (seuil 0)

| Paire | Pixels divergents | Ratio | MAE |
|---|---:|---:|---:|
| Village 1280 vs Aide (clic `Menu`) | 716 743 | 77,77 % | 104,81 |
| Aide vs Boutique (clic lien) | 302 631 | 32,84 % | 32,21 |
| Boutique Animaux vs clic ligne 4 | 23 700 | 2,57 % | 1,02 |
| Quêtes vs clic ligne 3 | 32 429 | 3,52 % | 2,42 |
| Nurserie vs clic emplacement 2 | 298 637 | 32,40 % | 9,59 |
| Collections vs clic ligne 3 | 24 062 | 2,61 % | 1,19 |
| Aide sans focus vs `F6` | 4 112 | 0,45 % | 0,49 |
| Aide focus `Retour` vs focus `Boutique` | 5 740 | 0,62 % | 0,75 |
| Transition ouverture t0 vs final | 667 654 | 72,45 % | 102,46 |
| Transition fermeture t0 vs final | 669 216 | 72,61 % | 117,59 |
| Village 938 vs Aide 938 | 360 059 | 73,54 % | 92,62 |
| Aide 938 vs Boutique 938 | 164 694 | 33,64 % | 32,33 |
| Boutique Animaux 938 vs clic ligne 3 | 18 260 | 3,73 % | 1,68 |

Les proportions élevées village→panneau incluent le fond et les animations
du village ; les écarts 2,6-3,7 % des clics de ligne mesurent le changement
de sélection/détail ; 4 112-5 740 px mesurent le cadre de focus.

## 4. Vérification des sons et libellés (source + cache local)

- **Manifeste** `~/iav-cache/audio/manifest.tsv` : 381 sons. Les 21
  `play_label("…")` de `main.rs` sont présents sauf `sfx_shop_object_buy` et
  `sfx_shop_object_locked` (aucune entrée `sfx_shop*`) → achats et refus
  d'achat silencieux (`main.rs` l. 1509-1516, 1558, 1570).
- **Flux audio** : `pactl list sink-inputs` affiche
  `PipeWire ALSA [reborn-app]` ; `pactl subscribe` montre des événements
  `new/change/remove` de clients audio pendant des actions UI (ouverture,
  focus, fermeture). Aucune écoute subjective, pas de vérification du label
  réellement joué.
- **Clés `.LANG`** (`~/iav-extracted/localization/22.pak_001.json`) :
  `VIP_LEVEL_1`, `coin_level_up_1`, `xp_quest_2`, `coin_quest_2`, `XMAS`,
  `HALLOWEEN` sont absents ; `MessageVillageStatus_Title` présent
  (« Statut du village ») mais non utilisé par `draw_page` ; `MainMiscBuy`
  présent (« Acheter ») ; `Quest_SkipBTN` = « Passer pour %i\[29] » affiché
  sans substitution.

## 5. Vérification des points R9 dans le code

- **Scènes/boutons** : `scene_ui::layout` (`scene_ui.rs` l. 55-115) construit
  les rangées de boutons par écran (`Retour` toujours en dernier) + grille de
  liens de l'aide ; `Controls::sync` (l. 151-165) remplace le panneau et
  revient au village ; `Controls::read` (l. 167-185) gère `F6`/`Maj+F6`,
  `Entrée` focalisé et le clic ; `Controls::draw` (l. 192-230) dessine les
  boutons et le cadre or de focus.
- **Projection** : `Scene::click`, `Viewport::hud` et `Rows::hit` partagent
  le repère 938×522 → fenêtre ; validé au clic réel aux deux résolutions.
- **Clics données** : `Rows` (boutique onglets/lignes, quêtes, collections,
  nurserie) sélectionne à la souris ; un seul déclenchement par image
  (`pressed` dérivé de `Action`).
- **Achat** : `entrée`/`Acheter` → `attempt_buy` direct (`main.rs`
  l. 3933-3960), pas de confirmation distincte malgré la note R9.
- **Clic village** : branche `else if !shop.is_empty()` (`main.rs` l. 4503)
  tente un achat sur le premier élément de l'onglet courant lors d'un clic
  sur le sol vide ; observé en direct (journal `buy refused: ani_aardvark`).
- **Transition** : `Fade` (l. 533-575) et `Ui::panel` (l. 2140-2180)
  appliquent `Effect` au panneau ; `controls.draw` (l. 5180) n'en reçoit
  pas → boutons hors transition.
- **Screens R9** : `Panel::{Status, Vip, Events, Help}` (`main.rs`
  l. 1251-1263) dessinés par `scene_ui::draw_page` (l. 290-360) ; textes
  client et clés brutes (`label(ui.lang, &b.vip_level, &b.vip_level)`).

## 6. Limites de la passe

- Profil vide niveau 1 : mini-jeux verrouillés (3/30), aucun succès, aucune
  collection complète, aucun achat réussi ; un objet prêt collecté par clic
  monde (+230 pièces, état mémoire, aucune sauvegarde écrite).
- Aucune écoute sonore ; vérification limitée au manifeste et au flux
  PipeWire. Aucune mesure instrumentée de la durée de transition.
- Aucune référence originale nouvelle ; aucune mesure H2 de conformité 1:1.
- Bureau Hyprland partagé avec R10 et changement de bureau en cours de
  passe ; preuves retenues sous garde bureau 8 + PID.
- Documentation seule : `main.rs` et fichiers interdits non modifiés.

## 7. Prochaine vérification

1. Corriger le clic village (achat implicite) et ajouter un test de
   non-achat sur sol vide.
2. Localiser VIP/Événements/Info/boutons, ajouter les sons d'achat manquants
   au cache local, implémenter la confirmation d'achat ou corriger la note.
3. Faire participer les boutons à la transition, corriger le retour/historique
   et l'ordre de focus.
4. Capturer les écrans R9 à 1280×720 et 938×522 après correctifs, comparer à
   des références originales à résolution/sauvegarde égales (R10), puis H2
   strict et `--baseline` sur le manifeste V9.
