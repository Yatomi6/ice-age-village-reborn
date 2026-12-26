# D8 — Notes de version et cohérence du CHANGELOG

- **Base** : `main` (`3d81e60`), branche `agent/notes-version`.
- **Périmètre** : `CHANGELOG.md`, `docs/notes-version.md`,
  `docs/progress/notes-version.md`.
- **Résultat** :
  - `CHANGELOG.md` créé à la racine : version curatée en français, structurée
    par domaine (socle Rust et formats, moteur et client Linux, Android,
    distribution) puis limites connues. Précise la distinction avec
    `dist/CHANGELOG.md` généré par `./dev changelog`.
  - `docs/notes-version.md` créé : notes de la prochaine release (Linux +
    Android) — artefacts, contenu du client Linux, parcours Android, import des
    assets, vérifications réellement effectuées, limites.
  - Version retenue `0.2.0` (celle de `Cargo.toml`, reprise par
    `packaging/linux/package.sh`) ; mention explicite que l'APK déclare
    `versionName="1.0"` / `versionCode="1"`.
- **Décisions** :
  - Aucun tag n'existant, la release est marquée « à venir, non publiée » et
    aucune date de publication n'est annoncée.
  - Les affirmations proviennent des notes de progression intégrées (L4, H6,
    H5, P5, P6), du README, de `docs/release.md`, `docs/android.md`,
    `docs/linux.md`, `docs/joueur.md` et `docs/faq.md`. Rien n'est présenté
    comme validé sans commande exécutée dans ces sources.
  - L'écart documentaire relevé (`docs/joueur.md` et `docs/faq.md` décrivent
    encore Android comme une sonde et l'absence de release) est signalé dans
    les limites, sans être corrigé ici (hors périmètre).
- **Vérifications exécutées** :
  - `./dev changelog` : `dist/CHANGELOG.md` généré (liste des commits depuis
    la racine, aucun tag existant), cohérent avec le format attendu
    (`# <describe>` puis `- <sujet> (<sha>)`).
  - `./dev agent check` : résultat ci-dessous (build, tests Rust, Clippy,
    garde-fou d'index, contrôle des liens Markdown — les liens ajoutés dans
    `CHANGELOG.md` et `docs/notes-version.md` sont résolus par
    `tools/infra/links.py` une fois les fichiers suivis).
- **Limites** :
  - Le workflow GitHub `Release` n'a pas été déclenché depuis cette session ;
    les notes décrivent le comportement du workflow tel qu'intégré (H6).
  - Aucun test matériel Android n'est disponible (P7 attribuée).
  - `./dev audit` échoue sur `RUSTSEC-2025-0035` (`macroquad 0.4.16`), alerte
    préexistante non liée à ce lot.
- **Prochaine action** : corriger la mention Android dans `docs/joueur.md` et
  `docs/faq.md` (tâche documentaire), puis créer le tag `v0.2.0` après
  exécution du workflow `Release` en `workflow_dispatch`.
