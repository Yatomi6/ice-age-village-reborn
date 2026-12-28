# SRC05-01 — Pages locales de P=12

Dans ui_menu.rs, reading::local_page(u16) sélectionne les contenus locaux. Dans main.rs, les deux entrées de menu_action partagent le même refus visible et sonore. Reading::open journalise aussi les échecs internes sans chemin ni contenu. Sons selon research/66 §8 (confiance élevée), bandeau hors ligne selon §12 (convention client). Tables 21_021/027 présentes localement. Les intitulés de conditions et cookies ne fournissent pas leurs pages. Les fiches 6, 12 et 13 restent hors ligne, sans navigateur. EXT02 devra vérifier tout nouveau corps local avant activation.

Test isolé cargo test --locked -p reborn-app, 267 réussis, un ignoré. offline_web_pages et offline_menu_actions_and_back couvrent lecture, refus, pile et verrou du fondu. Tests existants de sélection clavier et relâchement hors cible. Aucun contrôle visuel ni écoute.

Base du lot `263ff0dadc5a2fcf057d2bcac1519d55fdbaae72`, branche `agent/ui-lot-src05-suites`.
