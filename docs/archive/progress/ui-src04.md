# SRC04 — Bilan des sources du HUD

Revue documentaire du 28 décembre 2026, base `e4bd6c2`. [Provenance des projets](../../../research/75-audit-dossiers-ui.md), [C19](../../../research/63-hud-code.md), [C27 §9, §10 et §12](../../../research/68-hud-1to1.md), [état du client](ui-correctifs.md).

| Question | Ce que l’on peut conclure | Confiance et conséquence |
|---|---|---|
| Portrait, cercle et badge | Le client utilise une silhouette de remplacement. L’association des ressources 200 à 202 et la valeur du badge restent incertaines. | Faible pour le portrait et le badge. HUD02 et HUD03 conservent explicitement les états inconnus. |
| Tiroirs et bandeau | Les correspondances 500, 501 et 903 sont ouvertes. Le raccourci de quête est une adaptation locale. | Faible sur les images et le rôle de la fiche 92. HUD08 et HUD09 peuvent tester les destinations existantes. |
| Ancrages | Les conventions de résolution sont documentées pour certains formats. Le centrage et les marges en fenêtre étroite relèvent du client. | Partielle. HUD01 et GEO01 vérifient les invariants de projection séparément. |
| Nom et XP | Les états du fondu sont documentés. Le pas, la durée et les événements qui le déclenchent restent incertains. | Partielle. HUD07 teste les transitions avec un temps injecté sans figer une durée supposée. |
| Commandes de diagnostic | La note 68 ne rattache pas ces commandes au panneau principal. Le client les regroupe sous F2. | Élevée sur le comportement Rust. L’absence de lien documenté ne prouve pas leur absence générale. |

Le classement demandé par SRC04 est livré. La validation des hypothèses reste ouverte. Aucun code ni fichier propriétaire joint. Les décisions ultérieures doivent citer un élément vérifiable ou indiquer « inconnu ».
