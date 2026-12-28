# C65 — Accès local à la communauté

Base du lot bfd1312d1a482e28cff939a360fc57ab8e0bae65, branche agent/ui-lot-prerequis-c.
Périmètre dans crates/reborn-app/src, scene_ui.rs et câblage main.rs si nécessaire.
Village → U (raccourci local choisi, sans attribution historique) → carte indisponible → Échap ou croix. P18 et P57 sans service. Le raccourci des succès reste intact.

| État et action | Attendu et observation | Verdict et preuve |
| --- | --- | --- |
| Liste vide ou voisin indisponible | Aucune ouverture | Vérifié, community_visits_are_read_only_and_disconnect_returns_home |
| Profil factice | Nom emprunté en lecture seule | Vérifié, même test |
| Déconnexion ou retour | Retour au village | Vérifié sur le modèle, même test |

La visite simulée ne rend pas un village distant. Invitations, cadeaux et classements indisponibles. Prévoir CommunityService::neighbors() -> Result<Vec<NeighborSnapshot>, Offline> à l’appel de Community::update. Tester ensuite affichage de la liste et déconnexion sans écriture.

Source et confiance élevée pour les assertions locales sur données synthétiques.
Identité visuelle, périphérique tactile et comportement original non vérifiés.
Suite réussie avec `bash tools/agent.sh env cargo test --locked -p reborn-app`.
