# 213 — « Ce n'est toujours pas le bon dialogue de Sid » (lot `quete-dialogue-sid-8`)

## 1. Ce que dit la capture de référence (original, Waydroid, 1305 × 662)
Bulle bleue P55 à droite, grand portrait de Sid à gauche, texte sur 3 lignes :
« Swing by so we can put our brilliant heads together and figure out where to
start! » = valeur `.LANG` de `TutorialsTutorial_Quest_QuestGiver`
(EN ; FR : « Viens ! Qu'on connecte nos cerveaux brillants pour savoir par quoi
commencer ! »), avec la bulle de quête (nid d'oiseau) et la flèche orange.

## 2. Relevé des clés qui parlent de cliquer sur la quête
Les 31 clés `TutorialsTutorial_Quest_*` du cache (`lang/22.pak_000.bin` EN,
`22.pak_001.bin` FR) passées en revue : `Breeding1_*`, `Inventory1_*`,
`LandExpansion_Select`, `Placement1_*`, `QuestGiver`, `Up2SocialCurrency*`,
`Up3AddRandom1_*`, `Up7CollectFerver_Intro`, `Visit_*`. **Aucune** ne dit
« clique sur la quête » : ce sont des consignes d'action (bouton, carte, ami).
La seule qui correspond au moment de l'image est `QuestGiver`. Les valeurs
`TutorialsTutorial_Quest_Visit_Tap_NPC` / `_Tap_Visit` concernent la carte des
amis, pas la bulle de quête. La formulation du propriétaire (« demande de
cliquer sur la quête ») désigne donc bien `QuestGiver`.

## 3. Ce que le client affiche réellement (sonde temporaire, retirée)
`eprintln!` posé dans `Dialogue::build` (intro.rs) et forçage de la réplique
par `REBORN_HUD_PREVIEW=questgiver` (hud.rs), journal :
- `SONDE dialogue [file P55 du niveau 2] clé=Dialog_NewStoryDialog_1_1…1_8`
  puis `Dialog_NewStoryDialog_2_1…2_6` : les deux files P55 du niveau 2 ;
- `SONDE dialogue [réplique de Sid] clé=TutorialsTutorial_Quest_QuestGiver
  texte="Viens ! Qu'on connecte nos cerveaux brillants pour savoir par quoi
  commencer !"`.
Capture de notre client (fenêtre réelle 475 × 258, `grim -g`) pendant la sonde :
c'est la **file P55 de première ouverture** (`Dialog_NewStoryDialog_1_1`) qui
occupe l'écran, avec son petit portrait et son bouton « suivant » vert — la
réplique de Sid est chargée mais **recouverte** (chemin normal de
`loading.rs` : le dialogue P55 se dessine après `hud.draw`).

## 4. Conclusion
La clé et la ligne sont les bonnes ; l'écart n'est donc pas le texte mais
**l'écran qui le porte** : tant que la file P55 (1_x puis 2_x) est ouverte, la
réplique `QuestGiver` est sous elle. Le point d'armement du client
(`sid_glide`, armé quand le second dialogue passe à `Done` + `focus_story_actor(0)`)
est une reconstruction : l'original montre `QuestGiver` avec la bulle de quête
déjà posée, ce qui suppose que la file P55 est finie à ce moment — non vérifié
en jeu, faute de source sur l'ordre exact. Voir UNKNOWNS à ajouter.

## 5. Tests
`loading::intro::quest_giver_tests::la_replique_de_sid_garde_la_cle_du_widget_de_quete`
(clé et côté épinglés). Sonde retirée après relevé.
`cargo test --locked -p reborn-app` : voir rapport du lot.
