# 257 — Tiroir de P0 et menu du profil neuf

Relecture du dump et de l'ELF ARM64 du dossier 66 (même SHA), puis des
blocs décompressés du cache. Les adresses sont celles de Ghidra.

## Entrée et rendu

005e0850, P0, décalage 0x2d8 / 8 = 91, lie 0049e3a4. 19_000 donne
la planche 4, frame 47. Le texte 98 est dans ce bouton. 0049e3a4 vérifie
006f7e3c(0,0,0x5b), quitte plusieurs panneaux, coupe le debug +1200f,
appelle 004cc270 et 00741af4 (musique), 00497640(12,0,1) et pose +a29.
La consigne Shop ne donne accès qu'à 87. En village libre, exposer le
tiroir de 004954b4. 0049ea08 efface +a29 et ferme 12 par 004bcc38.
0049e844 traite d'autres panneaux. Pas de preuve pour fermer au clic
extérieur ou geler les horloges. Isoler les entrées monde sous la pile
(+240, 00553e64, 005540c4). 00497640 choisit la transition 2 pour P12.

005f68d0 / 0055e500, ordre des fiches de blobs/19_PPP.bin.
005536bc, racines et ancres aux mots 26/27, 18/19, 10/11 pour les
types 1, 2, 7. 0055e1c8, 0078baac, 00663d7c pour la boîte de frame.
005df2ec puis 005df594 lisent le numéro de texte au mot 17 du type 2
et la police au mot 7. Pour ces pages, section Main du fichier 22.pak.
La liste des clés, polices et adresses du [§6 de 66](66-panneau-ui.md)
est confirmée par les références ELF 005662b0, 0058f430…0058fba0.
Mais 19_012 a **25** images initiales, puis les textes dès 25 et six
icônes à partir de 49. Le décalage n'est pas uniforme. Appariement par
centre du rectangle dans la frame et cible du rappel (confiance moyenne).

| Bouton P12 | Texte du cache | Rappel et effet |
|---|---|---|
| 0 | — | 0049ea08 village |
| 2 | 26 | 0052694c réglages |
| 3 | 28 | 0051201c P25 |
| 4 | 27 | 005205fc service web, sous conditions réseau |
| 5 | 25 | 0052229c consentement si +b3e et gestionnaire +31 nul |
| 6 | 29 | 0052177c suppression, masqué dans la table |
| 7 | 45 | 005335bc P41 réservé QA, préférence et +1c6 |
| 8, 9 | — | 004caf88 retourne directement |
| 10 | 32 | 005235b0 P34 |
| 11, 12, 13 | 33, 43, 44 | 005210a4, 005228e8, 00521410 pages externes |

005e0850 masque 14 à 17 et 19. Pas d'appel réseau dans ce lot.

## Pile et données

- 004c97bc choisit P17 si 0081def0 est faux, sinon P15 si 0081deb4,
  P16 sinon. 0081ddb4 met +15, +22 et +c à zéro, donc **P16** à
  l'initialisation sans données de compte. 00514ccc appelle 004c8848
  qui retire les trois variantes. P16, boutons 2…5, ouvre P46, P35,
  P27 et P112 par 00523f70, 00514bf0, 0051356c et 00524114.
  P15 sans notifications, P17 ajoute la connexion (005f44c4).
- P27, langue déjà connue, 005e0850 masque 0 et 7, lie 1 à 005265e4.
  Boutons 8…22, rappels 005266dc…00526754. P35 ferme par 0051e538.
- 007838e4 initialise +364 et +365 à 1. P46, 005e0850, 00529594,
  bascule 20/21 et image 14. P112, 005241e0 inverse +365 et commute
  6/7 et 4. Fermetures 00524084 et 0052417c. Textes 00563468,
  0056b2d0, 0056b3f8, 005653bc, 00568594 et 005686cc.
- P25, 00512090, 0051326c, 005132f8 et 00513384 remplacent 25 par
  P26 avec +1af4 de 0 à 3. 0049cbb8 rouvre 25. 00513420 ferme
  l'aide. 00523c08 ouvre P108, 00523eb4 le ferme. 005715ac et
  00560f0c référencent le support et le titre de contact.
