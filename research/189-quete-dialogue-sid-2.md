# 189 — Le dialogue de Sid avant P24 (lot `quete-dialogue-sid-2`)

Base : `main` = `f5184ec`. Dump : `~/tmp/reborn-exports/all.txt`. Cache du
propriétaire (hors dépôt) : `/var/tmp/reborn-p55.qVWSpREh`.

Retour du propriétaire (30 décembre) : au retour au village, l'original montre
une **fenêtre de dialogue de Sid qui dit de cliquer**, pas le panneau P24 ;
P24 ne doit s'ouvrir **que** sur le clic de la bulle.

## 1. Les deux entrées de `006c89b0` (établi)

- `006c7be0` (retour au village), corps lu ligne 60 du dump : il cherche le nom
  de la quête dans la table `+0x1f8` (`006d349c`), lit le drapeau `+0x52` de la
  définition, parcourt `006c7e48(gestionnaire, -1)` et, sur égalité de nom,
  appelle `006c89b0(gestionnaire, index, 0, 0)` (branche `LAB_006c7dd8`).
  Si le nom est absent de la table, il passe par `006c57b8`, seul appelant de
  `006c9af0` (qui pose `+0x52` et arme l'offre).
- `0071f160` (clic sur la bulle), corps lu : `006c89b0(gestionnaire,
  *(int *)(+0x344), 1, 0)` puis `004973e0(UI, 9)` et `0071eae8(gestionnaire)`.

## 2. Le troisième argument n'est pas lu (établi, contradiction avec 182)

`006c89b0` : 519 lignes de corps (dump l. 446621 et suivantes). Recherche de
`param_3` : **aucune occurrence** hors de la signature. Seul `param_4`
(quatrième argument, testé `& 1`) est lu, et les deux appelants passent `0`.
Conclusion : `006c7be0` et `0071f160` ouvrent **le même panneau** pour la même
quête. La fiche (cas 24 = présentation, cas 8 = tâches, cf. `005e0850` lu par
`Panel::load`) dépend de l'état de la quête, pas du site d'appel. La lecture
de 182 (« argument 0 → Intro, argument 1 → Tasks ») ne tient donc pas.

Conséquence retenue : le panneau ne doit être ouvert **que** par le clic
(`0071f160`), et il ouvre la présentation (titre, texte d'introduction, bouton
d'acceptation), dont l'acceptation mène aux tâches (`QuestAction::AcceptIntro`).
Le retour au village n'ouvre plus rien. C'est la demande du propriétaire.

## 3. Le dialogue : introuvable, donc non écrit

Recherche d'une clé dont le texte dise de cliquer sur la quête :

- `22.pak_001.bin` (FR) et `22.pak_000.bin` (EN) : aucune valeur ne contient à
  la fois « cliqu/appui/bulle/icône » et « quête/quest » ;
- `Quest_Hint_Breeding1` = « ASTUCE : Chaque famille est composée 2 parents et
  2 enfants. » — une astuce, pas une consigne de clic ;
- `TutorialsTutorial_Quest_QuestGiver` (FR : « Viens ! Qu'on connecte nos
  cerveaux brillants pour savoir par quoi commencer ! », EN : « Swing by so we
  can put our brilliant heads together and figure out where to start! »)
  existe dans les `.LANG`, et la chaîne est aussi dans `libiceage.so`
  (décalage fichier 0x1759948) — mais **aucune** des 20 233 fonctions
  décompilées ne la cite (`tools/cases.py --str Quest_QuestGiver` : 0) et
  aucun pointeur vers cette adresse n'existe dans le `.so`. Son affichage par
  un écran précis n'est donc pas prouvé ;
- le dispatch des bulles tuto est `00685b04` (switch sur l'étape `profil+0x1130`,
  garde `profil+0xa30`, textes lus par nom d'animation, ex. `ani_sloth2` au cas
  0xe) et `006f8930` (panneaux tuto, cas 1 → `006f9fc8`). Aucun de leurs cas
  n'affiche la ligne du donneur de quête.

Rien n'est donc écrit pour ce dialogue : pas de clé, pas d'écran, pas de
déclencheur sourcés. Entrée `UNKNOWNS` U038 dans le relais.

## 4. Ce qui change dans le client

- `hud.rs` `draw` : l'ouverture automatique `show_quest(OFFER_PHASE)` au retour
  au village est retirée (champ `quest_intro` supprimé) ; l'ancrage caméra sur
  Sid et la bulle posée sont inchangés.
- `hud.rs` `release_at` : la décision est isolée dans `clicked_panel_phase`,
  qui n'ouvre P24 que sur un clic dans la bulle après la file P55.
- `quest.rs` : `OFFER_PHASE` supprimée ; `CLICK_PHASE = Phase::Intro` ; le test
  des phases suit.

## 5. Vérification

`cargo test --locked -p reborn-app quest` : 13 passés, 1 ignoré (cache privé).
`cargo test --locked -p reborn-app story` : 3 passés.
`the_quest_panel_opens_on_the_bubble_click_only` et
`the_bubble_click_opens_the_intro_phase` couvrent la règle du clic.
Aucun essai graphique (pas de Xvfb) : le rendu du panneau au clic et l'absence
de panneau au retour au village restent à juger à l'écran par le propriétaire.
