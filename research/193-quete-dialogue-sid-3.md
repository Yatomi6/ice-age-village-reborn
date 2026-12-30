# 193 — La fenêtre de dialogue de Sid (lot `quete-dialogue-sid-3`)

Base : `main` = `5d91102`. Dump : `~/tmp/reborn-exports/all.txt`. Cache du
propriétaire (hors dépôt) : `/var/tmp/reborn-p55.qVWSpREh`.
Capture propriétaire (hors dépôt) :
`/tmp/pi-clipboard-43fe059d-0fa9-4b43-8de6-4e1aedcdd643.png` — 1305 × 662,
recadrée (elle ne couvre ni toute la largeur ni toute la hauteur du canevas).

## 1. Mesures de la capture (établi)

| Élément | Capture (px) | Canevas (÷ 1,63) |
|---|---|---|
| panneau, bordure blanche comprise | x 404..1276, y 61..380 → 873 × 320 | ~536 × 196 |
| remplissage bleu `#29ACFF` | x 420..1258, y 77..361 → 839 × 285 | ~515 × 175 |
| ligne 1 « Swing by so we can put our brilliant » | y 160..193, x 529..1153 | large 383 |
| ligne 2 « heads together and figure out where to » | y 204..237, x 494..1184 | large 424 |
| ligne 3 « start! » | y 248..274, x 795..883 | large 55 |
| pas de ligne | 44 | 27 |
| portrait (cercle bleu + anneau blanc) | à gauche du panneau, x < 404 | — |
| flèche jaune vers la niche | y 454..~525, large 121 | large ~70 |

L'échelle 1,63 est déduite du texte : la ligne la plus large mesure 424 unités
de canevas et la zone de texte de P55 (`panels/19_055.bin`, fiche 5) fait
**444** de large ; elle ne rentrerait pas (538 > 444) avec l'échelle 1,284 que
donnerait la largeur du panneau. Le pas de ligne mesuré (44 px) divisé par le
pas du corps de police 1_000 (23 + 4 = 27) donne 1,63 et confirme la lecture.

## 2. Les fiches : c'est le widget P55, pas P24 (établi)

La capture n'est **pas** le panneau P24. C'est le widget de dialogue **P55**,
déjà décrit par `panels/19_055.bin` (12 fiches) et déjà implémenté dans
`crates/reborn-app/src/loading/intro.rs` (`Dialogue`) pour les sept répliques
du niveau 2 :

| Fiche 19_055 | Contenu | Sprite / frame |
|---|---|---|
| 1 | portrait, ancre (143, 503) | `26_003` frame 8 (cercle bleu plein `#29ACFF` 173 × 176) |
| 2 | bulle, ancre (622, 541) | `28_002` frames 58, 59, 60 (9 parts : haut 53, milieu 29 étiré, bas 61, remplissage 488 de large) |
| 3 | queue de la bulle, ancre (286, 550) | `24_004` frame 363 |
| 4 | flèche animée, ancre (935, 581) | `28_000` frame 36 |
| 5 | zone de texte (400, 502, 444 × 60) | police `1_000` |

Le bleu `#29ACFF` (41, 172, 255) est le même que le `28_002` frame 48 de P24 :
c'est la couleur commune des panneaux de la planche `28_002`, pas une preuve
que P24 est utilisé ici. **Tailles** : la bulle P55 au facteur HD (1,33) fait
511 × 1,33 = **680** de large (remplissage 649) ; la capture en donne ~536
(remplissage 515) à l'échelle du texte. Écart constaté, voir §5.

## 3. Le texte (établi)

Clé `.LANG` : **`TutorialsTutorial_Quest_QuestGiver`**, présente dans les 22
`22.pak_*.bin` du cache. Anglais (capture, verbatim) :

> Swing by so we can put our brilliant heads together and figure out where to start!

Français (`22.pak_001.bin`) : « Viens ! Qu'on connecte nos cerveaux brillants
pour savoir par quoi commencer ! ». La valeur anglaise est **identique** à
celle de la capture : la capture et la clé se confirment l'une l'autre.

La chaîne existe dans `libiceage.so` (décalage fichier 0x1759948) sans pointeur
et aucune des 20 233 fonctions décompilées ne la cite (`tools/cases.py --str
Quest_QuestGiver` : 0 ; `--str TutorialsTutorial` : `00685b04` et `006f9fc8`,
qui n'emploient que leurs propres clés en clair). Le site d'affichage reste
donc non sourcé côté code ; c'est la capture qui établit l'écran.

## 4. Ce que le client fait (implémenté)

- `intro.rs` : `Dialogue::load` passe par un `build` commun ; nouvelle
  entrée `Dialogue::quest_giver` avec la seule ligne
  `TutorialsTutorial_Quest_QuestGiver` du côté 0 (portrait à gauche).
  `draw_widget` sépare le widget de son fond P55 : la réplique se pose sur le
  village, comme sur la capture.
- `hud.rs` : `quest_dialogue` (chargé au démarrage), `quest_greeting` (déjà
  montrée). `quest_greeting_due(retour_au_village, quête_offerte, déjà_montrée)`
  décide de l'ouverture : file P55 finie (`!shows_lines`) et `quest_offer`
  armée. Elle est dessinée sur le village, au même titre que le HUD, et le
  premier clic la referme (`Dialogue::advance`) **sans** ouvrir P24 — celui-ci
  reste réservé au clic sur la bulle (`clicked_panel_phase`).

## 5. Ouvert (à trancher)

- La **hauteur** de la bulle de la capture (~196 unités de canevas) dépasse
  celle que donne la règle P55 pour trois lignes (`block = 3 × 27 − 4 = 77`,
  extra = max(0, 77 + 60 − 151) = 0, soit 151) ; et la **largeur** au facteur
  HD (680) dépasse la mesure (~536). La règle de taille propre aux bulles de
  tutoriel n'est pas établie : le client applique la règle P55 telle quelle.
- Le portrait n'est pas mesuré de façon sûre : l'anneau est coupé par le bord
  gauche du recadrage.
- Aucun essai graphique : la capture ne donne pas l'ordonnée absolue du
  panneau dans le canevas, le placement vertical vient donc de la table
  (`19_055` fiche 2, y = 541, borné par `MARGIN`).
