# R16 — Captures de référence des animations et dialogues

- **Date / branche** : 2026-12-27, `agent/captures-animations`.
- **Périmètre** : captures locales, synthèse R16 et correctif limité du harnais
  `orig_capture.py` avec test associé ; aucun média propriétaire dans Git.
- **Sorties locales** : `~/iav-validation/orig/r16-20261227/` ; synthèse :
  `research/59-captures-animations.md`.
- **Constat** : l’application annonçait la classe Waydroid spécifique du jeu,
  différente de la classe générique attendue par R15. Le harnais la reconnaît
  désormais et compare la fenêtre active à la classe de la cible. Tests de
  détection, de focus et de non-régression ajoutés.
- **Captures obtenues** : pages d’une introduction narrative, transition au
  village enneigé et invite tutorielle initiale, avec trois vidéos muettes et
  captures PNG. Il ne s’agit pas du dialogue de quête à compteur demandé.
- **Limite / prochaine action** : une fois l’invite tutorielle affichée,
  les taps ADB (tactile et souris), une validation clavier et les boutons de
  navigation tentés n’ont pas produit de transition. L’arbre d’accessibilité
  n’expose que la surface du jeu. Quête, tutoriels de mini-jeux, Dino World,
  bateau pirate, nurserie et menu mini-jeux restent non capturés ; les
  conditions de reprise et leur provenance sont notées dans la synthèse.
  Les sons sont **à confirmer** (pas de piste audio dans les vidéos).
- **Bureau** : l’état initial constaté était le bureau 2, curseur `(726, 759)`;
  la fenêtre du jeu est sur le bureau 6. Les captures ADB ultérieures n’ont
  pas changé le bureau.
- **Tests** : `bash tools/agent.sh env python3 -m unittest
  tools/test_infra_orig_capture.py` — 11 tests réussis ;
  `bash tools/agent.sh env ./dev agent check` — réussi, 88 tests. Le contrôle
  affiche aussi des avertissements non bloquants du workspace/Clippy hors
  périmètre, sans échec.
- **Base** : `2bf43bdbb0e6cc89ccaf4756b77f41c907937d83`.
- **Remise** : `./dev agent finish` réussi ; branche prête pour revue et
  intégration locale par l’orchestrateur après revue du SHA.
