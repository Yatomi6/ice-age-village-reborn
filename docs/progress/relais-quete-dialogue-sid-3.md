# Relais · lot `quete-dialogue-sid-3` — la fenêtre de dialogue de Sid

Preuves, mesures et limites : [research/193](../../research/193-quete-dialogue-sid-3.md).
Worktree `agent/quete-dialogue-sid-3`, base `main` = `5d91102`.
Capture propriétaire du 30 décembre (hors dépôt) :
`/tmp/pi-clipboard-43fe059d-0fa9-4b43-8de6-4e1aedcdd643.png`, 1305 × 662.

## Ce que le propriétaire demandait

Au retour au village, la **fenêtre de dialogue avec Sid** qui dit de cliquer
sur la quête (capture fournie). Le lot 189 n'avait rien pu écrire faute de
source ; la capture en est une.

## Acquis du lot

1. **L'écran est identifié** : c'est le widget de dialogue **P55**
   (`panels/19_055.bin`, 12 fiches) déjà implémenté pour les sept répliques du
   niveau 2 — portrait `26_003` frames 8/9 à gauche, bulle `28_002` frames
   58/59/60 (9 parts, remplissage `#29ACFF`), queue `24_004`, flèche animée
   `28_000` frame 36, texte en police `1_000`. **Ce n'est pas P24**, dont le
   cadre bleu frame 48 partage seulement la couleur.
2. **Le texte est sourcé** : clé `.LANG` `TutorialsTutorial_Quest_QuestGiver`
   (22 langues du cache). La valeur anglaise est mot pour mot celle de la
   capture. La clé reste citée par aucune fonction décompilée : le site
   d'affichage n'est pas sourcé, seule la capture l'établit.
3. **Mesures** (échelle 1,63 déduite de la zone de texte 444 de P55) :
   panneau 536 × 196, remplissage bleu 515 × 175, pas de ligne 27, trois
   lignes de 383 / 424 / 55 de large, flèche sous la bulle.
4. **Implémentation** :
   - `intro.rs` : `Dialogue::build` commun, `Dialogue::quest_giver` (une seule
     ligne, côté 0), `Dialogue::draw_widget` qui pose le widget **sans** le
     fond P55 (la réplique se pose sur le village, comme sur la capture) ;
   - `hud.rs` : `quest_dialogue` + `quest_greeting`, règle
     `quest_greeting_due(retour, offerte, déjà montrée)` ; elle s'ouvre au
     retour au village (file P55 finie), se dessine sur le village et le
     premier clic la referme **sans ouvrir P24**. P24 reste réservé au clic
     sur la bulle (`clicked_panel_phase` inchangé).

## Zones touchées (fichiers partagés)

- `hud.rs` (partagé avec `hud-barre-haut-3`, modifications localisées) :
  chargement de `quest_dialogue` (après `second_dialogue`, l. ~370) ; champs
  `quest_dialogue` et `quest_greeting` dans `Habitat` (l. ~131) et leur
  initialisation (l. ~511) ; bloc de dessin inséré juste avant le cas 2 de
  `step` dans `draw` ; garde de fermeture en tête de `release_at` (après le
  calcul de `p`) ; nouvelle `quest_greeting_due` avant `clicked_panel_phase` ;
  deux tests (`the_sid_greeting_comes_once_at_the_village_return`,
  `the_sid_greeting_widget_loads_from_the_cache`, ce dernier ignoré faute de
  cache et d'affichage).
- `intro.rs` : `QUEST_GIVER_LINES`, `quest_giver`, `build`, `draw_widget`,
  `draw` qui délègue. Aucun comportement des sept répliques n'est modifié.
- Aucun autre fichier. `quest.rs`, `village.rs`, `walkers.rs`, `level_up.rs`,
  `market.rs` : intacts.

## Vérification

- `cargo test --locked -p reborn-app quest` : 13 passés, 1 ignoré.
- `cargo test --locked -p reborn-app hud` : 55 passés, 1 ignoré.
- `the_sid_greeting_comes_once_at_the_village_return` couvre l'ouverture
  unique, la fermeture au clic (drapeau) et la porte de P24 inchangée.
- **Non vérifié** : le test ignoré `the_sid_greeting_widget_loads_from_the_cache`
  (pas de cache + `xvfb-run` absent du poste) ; le rendu à l'écran.

## Entrées `UNKNOWNS` à ajouter

- **remplacer U038** (le dialogue de Sid n'est plus « non sourçable ») par :
  - **U039 — taille de la bulle de tutoriel.** La bulle de la capture mesure
    ~536 × 196 en unités de canevas, quand la règle P55 (frames 58/59/60 au
    facteur HD 1,33 : 680 de large, hauteur = 151 + extra où extra = 0 pour
    trois lignes de la police 1_000) en donne une autre. La règle de hauteur
    propre aux bulles de tutoriel (`00685b04`) n'est pas décodée : le client
    applique la règle P55 telle quelle, la bulle est donc plus petite que
    l'original.
  - **U040 — site d'affichage de `TutorialsTutorial_Quest_QuestGiver`.**
    La chaîne existe dans les `.LANG` et dans `libiceage.so` (0x1759948) mais
    aucune des 20 233 fonctions décompilées ne la cite et aucun pointeur ne la
    vise : le déclencheur exact (étape du tutoriel `profil+0x1130`, garde
    `profil+0xa30`) n'est pas établi. Le client l'ouvre à la fin de la file
    P55, d'après la capture.
  - **U041 — portrait de la capture** : l'anneau blanc est coupé par le bord
    gauche du recadrage, sa boîte ne peut pas être mesurée.
