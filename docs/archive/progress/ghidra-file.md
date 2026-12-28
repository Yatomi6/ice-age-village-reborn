# Remise — audit des dossiers UI du 28 décembre 2026

Base `e4bd6c2a55e3462c01c44aa3d20432cee1b05287`, branche `agent/ghidra-file`. Audit de provenance et de couverture documentaire, sans modification du jeu, du cache ou des bases d’analyse originales.

- [Bilan des 16 projets et de la carte des 116 identifiants](../../../research/75-audit-dossiers-ui.md). Comparaison des empreintes locales et des notes, classement des références C21, C72, C73 et C74.
- [SRC04](ui-src04.md) livre le classement des questions du HUD. Certains détails restent inconnus. La reconstruction exhaustive de l’interface et la validation de toutes les ressources ne sont pas acquises.
- Le [tableau](board.md), les 108 fiches, leur index, les consignes et les prompts séparent la revue livrée des onze vagues suivantes. Les P0 débloquent en priorité les problèmes de routes, de géométrie, de rendu et de contenu. Les vérifications de services optionnels interviennent plus tard. Les réservations antérieures sont conservées.
- Contrôles de coordination — concordance des liens et des priorités, unicité des identifiants, dépendances et ordre des vagues, dix attributions C conservées. Les journaux d’analyse restent hors Git.

Première vérification lors de la reprise — confronter les routes réellement appelées dans le client à leurs sources documentaires avec SRC01 et SRC06. Les agents peuvent traiter les tests du client sans Ghidra. Les comportements externes indéterminés restent explicitement à part.
