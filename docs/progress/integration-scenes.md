# R9 — Scènes du client

Branche `agent/integration-scenes`, base `cc6a7cce49da2f2a5d0f1b0f9a42bdc565f728b7`.

## Pilote

Dans `crates/reborn-app/src/{main,scene_ui}.rs`, chargement et titre utilisent
les actions R5 au clic et au clavier. Le titre conserve le rendu R7 et son
repli sans police. La zone plein écran suit l'invitation à toucher l'écran
(fiche V4 01, choix client). Test isolé réussi avec
`bash tools/agent.sh env cargo test --locked -p reborn-app scene_ui`.
