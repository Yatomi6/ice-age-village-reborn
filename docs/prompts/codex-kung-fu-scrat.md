# Prompt Codex — Kung Fu Scrat : monnaie de jetons, interfaces et mini-jeu

Travaille en français. Lis `AGENTS.md`, `research/28-mini-jeux-dino.md` §2 (Kung
Fu Scrat : déclenchement, machine à états `006a3608`, barème, réglages),
`research/279-quetes-pnj.md` (les quêtes `KungFuScrat1..7` existent) et
`UNKNOWNS.md` **U084** (troisième solde du porte-monnaie).

Dump des fonctions décompilées (hors dépôt) : `~/tmp/reborn-exports/all.txt`
(`python3 tools/cases.py --addr 0x6a3608 --show --lines 60`,
`python3 tools/resumes.py --query kungfu`). Binaire :
`~/apks/iav_work/lib/arm64-v8a/libiceage.so` (adresse Ghidra = ELF + `0x100000`).
Cache privé : `/var/tmp/reborn-p55.qVWSpREh` (tables `21_000` à `21_018`).

## La demande

> « Implémente Kung Fu Scrat : le bâtiment existe déjà mais il faut mettre en
> place la monnaie des jetons, les interfaces, le jeu en lui-même, etc. »

## Ce que la source dit déjà (à confirmer et compléter)

- **Bâtiment** `spe_kungfuscrat` (`ElementName_Spe_KungFuScrat` = « Kung Fu
  Scrat »), dans la boutique ; il se **récolte** et donne des **jetons**
  (`Minigame_KungFuScrat_Tuto_TokenHelp` : « Tokens are used exclusively to
  play mini-games… you get tokens by collecting the mini-game buildings »).
- **Entrée** : bouton `MessageContextButtonMinigameKungFuScrat` (« Play game! »)
  → `004deee0` ouvre la session UI `KungFuScratMinigame` (`007b494c`).
  Fermeture : `0049cf14` (état UI `0x30`), `0049cff8` (état `0x34`).
- **Écran d'accueil** : `Minigame_KungFuScrat_Tuto_*` (règles, boutons `Play`,
  `Practice`, `Play for %d \[29]` = **glands**, `Play for %d \[119]` =
  **jetons**) ; `Practice` ne donne rien (`Minigame_KungFuScrat_Reward_Practice`
  = « No rewards! »). Aide : « un jeton gratuit par jeu et par jour ».
- **HUD du jeu** : `KungFuScrat_HUD_Score`, `_Time`, `_Hit`, `_Miss`, `_Combo`,
  `_Bonus`, `_Bonus_2`.
- **Écrans de fin** : `KungFuScrat_Lose_*` (`Rertry`, `Later`),
  `KungFuScrat_Jackpot_*` (`Title`, `Content`, `Button_Continue`,
  `Button_Share`), `KungFuScrat_HighScoreText`, `KungFuScrat_Continue`,
  `KungFuScrat_Leaderboard`, `KungFuScrat_FriendLeaderboard`.
- **Machine à états** `006a3608` : état `+0xa70` — 1 démarrage, 2 vagues
  (apparitions de piranhas, collisions, score et combo), 3/4 fin de partie,
  6/7 nettoyage, 8 séquence bonus (6000 ms, `+0xb3c`). Apparitions
  `006a2104` / `006a25d0` (4 coins, 3–4 variantes de poissons, probabilité,
  timeline, boost, échelle, vitesses, dérive). Barème `006a1f38` (palier
  `+0xa90` : réglages `0x77+3L`, `0x78+3L`, `0x79+3L`, bonus `0x2be`/`0x2bf`,
  `0x2e1`/`0x2c1`). Durée du chronomètre : réglage `0x2d1`, ré-armé par `0x2e4`.
- Quêtes : `KungFuScrat1..7`, `KungFuScore1`, `KungFuCollect1`.

## Ce qu'il faut faire

### 1. La monnaie de jetons

- Trouver **où** vit le solde de jetons (3ᵉ emplacement du porte-monnaie ?
  `U084`), comment il est **affiché** (icône `119`, barre du haut, panneaux),
  **crédité** (récolte du bâtiment `spe_kungfuscrat`, jeton gratuit quotidien)
  et **débité** (partie payée en jetons). Lire/écrire dans le profil si la
  sauvegarde le porte.

### 2. Les interfaces

- **Bouton d'entrée** sur la fiche du bâtiment (P6) : `MessageContextButtonMinigameKungFuScrat`.
- **Écran d'accueil** (règles, prix, `Play` / `Practice` / `Play for …`) —
  table et fiches à décoder.
- **HUD** de la partie (score, temps, combo, bonus).
- **Écrans de fin** (perdu / jackpot / record) et fermeture de la session.

### 3. Le jeu lui-même

- Implémenter la **machine à états** `006a3608` : départ, vagues de piranhas
  (positions, variantes, vitesses, probabilités), **coups** (le joueur tape les
  piranhas : détection, score, combo), chronomètre, séquence bonus, fin,
  calcul du **score** par le barème `006a1f38` (paliers `+0xa90`), **récompense**
  (pièces / glands / gros lot), record.
- Les **réglages** (durée, probabilités, vitesses, barème) viennent de la table
  `21_000` (ids `0x2c3`, `0x2c4`, `0x2c7`, `0x2c8`, `0x2cb`, `0x77..`, `0x2be`,
  `0x2bf`, `0x2d1`, `0x2e4`, `0x2e1`, `0x2c1`…) : **aucune valeur en dur**, et
  si un id manque dans le cache, le noter dans `UNKNOWNS.md`.
- `Practice` : jouable, **aucun gain**. La vidéo publicitaire (`Ad_Minigame_*`)
  n'est pas à implémenter (pas de pub dans le client) → `UNKNOWNS.md`.

## Ce qu'il faut livrer

1. Une **note** (`research/` numéro libre) : solde et flux des jetons, écrans
   (tables, fiches, clés), machine à états, barème, réglages — adresses à
   l'appui.
2. L'**implémentation** : jetons, bouton d'entrée, écran d'accueil, partie
   jouable, HUD, écrans de fin, récompenses, record, retour au village.
3. Des **tests déterministes** : crédit/débit des jetons (récolte, jeton
   quotidien, partie payée), apparition et barème (score → récompense), partie
   gagnée/perdue, `Practice` sans gain, record conservé, fermeture propre.
4. Des **captures** : écran d'accueil, une partie en cours, un écran de fin.

## Capturer ton écran

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
REBORN_P55_LANG=1 REBORN_DEBUG_MENU=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

Voir `docs/progress/captures-ecran.md`.

## Règles

- **Aucune valeur inventée** : provenance pour chaque constante (adresse, table,
  clé `.LANG`, asset) ; sinon `UNKNOWNS.md`. Ce qui n'est pas décodé n'est pas
  présenté comme le jeu.
- Ne casse rien des lots validés (tutoriel et son saut, HUD, P19, menu,
  inventaire, déplacement, renommage, bébé/ami, éclosion, rachat sans doublon,
  œuf unique, extensions, bonus de décoration bleu, cinématiques, quêtes).
- Captures **hors dépôt**. `cargo test --locked -p reborn-app` en cours de
  route, `./dev check` une fois à la fin, commits par responsabilité,
  **ne pousse pas**.
- Livrable final : SHA complet, résultat de `./dev check`,
  `git log --oneline main..HEAD`, les `UNKNOWNS` ajoutées, la commande de
  lancement recopiée.
