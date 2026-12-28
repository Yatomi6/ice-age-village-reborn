# VIL04 — remise du lot village

Base du lot `492b872a0b85ec11d08c7b52f4d99d57666f349a`, branche
`agent/ui-lot-vil03-vil04-vil05-ani02-ani03`. Modification de
`crates/reborn-render/src/lib.rs` et de cette note. Références communes, recherches 32, 37 et 75.

La boucle village fournit à compose un pivot projeté et une échelle.
Pose::placement applique le décalage AFrame, puis Painter::frame place le
module. ground_contact_tracks_pose_offset_once_at_each_zoom mesure le milieu
bas du rectangle synthétique. Pour les deux orientations et les zooms 0,5,
1 et 2, les deux premières poses donnent (32,30), puis la troisième ajoute
(±2,-1) multiplié par le zoom. Les 18 assertions confirment les attentes.

Confiance élevée sur cette géométrie, aucun correctif de production requis.
Le point anatomique des ressources et le choix d'orientation en jeu restent
à vérifier par le responsable des trajectoires (recherches 26 et 32).
Aucun branchement requis dans main.rs.

Contrôle isolé sans cache requis, `bash tools/agent.sh env cargo test --locked -p reborn-render`.
31 réussis.
