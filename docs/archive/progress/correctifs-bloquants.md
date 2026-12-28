# R8 — Correctifs bloquants du client

Branche `agent/correctifs-bloquants`, base `cd6320932e7cf8412475bf4885136c38ee281656`.
Code et tests dans `crates/reborn-app/src/main.rs`. Seul autre fichier modifié, cette note.
Les constats V5/V8 précèdent les changements de R6 et R7.

## Résultats

1. **Mini-jeux** (`903337c`). Les entrées village et arcade sont traitées dans deux branches exclusives. En session graphique isolée, un appui sur M laisse le menu visible et le suivant revient au village. Le profil de niveau 1 ne permet pas de lancer les parties.
2. **Boutique** (`93a836a`). Le devis de la simulation prime, même à zéro. En cas de refus, la liste affiche le tarif indicatif de `21_002` et un verrou, ou uniquement un verrou sans tarif. Le détail et le refus d'achat distinguent indisponibilité et solde insuffisant. La simulation reste seule responsable du prix facturé. Source du tarif, `effective_price` (research/24, confiance élevée). La visibilité, les dates et le niveau sont contrôlés par `ShopItemExtended::is_available`. L'interprétation de `category` comme niveau minimum reste de confiance moyenne. La capture Animaux montre des prix verrouillés non nuls. Le tarif effectif du castor diffère du chiffre V5 dans le cache testé.
3. **HUD** (`6a20145`). R6 avait retiré la barre fixe de 58 px. Les marges des panneaux et de la ligne XP suivent maintenant les boîtes projetées des boutons et du badge. Les libellés s'adaptent à leur largeur. Le cadre de quête réserve la place de chaque ligne et disparaît derrière les panneaux. Contrôle visuel du village à 1280×720 et 938×522, de la boutique et du menu à 938×522. Les marges sont des choix de présentation du client, sans validation pixel à pixel.
4. **Libellés** (`b42fa73`). Les raccourcis P/O/K, l'identifiant de sélection et l'aide permanente n'étaient déjà plus visibles sur le HUD normal. Les prérequis montraient encore des noms internes. Le HUD et le détail utilisent désormais les titres localisés. Les messages de solde et de placement gardent les détails techniques dans les journaux. F2 reste disponible.
5. **Glyphes**. Aucun changement de `textures.rs`. Le test existant `textures::tests::keyed_coverage_is_applied_once_only_to_4444` couvre la transparence, la couverture partielle, la double application et les autres formats. L'atlas de police passe par `textures::prepare` au chargement. Test ciblé réussi et absence de fond magenta dans les captures.

## Vérifications

- `bash tools/agent.sh env cargo test --locked -p reborn-app` — 37 réussites. Filtres ciblés également lancés avec `cargo test -p reborn-app` sous le même profil, `shop_`, `hud_` et `keyed_coverage_is_applied_once_only_to_4444`.
- `./dev build` et `./dev smoke` réussis. Contrôle interactif sous Xvnc avec XTest, rendu logiciel, `REBORN_MODE=2`, audio coupé, sauvegarde temporaire privée et cache local en lecture seule. Captures hors Git.
- `bash tools/agent.sh env cargo test --workspace` — 214 réussites, aucun échec. Le test facultatif `original_files` est ignoré sans `REBORN_CAPTURE_DIR`.
- `./dev agent check` réussi, dont 52 tests Python. Avertissements Cargo et Clippy non bloquants, notamment sur le chargement de sauvegarde et la sélection dans le village.

Prochaine vérification après intégration, contrôler le démarrage et le retour des deux mini-jeux sur un profil isolé disposant des déblocages.
