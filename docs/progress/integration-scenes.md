# R9 — Scènes du client

Branche `agent/integration-scenes`, base `cc6a7cce49da2f2a5d0f1b0f9a42bdc565f728b7`.

## Pilote

Dans `crates/reborn-app/src/{main,scene_ui}.rs`, chargement et titre utilisent
les actions R5 au clic et au clavier. Le titre conserve le rendu R7 et son
repli sans police. La zone plein écran suit l'invitation à toucher l'écran
(fiche V4 01, choix client). Test isolé réussi avec
`bash tools/agent.sh env cargo test --locked -p reborn-app scene_ui`.

## Client

- `scene_ui.rs` compile les boutons avec R5, conserve le focus du village
  avec `Navigation` et projette le dessin et les clics dans le même repère.
  `main.rs` branche les commandes sur les traitements R6, les sons d'interface
  existants et le fondu `Transition::PANEL`. Le menu remplace le panneau
  courant, Retour revient au village. Le titre et le HUD utilisent la peau R7.
- Menu en haut à gauche ou H. B ouvre le statut, V les avantages VIP, E les
  événements. F6 et Maj+F6 déplacent le focus, Entrée active, Échap revient.
  Tab conserve la visionneuse. Les flèches et les raccourcis R6 restent actifs.
  Les listes de succès et d'avantages défilent. Les onglets de boutique,
  lignes de boutique, quêtes, collections et cases de nurserie se sélectionnent
  au clic après ouverture. L'achat exige une confirmation distincte.
- HUD mesuré selon research/30 §5 et research/46, confiance moyenne.
  Le menu, les boutons, les libellés de repli et leur placement sont des
  choix du client. Les avantages viennent de 21_023, les thèmes de 21_014
  (research/31 §3.1, structure décodée, confiance élevée). Aucun calendrier
  ni niveau VIP du joueur déduit. Aucune valeur de simulation modifiée.
- Sans textures, le diagnostic propose une nouvelle lecture du cache ou
  Échap. Sans police, le titre et les commandes ont un repli système.
  Le village jouable dépend toujours d'un monde et d'une session valides.
