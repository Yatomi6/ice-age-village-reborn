# ANI03 — remise du lot village

Base du lot `492b872a0b85ec11d08c7b52f4d99d57666f349a`, branche
`agent/ui-lot-vil03-vil04-vil05-ani02-ani03`. Modification de
`crates/reborn-app/src/main.rs` et de cette note. Références communes, recherches 32, 37 et 75.

Après succès de collect_once (clavier, bulle ou ancre), la boucle village
déclenche ResidentPlayback::start sur la piste concernée. Timeline valide la
séquence et fournit la durée. advance restitue le temps excédentaire au
repos, sample transmet index, âge et nombre de lectures à compose.

resident_actions_interrupt_ignore_unknown_and_resume_idle vérifie deux
actions synthétiques successives. Après un tick la pose 1 donne (4,0),
drapeau 1 et fin fausse. Séquence absente, hors plage ou de durée nulle
laissent cette phase intacte. Une action valide interrompt et redémarre
à zéro. Après trois ticks retour au repos, après quatre reste un tick.
Confiance élevée sur le lecteur et ces mesures.

Limite SRC07 C6. La seule séquence référencée par 21_001 est celle de la
variante. Sa relecture unique après collecte est une convention locale.
Seul le test utilise des séquences distinctes. Le coordinateur devra établir
une éventuelle table d'actions avant d'attribuer une autre séquence.

Contrôle isolé sans cache requis, `bash tools/agent.sh env cargo test --locked -p reborn-app`.
280 réussis et un ignoré. Pour le lot, ./dev build, ./dev smoke (mode 0),
python3 tools/infra/links.py et ./dev agent check réussis, avec avertissements
de compilation et Clippy. 502 tests Rust réussis, trois ignorés et 143 tests
Python réussis. tools/bench.py via bash tools/agent.sh env, profil temporaire,
cache local en lecture seule et audio désactivé, a chargé la session et
terminé 120 images en mode 2 (fenêtre demandée 1280 × 720). Pas de clic
manuel, de comparaison visuelle ni de validation Android.
