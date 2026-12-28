# Tranche 1 — premier dialogue, panneau 55

Sources locales ARM64, adresses Ghidra (ELF + 0x100000). La capture privée sert uniquement au contrôle.

## Sélection et contenu

- 0048c6b4 initialise UI+0xa33 à 1 et +0xa34 à 0. 00505dc8 teste le premier octet. 00504e98 teste puis positionne le second. 00499b44 peut effacer le premier. La correspondance avec une sauvegarde absente reste à prouver.
- 00504ed8 référence 0165db50. 00504e98 résout via 0072ea74 les clés Dialog_NewStoryDialog_1_1 puis les suffixes 4 à 8. 006f36cc et 006f4858 préparent le type 4, les portraits 0 et 1 en alternance, le côté gauche puis droit et le fond 303. 006f39f4 met ces entrées en file. La fin appelle 004c888c.
- 006f4ae8 lit 01673078[type−3] (55), ouvre via 00497640 et sélectionne les widgets 5 ou 10. Cas 0x37 de 005e1844, table 0165b5e0 indexée par UI+0xb1c, frames 8 et 9. Au premier dialogue le fond et le portrait de 19_055 concordent déjà. Aucune page MainLoading ni astuce dans ce rendu.

## Composition statique du premier dialogue

- 004c135c lit des mots i16 LE, longueur 5 + mot 4. 0055332c, 00553678 et 005536bc résolvent le parent (T1 mot 27, T7 mot 11). Profil de référence 960 × 640, hauteur logique 640 (00743f98). La racine T1 applique les deux bits du mot 28. Les enfants liés à son identifiant suivent son déplacement en X. 0054313c lit la visibilité T1 au mot 10 et les échelles par axe.
- 0066637c et 006e17c8 résolvent les groupes à partir du code. 006e1844, appels 006e1c68 et 006e1ec4 à 00795324, profil 1, constante 0167278c (1,33) pour /30 index 3 et /28 index 2. 0078bf88 applique le facteur du sprite. Pour /26 index 3 et /24 index 4, les compagnons /27 et /25 contiennent 00 (004c2448, 004bfe7c). Pas de surcharge correspondante dans 006e1844. Facteur initial 1 de 00793404–0079340c. Correction (29/12) : le portrait `/26` index 3 reçoit le facteur 4/3 (`DAT_0167278c`, 1.33) de la table de compagnon `/27` (`FUN_004c2448`/`FUN_004bfe7c`, entrée 3) ; la queue `/24` index 4 reste à 1.0. Les tables de compagnon de l'APK locale contiennent « 00 » (repli) : le 4/3 est confirmé par la capture privée (bordure du portrait 201 px contre 151 px avant correctif) et appliqué dans `intro.rs` (échelle `unit * HD` autour de l'ancre du portrait, la queue reste à `unit`). 0055e354 lie aussi le portrait à UI+0xb40 via le mot 29.
- Branche 00569b8c du dispatch 01659640, ancre 2 pour le texte 5, ancre 7 pour le texte 10. 00619f8c dessine /28 index 2, frames 58, 59 extensible, 60 avec disque. Hauteur au moins égale aux deux extrémités, marge 30 de chaque côté du texte et du bord écran, recentrage vertical si nécessaire. Pour un seul bloc court, police 0x51a, palette 0, alignement 3 via 00543028. Largeur du T7 passée à 0053f6d8. 00790168 traite les coupures aux espaces. 0078f380 et 0078f350 lisent hauteur et interligne, différences des trois marqueurs Y de la frame 0. L'avance est le X du premier marqueur, espace inclus.
- Confiance élevée sur l'identité du panneau et les ressources. À vérifier séparément, placement exact des glyphes, facteur effectif du portrait et traitement de l'entrée. Aucun délai ni transition de fin déduits de l'image.

## Flèche séparée

La frame 60 contient le disque vide. 00497ab0–00497ac8 crée UI+0x1758 quand dialogue+0x99 est nul. 005f1250 charge /28 index 0 et appelle 0085664c pour l'animation 0. 00569bec–00569bfc passe le X du widget 4. 00619f8c positionne l'animation au Y du bas de bulle augmenté de 016587ac (46), via 008565dc puis 00856964. L'instant initial se lit dans le premier AFrame de l'animation, sans supposer de cadence.
