# 217 — montée de niveau (`0xb`) : pourquoi le rendu mesuré n'arrivait pas à l'écran

Suite de `research/214`. Le lot -6 avait 27 tests verts mais l'écran ne changeait
pas chez le propriétaire. Trois constats, dans l'ordre où ils ont été établis.

1. **La branche mesurée peint en pixels logiques, pas en pixels écran.**
   `measured_box` / `measured_px` rendent des fractions de `width × height`, or
   `draw` reçoit `width = w` et `height = REFERENCE_HEIGHT` (`640`, canevas de
   `00743f98`) : les boîtes sont donc **logiques**. Le chemin modèle convertit
   ensuite par `unit` (`pos * unit`, `unit * stretch`), le chemin mesuré ne le
   faisait pas : le panneau `0xb` sortait à `1 / unit` de sa taille
   (`unit = 1280/1137,78 = 1,125` en 1280 × 720, `1,6875` en 1920 × 1080) et
   n'était plus ancré en bas. Correction : `pos * unit`, `scale * unit` pour les
   sprites mesurés et `unit` passé à `paint_measured_backdrop` (intérieur bleu
   et cartes). La zone cliquable (`hit`) reste en logique : le point du clic y
   est déjà converti (`Point::from(mouse) / unit`).
2. **Les tests du lot -6 ne touchaient pas le dessin.** Ils vérifient
   `measured_box` et `measured_px` (arithmétique pure) ; aucun n'assertait que
   `draw` emploie ces boîtes. Deux tests ajoutés (`tests_conversion_unite`)
   figent la conversion : à 1280 × 720, 1920 × 1080 et 2560 × 1440 le panneau
   couvre les mêmes fractions de l'écran (`0.110 04..0.890 50`),
   `level_up_panneau_mesure_couvre_les_memes_fractions_a_toute_resolution`.
3. **Ce qui n'a pas pu être vérifié cette session.** `level_up::draw` n'est
   appelé que lorsque `TutorialExit::LevelUpPanel` est le sommet de la pile
   (`00526f88`), c'est-à-dire après la sortie du tutoriel (`award_exit_xp`), qui
   demande des clics du joueur. Une exécution de 55 s avec
   `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1` n'écrit aucun journal
   « Sortie du tutoriel » : `draw` n'a **jamais** été appelé, donc ce mode
   d'aperçu ne montre pas la montée de niveau sans interaction. La trace
   temporaire posée dans `draw` (`REBORN_LEVELUP_TRACE`) a été retirée ; la
   comparaison à l'original après clics reste à faire (propriétaire).
4. `Sprite::load` exige un contexte graphique (`macroquad` : `THREAD_ID.is_some()`),
   donc `fit_frame` (`bounds` de la frame) ne se sonde pas en test unitaire sans
   cache graphique : c'est l'hypothèse ouverte n° 2 du relais, à lever en jeu.

`cargo test --locked -p reborn-app level_up` : **29 passés, 0 échec**.
