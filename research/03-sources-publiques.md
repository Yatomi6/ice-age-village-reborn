# 03 — Sources publiques et travaux communautaires

## Histoire du jeu et versions

- **Sortie initiale** : 5 avril 2012 (iOS), puis Android et autres plateformes (Windows Phone, Kindle, Nook). Développeur/éditeur : Gameloft, licence Ice Age (Blue Sky Studios / 20th Century Fox).
- **Plateformes** : iOS, Android, Windows Phone 8, Kindle Fire, Nook ; version J2ME/BlackBerry séparée (2013).
- **Dernière version iOS** : `3.7.0` (31 juillet 2025, correctifs). Dernière version Android analysée ici : `3.6.9a` (versionCode 369400).
- **Retrait des stores** : d'après le wiki Ice Age, le jeu a été retiré des boutiques le 15 mars 2026 (toujours accessible via l'historique de téléchargement).
- Jalons de contenu (trailer/notes) : mise à jour « Continental Drift » (2012), ajout de **Dino World** (printemps 2013), événements saisonniers (Floral Festival, Circus…), jusqu'aux events/animaux limités des versions 3.5.x.

Sources : iPa4Fun (historique des versions), App Store, Archive.org (versions iOS 1.0.0 → 1.1.7), wiki Fandom.

## Systèmes de jeu documentés (wiki Fandom)

- **Boucle** : construire des habitats 4×4 pour animaux, récolter des pièces, acheter/élever des animaux, remplir des missions données par les personnages (Sid, Manny, Diego, Ellie, Scrat, Buck, Granny…), jouer aux mini-jeux, participer aux événements.
- **Monnaies** : Coins (pièces), Acorns (glands, premium), Hearts (cœurs), Silver Coins (pièces d'argent des mini-jeux), Holiday Tokens (événements).
- **Habitats** : plus de 20 habitats (Ice World et Dino World) : Plains (50 000 pièces), Steppes (100 000), Ice Flow, Mountain, River, Stone, Burrows, Rocks, Pond, Sea, Aviary Tree, etc. Personnalisation des habitats au niveau 40 (pièces/glands/cœurs).
- **Dino World** : déblocable au niveau 25 contre 70 glands, coût dégressif jusqu'à gratuit au niveau 35 ; personnage Buck donne des missions ; dinosaures achetables avant déblocage.
- **Familles** : chaque animal a une « famille » (mâle/femelle/bébé) à compléter ; les familles complètes débloquent collections et récompenses.
- **Missions** : il faut ouvrir la mission dans l'onglet « Goals » pour que les actions comptent ; saut de mission payant en glands (coût dégressif selon l'avancement) ; missions distinctes Ice World / Dino World.
- **Mini-jeux** : *Kung Fu Scrat* (payant en Silver Coins / glands), *Sid's Egg Rescue*.
- **Collections** : récompenses en glands et animaux.
- **Fonctions sociales** : amis, visites de villages, cadeaux, Scrat caché dans les villages visiteurs, classements/événements communautaires.
- **Niveaux** : la récompense en glands à la montée de niveau passe de 1 à 5 jusqu'au niveau 50, puis 10 au-delà — le wiki ne documente pas de plafond dur clairement (à confirmer).
- **Bonus quotidiens** : 5e jour = 10 glands ; 10e jour et plus = décorations.
- **Autres** : piles de neige, arbre à hyrax, agrandissements de terrain, arbre de guilde, VIP (Platinum VIP = changements d'habitat gratuits), etc.

## Rétro-ingénierie communautaire déjà réalisée (à réutiliser)

| Source | Contenu utile |
|---|---|
| ZenHAX — « Gameloft GLLib / Ice Age Village (extensionless files) » | Format AuroraX, script QuickBMS `uno_friends_aurora.bms`, chunks découpés par 1 Mio |
| ZenHAX — « Gameloft Binary Sprite (.BSPRITE/RAW) » | Textures ETC1 + alpha séparé, tailles stockées avant les données |
| ZenHAX — « Gameloft Localization Binary (.LANG) » | Format des fichiers de localisation + script QuickBMS |
| ZenHAX — « Ice Age Village (IceAge save files) » | Sauvegardes XOR32 + sérialisation, fonctions `ENCODE_XOR32`/`DECODE_XOR32` |
| TCRF (The Cutting Room Floor) — Ice Age Village | Chaînes de debug, cheat menu (Level Up, Unlock Full Store, Game Speed, Quest Cheat…), IDs de test, Chaîne `Can't find quest:` |
| Wiki Fandom Ice Age Village | Habitats, animaux, missions, collections, monnaies, Dino World, événements |
| Archive.org | Anciennes versions iOS (IPA) pour comparaison de formats |
| Forums/GitHub (bartlomiejduda/Tools) | Outils communautaires sur formats Gameloft (à vérifier avant usage) |

## Pistes de recherche à poursuivre

- Récupérer une version antérieure (< 3.3.2) avec symboles pour retrouver les fonctions de désérialisation et les clés XOR32.
- Réassembler les chunks découpés (fichiers > 1 Mio listés dans `pack.info`).
- Identifier les tables de paramètres (animaux, coûts, missions) dans les blobs extraits.
- Compléter les tables (missions complètes, niveaux, prix) depuis le wiki et les fichiers de localisation.
