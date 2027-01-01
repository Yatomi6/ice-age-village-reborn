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