- P26, 00512118, branche 0081de64 vraie et 0081deb4 fausse.
  Comptages 019860f8. Initialiseur 003c825c relu par émulation locale
  des constructions de chaînes, tableaux de clés de titres 019ad640,
  019ad9a0, 019adc10, 019add30 et corps à +ae0. Les exceptions COPPA
  sont distinctes. Les textes restent dans le cache. Polices 00512118
  (+28e8 et +28d0), largeur de la fiche 2.
- P34, 00523688, 00644534, 21_021 (nombre u32 LE, index u32,
  longueur u16, clé puis trois u32 type, planche, frame). Type 2
  police 0x51c, type 4 image, autres 0x51a. Départ hauteur de la
  première fiche divisée par quatre, délai 0x578 ms, 65 unités/s,
  boucle 005540c4. Croix 2, 00523e30.

## Contrôle complémentaire du dispatch

Table 01659640, P25 00562dec et P108 00560ec4 utilisent tous deux
Contact_Contact_Menu_Title (fiches 12 et 4). P27 0056069c n'utilise
MainLang_Title que si la langue n'est pas encore choisie. P35 0055ff0c
indexe 0165a19c à partir de la fiche 2. Les libellés 5,9,…,33 renvoient
aux clés IOS aux adresses 0057c6f8, 0057cb54, 0057c874, 0057cf98,
0057d68c, 0057c9d8 (clé MainHelp), 0057c2f8 et 0057d510. Les états
suivants lisent +32b…330, +333 et +331, tous à 1 en 007838e4.
0051d9b8 et suivants basculent ces octets. 005540c4 gère le glissement
de P26 et P35, limites par les fiches 3 et 2. Pour P46, 00563400
sélectionne 25 son, 26 effets, 27 musique. 00565350 distingue 8,9,10
sur P112. Les changements ne sont ici qu'en mémoire.

## Contrôle après capture

- 005f68d0, cas 0 et 12, saute P0 lorsque +17ac est armé, peint le
  voile 0xaf110000 puis garde le sommet. Fond 202 à HD (006e1844,
  [117](117-p6-croix.md)), croix 200 à 1. 0061e5f0 ajoute 0x96000000,
  MainCredits_Title à +20, corps à +1b40, type 3 version de l'APK
  (0061ece8), types 1 et 2 en palette bleue.
- 0061f180 compose les clés Contact_Contact_Menu_Address et
  Contact_Contact_Menu_Email séparées par LF (0173af0e), dans la fiche 5.
- 004878e8 écrit 0x3c aux deux volumes +940 et +93c. 004b70c4 active
  les deux canaux. 005147f0, 00514868, 00514b1c et 00514b94 coupent
  et restaurent. 005148c4 et 005540c4 P46 utilisent la largeur de
  la frame 46 autour de X4, curseurs 5 et 10, frames 30/65 et 39/65.
  00563440, 0056b2a8, 0056b3d0, 00565398 et 0056856c sélectionnent
  le slot 0x520 (1_006 en FR, 004c02d4), palette 1 comme P35.
- 005266dc…00526754 donnent l'indice à 0049b4d0. 005264c0 puis
  00526588 retirent P27 en jeu. Nom saisi conservé, MessageHUD_Name
  relu à défaut. 0048d344 écrit le système, hors périmètre du lecteur
  de nom actuel. Pas d'écriture d'un format de substitution.

0051da60 limite le clic des notifications au rectangle 2. 0051db00
remplace leur frame par 0x2b à l'arrêt, 00514d2c découpe la zone.
0052664c et 004c02d4 distinguent les jeux de glyphes. Pour la cible
actuelle on conserve les langues du même atlas latin et cyrillique
(0 à 4, 8 à 10 et 13 selon le masque 0x138 de 004c02d4), sans réinitialiser l'état du village.

0049d4c8 limite le pas à 50 ms et termine le mode 2 au-delà de
350 ms. 0055e500 pose +81c = t/350, puis le rétablit à 1. Pas de
lecture directe de ce facteur dans 0054313c. L'application aux couches
reste à vérifier. Le saut final de 005e0850 masque aussi la fiche 18.
