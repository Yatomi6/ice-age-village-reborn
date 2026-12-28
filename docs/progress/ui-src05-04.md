# SRC05-04 — Notices sans route établie

research/64 §3 identifie avec confiance élevée les contenus de P=113 à 115. Cette preuve ne donne ni appelant ni condition de premier lancement. Les rapprochements avec P=98/99 et la fiche 5 de P=12 (consentement, research/66 §8) restent ouverts. Dans les tables locales FR et EN, MessageDisclaimer_Text3 est présent, notice.content.notice absent. Aucune destination ni acceptation ajoutée. C58/C68 et EXT02 devront identifier un appelant avant tout branchement.

ui_menu.rs documente les variantes de contenu sans route. Dans main.rs, Reading::open_from_reader signale une source absente par bandeau. Le changement de rubrique conserve la précédente en cas de refus. Retour sonore dans la pile. notice_content_has_no_menu_route parcourt toutes les fiches u16 et teste le doublon. missing_notice_keeps_caller_and_reports_failure exerce les deux pages synthétiques, sans les rendre accessibles en production.

Vérifications du lot en profil isolé, cargo test --locked -p reborn-app après chaque fiche (272 réussis, un ignoré au dernier passage), ./dev build, ./dev smoke, ./dev agent check (Clippy avec avertissements, 143 tests Python réussis), python3 tools/infra/links.py et ./dev guard. Cache vide rejoué avec Entrée et Échap. Les contrôles de menu et de son portent sur les entrées logiques et identifiants, sans capture ni écoute.

Base du lot `263ff0dadc5a2fcf057d2bcac1519d55fdbaae72`, branche `agent/ui-lot-src05-suites`.
