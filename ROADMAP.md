# Feuille de route — Ice Age Village: Reborn

## Phase 1 — Recherche et rétro-ingénierie (en cours)
- [x] Inventaire de l'APK (package, version, libs, assets) — `tools/apk_inventory.py`
- [x] Classification des chunks d'assets — `tools/scan_assets.py`
- [x] Décodeur et extracteur AuroraX (LZMA) — `tools/aurora_extract.py`
- [x] Documentation des formats (AuroraX, ZIP audio, ETC1+alpha, LANG, XOR32)
- [x] Sources publiques et travaux communautaires (wiki, ZenHAX, TCRF…)
- [ ] Réassemblage des chunks découpés (`.split_000x`)
- [ ] Décodage des textures ETC1+alpha vers PNG
- [ ] Décryptage XOR32 des paramètres et sauvegardes
- [ ] Extraction des tables originales (animaux, habitats, missions, niveaux)
- [ ] Décodage de `iav_data.amz` (carte)

## Phase 2 — Reconstruction du jeu (v0.1 démarrée)
- [x] Carte, caméra, zoom, placement d'habitats
- [x] Animaux, habitats, économie, élevage, quêtes, niveaux
- [x] Sauvegarde locale + fonctionnement hors ligne
- [ ] Reproduction fidèle : 4×4 habitats, familles mâle/femelle/bébé, nurserie
- [ ] Boutique complète (pièces, glands, cœurs), inventaire, déplacement d'objets
- [ ] Décorations et bâtiments « fun » avec collecte
- [ ] Mini-jeux (Kung Fu Scrat, Sid's Egg Rescue)
- [ ] Collections, succès, bonus quotidiens
- [ ] Dino World et missions associées
- [ ] Événements saisonniers
- [ ] Animations et sons (assets libres/recréés)
- [ ] Multilinguisme FR/EN

## Phase 3 — Architecture extensible
- [x] Contenu JSON externe chargé dynamiquement
- [x] Validation du contenu (`tools/validate_content.mjs`, tests)
- [x] Versionnement des sauvegardes + migrations automatiques
- [x] Identifiants uniques par élément
- [ ] Chargeur de mods complet (manifestes, packs externes, rechargement)
- [ ] Outils d'édition de contenu et documentation contributeurs

## Phase 4 — Extensions de contenu
- [ ] Nouveaux animaux, bâtiments, décorations, quêtes, niveaux, biomes
- [ ] Nouveaux mini-jeux et mécaniques
- [ ] Progression au-delà du niveau maximal original
- [ ] Extensions du village et améliorations graphiques/ergonomiques

## Phase 5 — Fonctionnalités en ligne (serveur/)
- [ ] Comptes joueurs, sauvegardes synchronisées
- [ ] Amis, visites de villages, cadeaux, échanges
- [ ] Classements et événements communautaires
- [ ] Mises à jour de contenu à distance
- [ ] Le jeu reste entièrement jouable hors ligne pour les fonctions principales
- [ ] Aucun service payant sans autorisation explicite
