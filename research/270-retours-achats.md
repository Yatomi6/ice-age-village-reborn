# 270 — Appui, arrivée et refus d’achat

Lecture du dump ARM64 et du binaire privé. Les adresses incluent la base
Ghidra. Le client utilise le profil hors connexion.

## P19 et P6

Dans 19_019, les fiches de prix (34 et homologues) donnent 28_000,
images 53 au repos et 54 à l’appui, mots 6 et 20. Les trois boutons de
solde 135 à 137 donnent 24_004, images 45 et 312. Même convention que
la croix et les deux faces du bouton d’information (recherches 98, 117).
En P6 le bouton 3 a déjà ses deux états. La zone 13 porte le prix.
005fc818–005fc8a8 demande le rang zéro du modèle en P19 (recherche 89).
Ce portrait fixe est distinct du lecteur de l’animal au village.

## Arrivées libres

004dd404 (premier), 004d65a0 (compagnon en P19), 004e2e64 (compagnon
en P6) et 0067172c (éclosion) arment 0070bd80. 00709fec, 0070a4c0 et
0070a524 utilisent le même double décompte et la même caméra que les
recherches 91 et 268. Le lecteur +118 joue une fois l’animation 7 du
couple, 2 aux autres rangs. Durées prises dans 46_000. 0070b9b0 anime
le nouveau rang, puis 00709fec le remet au repos.

## Refus

Le dump de 004d5a1c ne restitue pas le saut 004d5e80. Dans le binaire,
la table des déplacements signés en 01658f00 mène pour les monnaies
0, 1, 3 à 004d5e84, 004d6cc4 et 004d6c44. Le manque +9cc est le prix
moins le solde de 00808580. Sur échec de 00749c88, 004d6ed0 et 004d718c
utilisent MessageIAP_Popup_ConnectionFailedCoin et
MessageIAP_Popup_ConnectionFailedCash (0165d140 et 0165d11a).
Le format est celui du refus de P30 (recherche 258).

En P6, 004e2bd0 et 004e2fc8 passent par 004da2e0 ou 004d5518 puis
00515b58. Hors connexion, cette branche affiche MainNoInternetConnection.
Le son demandé est sfx_ui_denied. La lecture audio reste hors du client
graphique actuel (U071).

Les cœurs passent par 004cdb20 dans les deux parcours. Le dialogue de
type 1 emploie MessageSocialCurrency_NeedMore avec la différence décimale
et MessageCashConfirmCancel/Yes. 004cda5c ferme P30 et P19 puis 00493de0
appelle 004e590c. Si le bit 0 du profil +2b0 est absent, la clé est
Android_Tutorial_Social_LockedInformation. Le client de profil neuf
ne valide pas la quête sociale et ne fournit pas la carte réseau.
Le type 0 est une notification, le type 1 utilise 19_003, fiches 3 à 9.
