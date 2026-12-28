# Décision — purge de l'interface inventée et reconstruction sourcée

Date : 28 décembre 2026 · Statut : appliquée · Base : `main` après `3ded253`.

## Constat

L'interface du client comportait des écrans, textes, couleurs, positions et
valeurs sans source : la base « UI Reborn », des panneaux déduits de captures,
des heuristiques (catégorie de boutique déduite du préfixe du nom, replis
anglais, marges et transitions provisoires) et des modules entiers écrits
depuis des notes incomplètes. Le tableau de bord portait plus de cent fiches
marquées « intégrées » sans recette visuelle : les tests fonctionnels ne
prouvaient pas l'identité visuelle, et une grande partie du moteur du monde
(caméra, picking, terrain, faune, chargement) n'avait jamais été décodée.

## Décision

1. **On n'invente rien.** Chaque élément visible (texte, image, position,
   couleur, constante) doit porter une source : fonction décodée, table
   `21_0xx`, clé `.LANG` ou asset de l'APK. Sans source, l'élément n'est pas
   affiché : il devient une entrée de [`UNKNOWNS.md`](../../UNKNOWNS.md).
2. **L'interface inventée est supprimée**, y compris les modules de la base UI
   Reborn et des panneaux non vérifiés. Le client ne présente plus de jeu
   fonctionnel : il affiche une coquille de diagnostic clairement hors jeu.
3. **On progresse par tranches verticales**, une seule à la fois, dans l'ordre
   du parcours joueur : démarrage → première image du village → HUD →
   interactions du monde → panneaux rencontrés ensuite. Chaque tranche est
   décodée (spec sourcée) avant d'être codée, puis comparée à l'original.
4. **Une tranche n'est terminée** que si : sources présentes, comparaison
   capture/capture avec l'original, interactions vérifiées, et essai par le
   propriétaire. Les tests automatiques restent nécessaires mais ne suffisent
   pas.
5. **Un seul chantier actif** ; parallélisme limité à la recherche/décodage.
   Les anciennes fiches `ui-*` sont archivées sous `docs/archive/`.

## Conséquences

- Modules supprimés de `reborn-app` : `ui_reborn`, `ui_hud`, `ui_quests`,
  `ui_shop`, `ui_nursery`, `ui_completion`, `ui_achievements`, `ui_unlocks`,
  `ui_levelup`, `ui_minigames`, `ui_tutorial`, `ui_vip`, `ui_online_store`,
  `ui_text`, `ui_menu`, `menu`, `scene_ui`, `textures`, `progress`, ainsi que
  l'ancien `main.rs` (8 900 lignes).
- `reborn-render` : retrait du catalogue de scènes `scenes/`, des repères HUD
  et des transitions provisoires.
- Outils supprimés : `tools/audit_ui_lang.py`, `tools/ui_capture_matrix.py`,
  `tools/ui_reborn_labels.py`, leurs tests, et `tools/infra/visual.sh`.
- Conservés : formats, import, moteur `reborn-core`, primitives de rendu,
  infrastructure (diagnostics, mods, transaction), outils d'extraction et
  d'audit des données.
- Documentation réorganisée : les archives de travail sont regroupées sous
  `docs/archive/` ; README, ROADMAP, PROGRESS, AGENTS et le tableau de bord
  sont réécrits pour la nouvelle méthode.
