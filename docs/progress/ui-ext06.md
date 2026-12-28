# EXT06 — Montée de niveau

Base df8a82fc21a0592ecc8a3196d68a6aa8f128596d, branche agent/ui-lot-ext06-ani04.
Fichiers de cette fiche dans crates/reborn-app/src/ui_levelup.rs et cette note.

## Parcours vérifié

Après sess.tick, la boucle village compare le niveau courant à last_level,
initialisé depuis la session. level_up_events utilise la courbe 21_011,
l'heure injectée et une base de pièces absente. La bannière notice utilise
uniquement events.last() ou le niveau courant si la courbe manque. Le son
part une fois par hausse détectée. Aucun appel de production à LevelUpScreen.
Confiance élevée par lecture du client. Les recherches 64, 65, 75 et C72
ne prouvent pas l'ouverture automatique de P11. Contrôle local en lecture
seule de 19_011, 46 images et 28 textes, sans preuve de routage.

## Correctif et test

LevelUpScreen::from_events(&[LevelUp], &LevelUpLabels) fournit un itérateur
d'écrans indépendants dans l'ordre reçu. Retour respecte désormais la suspension
comme le pointeur et draw cesse après fermeture. Convention du client.
Le test consecutive_levels_close_once_without_bonus vérifie 1 → 2 → 3 à
7000 ms, aucun gain sur 3 → 3, aucune récompense ni mention VIP sans données,
fermeture unique par bouton puis Retour, relâchement isolé sans effet.
Titre allemand synthétique et interaction à 938×522, 1168×730, 1280×720
et 1024×768. Confiance élevée sur les commandes, métriques de police inconnues.
Après correction d'une durée de vie Rust, bash tools/agent.sh env cargo test
--locked -p reborn-app ui_levelup a réussi les 15 tests.

## Suite intégrateur

Dans main.rs après level_up_events et avant events.last(), collecter l'itérateur
avec les libellés locaux dans une file persistante. Dessiner sa tête, consommer
la saisie modale et dépiler uniquement sur Action::Close. Conserver le repli
sans courbe. Vérifier deux fermetures puis retour au village sans nouveau gain.
Branchement et rendu à valider par l'intégrateur, hors autorisation EXT06.
Contrôles communs du lot consignés dans la remise ANI04.
