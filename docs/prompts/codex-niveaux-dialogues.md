# Prompt Codex — structure générale : montées de niveau et dialogues

Travaille en français. Lis `AGENTS.md`, `docs/progress/problemes-codex.md`
(sections résolues : barre du HUD, croix, fond de boutique, renommage),
`PROGRESS.md` (31 décembre) et `research/79-hud-habitat.md`.

## L'objectif (celui du propriétaire)

Le jeu va aujourd'hui **jusqu'à la fin du tutoriel**. Le propriétaire veut que la
suite — **les montées de niveau et les dialogues qui les suivent** — soit
implémentée, mais surtout que cela **ne se fasse plus écran par écran** :

> « Comprendre la structure du code du jeu original pour l'implémenter dans notre
> projet, afin qu'on n'ait pas à tout faire pas à pas. »

Autrement dit : construire dans notre client le **squelette générique** du
système de panneaux et de dialogues de l'original, puis brancher dessus la
montée de niveau et sa suite — pour que les écrans suivants ne coûtent plus un
lot chacun.

## Ce qu'il faut comprendre et reproduire (sources Ghidra)

Dump : `~/tmp/reborn-exports/all.txt` (`python3 tools/cases.py --addr 0x… --show
--lines N`, `python3 tools/resumes.py --query …`). Binaire :
`~/apks/iav_work/lib/arm64-v8a/libiceage.so` (adresse Ghidra = ELF + `0x100000`).

1. **La pile de panneaux** `UI+0x240` :
   - ouverture `00497640(UI, panneau, …)`, fermeture `004bcc38`,
   - parcours de la pile et peinture `005f68d0` → `0055e500(UI, panneau)`,
   - mise à jour `00553e64` → `005540c4` (animations de fiches),
   - transitions `0049d4c8` (mode `UI+0x8f4`, durée, courbe — voir `research/102`
     si la note n'existe plus, relis les adresses).
2. **Les tables de panneaux `19_xxx`** : une fiche par ligne, avec son type
   (1 image, 2/7 texte, 4 …, cf. `docs/progress/relais-hud-barre-superieure*.md`
   et `research/176`, `192`), ses mots (`parent`, visibilité, animation,
   `word[26]`/`word[28]` = ancrage et échelle), et le lecteur de type
   (`0055e500` : `0054313c` pour une image, `0055e820` pour un texte).
3. **Les dialogues** : le widget **P55** (`19_055`) porte **toutes** les files
   (première ouverture, second dialogue `004e7784` cas 2, réplique de quête
   `006c89b0`), la file de quêtes et son déroulé.
4. **La progression** : gain d'XP `00526f88` (barème `21_000`, paliers
   `21_011`), ouverture du panneau `0xb` (`00497640`), sortie CONTINUE
   `004d1858` → `004e7784` (le dialogue qui suit), puis la suite.

## Ce qu'il faut livrer

1. **Une note d'architecture** (`research/` numéro libre, p. ex. `254-structure-panneaux.md`) :
   la pile de panneaux, les tables `19_xxx`, les lecteurs de fiches, les
   transitions, le moteur de dialogue — avec les adresses et les champs.
   **C'est le livrable clé** : c'est ce qui permettra de brancher les écrans
   suivants sans les redécoder un par un.
2. **Le squelette générique dans le client** : une pile de panneaux pilotée par
   les tables (ouvrir/fermer un panneau par identifiant, peindre ses fiches
   selon leur type, gérer l'ancrage/échelle/l'échelle de texte, la transition),
   et un moteur de dialogue par file — réutilisant ce qui existe déjà
   (`hud.rs`, `quest.rs`, `intro.rs`, `level_up.rs`, `companion.rs`), sans
   réécrire ni casser ce qui est validé.
3. **Brancher dessus** : la **montée de niveau** (gain d'XP, panneau `0xb`,
   CONTINUE) et **les dialogues qui suivent** (`004e7784`), puis le prochain
   panneau de la séquence si la source le donne.
4. **Tests déterministes** par mécanisme (ouverture/fermeture de panneau,
   lecture d'une fiche selon son type, file de dialogue) et vérification par
   **capture** (écran virtuel Xvnc ou `REBORN_TEST_CAPTURE`).

## Règles

- **Aucune valeur inventée** : chaque constante avec sa provenance (adresse,
   table, clé `.LANG`, asset) ; sinon `UNKNOWNS.md`.
- Ne casse rien de validé : démarrage (Gameloft → studios → chargement → P55),
   HUD et sa barre, P19 et son fond, croix de fermeture, réplique de Sid, P24/P8,
   guidage, P6/P30, adoption, éclosion, renommage du village.
- Lancement : `REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
   (+ `REBORN_SAVE_ON=1` pour la sauvegarde) — **aucune autre variable**.
- Captures **hors dépôt**, jamais affichées chez le propriétaire :
  ```bash
  eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
  REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
  sleep 10
  import -window root /tmp/shot.png
  bash tools/infra/ecran-virtuel.sh stop
  ```
  (ou rendu hors écran : test ignoré + `REBORN_TEST_CAPTURE`, voir
  `docs/progress/captures-ecran.md`).
- `cargo test --locked -p reborn-app` en cours de route, **`./dev check`** une
  seule fois à la fin, commits par responsabilité, **ne pousse pas**.
- Livrable final : SHA complet, résultat de `./dev check`,
  `git log --oneline main..HEAD`, les `UNKNOWNS` ajoutées, et la commande de
  lancement recopiée en clair.
