# Progression C29 — mesures HUD sur captures

- **Tâche** : C29, worktree `agent/mesures-hud-captures`, branche
  `agent/mesures-hud-captures`, base `3b8f4a8`. FreeBuff, 27 décembre 2026.
- **Périmètre** : documentaire, sans Ghidra et sans code Rust.
- **Livrable principal** : `research/69-hud-mesures-captures.md`.
- **Sorties brutes (hors dépôt)** : `/home/yatomi/tmp/c29/`
  (`mesures-brutes.md`, `img.py`, `preview/`, `crops/`).

## Résultat

- Captures retenues : #1 (base), #5 (colonne d'actions droite ouverte),
  #3 (tiroir gauche ouvert), #2/#26 (variante popup contexte), #21
  (composite 1140×260 16 bits, anomalie signalée).
- Boîtes pixel mesurées (1168×730), avec centre, couleur dominante, méthode
  et confiance : barre haute blanche (46,0,1006,62), étoile niveau, plaque
  nom, VIP, avatar + badge sous avatar, plaques pièces/glands + boutons `+`,
  bouton menu, boutons quête/outils + badge quête, cercle plein écran
  (1088,595,53,52), panneau colonne droite + 5 entrées, panneau tiroir
  gauche + 6 tuiles, tuile de la variante popup.
- Coordonnées normalisées et report par homothétie à 938×522 et 1280×720
  (formules écrites, aucune autre constante inventée).
- Écarts avec `HudLayout::new`/`draw_hud` listés élément par élément avec
  lignes : avatar trop petit, badge sous avatar manquant, positions/taille
  des plaques et `+` décalées, plein écran carré et ~129 px trop haut,
  zoom ± et pied XP toujours dessinés mais non observés, colonne d'actions
  toujours ouverte/tassée en haut avec sprites placeholders, tiroir gauche
  absent, variante popup non gérée, ordre de dessin différent.
- Rapprochement C19 (fiches 10, 12/16, 56, 58, 82, 84/86/90/98/100,
  callbacks 6/11/52/79/91, `MainCollectButton*`) avec confiance, et points
  à trancher par C27/C28 (sprites non appariés, nombre de filtres, badge
  avatar, zoom/pied XP, projection).

## Commandes / vérifications

- Lecture images : `magick`/`identify` + Python 3 standard (script local
  `/home/yatomi/tmp/c29/img.py`, `magick ... -depth 8 rgba:-`).
- Aucune image recadrée ni copiée dans Git ; tout est dans
  `/home/yatomi/tmp/c29/`.
- Aucun fichier `.LANG` rendu recopié (noms de clés uniquement).
- `bash tools/agent.sh env ./dev agent check` : à reporter dans le commit de
  remise (résultat dans le message final).

## Limites

- Une seule résolution de référence ; bords neige/ombres marqués M/B.
- #21 n'est pas une capture 1168×730 valide (composite, 16 bits) ;
  `docs/design/inventaire-captures.md` la décrit comme 1168×730.
- Pas d'observation des états interactifs (survol/appui/focus).
- Code lu à la base `3b8f4a8` ; C27 peut modifier `ui_hud.rs`.

## Prochaine action

- C27/C28 : utiliser les boîtes et écarts pour remplacer les pourcentages
  de `HudLayout` et brancher les sprites/tiroirs ; trancher les points du
  §6 de `research/69-hud-mesures-captures.md`.
