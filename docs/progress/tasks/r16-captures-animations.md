# R16 — Captures de référence des animations et dialogues (Waydroid)

- **Identifiant** : R16 (worktree `agent/captures-animations`)
- **Objectif** : utiliser le harnais `tools/orig_capture.py` (R15) pour capter,
  dans la session Waydroid autorisée, les comportements dynamiques que les 28
  captures fixes ne montrent pas, et documenter ce qui déclenche quoi pour
  C14 (quêtes/dialogues), C15 (tutoriel) et C16 (animations de déblocage) :
  - dialogue de quête à étapes (ouverture, compteur `1 / 2`, `Go There!`,
    `Skip`, fermeture), popup de quête ;
  - tuto de mini-jeu (Kung Fu Scrat `Minigame_KungFuScrat_Tuto_*` ; Sid's
    Egg Rescue `TutorialsUP13_SidDiving_Popup1..6`) s'il est atteignable ;
  - Dino World : écran d'entrée/confirmation, dialogues de Buck, et
    l'animation de Buck qui casse la glace si elle est rejouable ; sinon dire
    comment l'atteindre (état, niveau, action) ;
  - bateau pirate : état, animation de mise en place/son s'il est rejouable ;
  - nurserie (états nid vide → œuf → bébé prêt) et menu mini-jeux ;
  - pour chaque séquence : captures PNG + vidéo (via `record`), horodatage,
    écran d'origine, déclencheur observé, sons entendus si vérifiables,
    limites ; provenance et confiance.
- **Sorties** : hors dépôt uniquement, dans `~/iav-validation/orig/` ;
  document de synthèse `research/59-captures-animations.md` et note
  `docs/progress/captures-animations.md` (aucune image/vidéo/son dans Git).
- **Priorité** : P2 (non bloquante ; prépare C14/C15/C16 sans `main.rs`).
- **Dépendances** : R15 intégrée (`tools/orig_capture.py`).
- **Fichiers autorisés** : `research/59-captures-animations.md`,
  `docs/progress/captures-animations.md` (et si bug réel du harnais :
  `tools/orig_capture.py` + son test, en le signalant dans la note).
- **Fichiers interdits** : code Rust, `crates/`, `Cargo.*`, `AGENTS.md`,
  `PROGRESS.md`, `docs/progress/board.md`, `.github/`, `tools/check.sh`,
  assets, sauvegardes, secrets, captures propriétaires dans le dépôt.
- **Critère de fin** : séquences capturées hors dépôt + synthèse documentée ;
  bureau et fenêtre restaurés ; `./dev agent check` vert ; `./dev agent
  finish` et SHA complet.
