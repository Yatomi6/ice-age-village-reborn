# Q2 — Intégration app : économie E1, interface I1, quêtes Q1

Branche : `agent/app-economie`. Base : `9c1705d`. Date : 26 décembre 2026.

## Résultat

- `crates/reborn-app/src/main.rs` (seul fichier de code modifié) :
  - **E1 — prix** : chargement de la table canonique `21_002` via
    `tables::parse_shop_entries` et utilisation de `ShopEntry::effective_price()`
    (`price2` si non nul, sinon `price`, `research/24` §1.1 et §3.1) pour la
    liste de la boutique, l'affichage du panneau et de la barre HUD, la
    sélection, le prix affiché dans l'infobulle, l'achat (contrôle de solde et
    régularisation de la différence avec le prix de l'ancien parseur utilisé
    par `reborn-core`) et le remboursement à la revente. Repli sur
    `Catalog::price` si la table est absente.
  - **E1 — progression / multiplicateurs** : chargement de `21_029`
    (`parse_level_progress`, 25 entrées) et de `21_015` (`parse_frenzy_config`),
    journalisés au démarrage (`shop table 21_002`, `level progress table
    21_029`, `frenzy config 21_015`, entrée `21_029` du niveau courant). La
    sémantique de `21_029` (colonne `amount`, ressource `903`) et des
    multiplicateurs `21_015` reste non confirmée en jeu (confiance basse) :
    ces tables sont donc lues et exposées, mais pas encore appliquées au
    gameplay. Les seuils d'XP de niveau restent chargés depuis `21_011` via
    `progress::load_levels`.
  - **Q1 — récompenses de quêtes** : les trois copies du bloc de complétion
    (collecte par `C`, clic sur un objet prêt, placement d'un élément) sont
    factorisées dans `grant_quest_reward(game, def, audio)` :
    `reward_coins()` (`reward_a`), `reward_xp()` (`reward_c`) et désormais
    `reward_currency()` (`reward_b`, portefeuille index 1, ajouté à
    `game.acorns`, confiance moyenne sur la correspondance).
  - **I1 — indices d'écrans et libellés** : constantes `MAIN_MENU_PANELS`
    (`0x0c`/`0x12`, `FUN_004bcc38`, `research/30` §3.1, confiance haute sur
    les IDs / moyenne sur le rôle) journalisées à la sortie du menu titre ;
    helper `label(lang, key, fallback)` ; remplacement des libellés codés en
    dur par les clés `.LANG` de `research/30` §4 :
    `SNS_Game_Title` (titre), `MainContinue` (invite du menu titre),
    `MessageHUD_Quest` (bouton OBJECTIFS et titre de la quête active),
    `MessageHUD_Tools_Shop` (bouton BOUTIQUE et panneau boutique),
    `MessageCollection_Title` (panneau collections),
    `MainHelp_Resources_Coins_Title` / `MainHelp_Resources_Cash_Title`
    (pastilles pièces/glands et barre HUD). Repli anglais si clé ou cache
    absent. Les libellés de diagnostic sans clé d'origine (`SUCCES  [K]`,
    `Selection:`, `Clic:`, `Boutique [P]`, etc.) restent inchangés et sont
    signalés comme limites.
- `research/30-interface-1to1.md` : notes d'intégration app ajoutées (§10,
  sans modifier le contenu existant).
- Aucun asset, sauvegarde ni fichier interdit touché.

## Provenance et confiance des valeurs

- Prix effectif `21_002` : `research/24` §1.1/§3.1, extraction Ghidra
  (`FUN_006681ac`/`FUN_006ae35c`) + table réelle, confiance haute.
- Récompenses de quête `21_003` (`reward_a`/`b`/`c`) : `research/23`,
  Ghidra `FUN_006cb96c`/`FUN_0087108c`, confiance haute ; correspondance
  `reward_b` → `acorns` (index 1), confiance moyenne.
- Clés `.LANG` : `research/30` §4, fichiers `22.pak_000/001.bin` réels du
  cache local (lecture seule), confiance élevée sur l'existence des clés et
  les valeurs FR/EN.
- IDs de panneaux `0x0c`/`0x12` : `research/30` §3.1, décompilation
  `FUN_004bcc38`, confiance élevée.
- `21_029`/`21_015` : schéma haute, sémantique basse (`research/24`
  §1.5–1.6).

## Commandes exécutées

```bash
bash tools/agent.sh env cargo test --workspace   # 0 échec
bash tools/agent.sh env cargo build --workspace --locked
bash tools/agent.sh env env REBORN_MODE=2 REBORN_BENCH_FRAMES=30 ./target/debug/reborn-app "$HOME/iav-cache"
./dev agent check                                # build, tests, clippy, tests infra
```

Lancement réel avec le cache local (profil isolé `agent/app-economie`) : le
client démarre en mode village et journalise `shop table 21_002: 621
effective prices`, `level progress table 21_029: 25 entries`, `frenzy config
21_015: 3 pairs, 3 brackets`, `lang entries: 13784`, `quest log: 1320 quests,
1518 tasks`. Capture d'écran locale : tentative `grim` sans sortie dans cette
session Wayland (aucun fichier produit), à refaire par l'utilisateur.

Lecture seule du cache local (`~/iav-cache/lang/22.pak_001.bin`) par script
Python pour vérifier les clés et valeurs utilisées ; rien n'a été copié dans
le dépôt.

## Tests

- `cargo test --workspace` : OK (dont `reborn-formats` 45 tests, `reborn-core`
  tests simulation/quetes, tests `reborn-app`).
- `./dev agent check` : OK.

## Limites

- Le lancement réel journalise bien les tables chargées (voir ci-dessus),
  mais aucun rendu écran n'a pu être capturé (`grim` muet dans cette session) :
  à contrôler visuellement au prochain lancement `./dev` : libellés FR
  (`OBJECTIFS`, `BOUTIQUE`, `COLLECTIONS`, `Pièces`, `Glands`, invite
  `CONTINUER`), prix effectif des 5 entrées où `price2 != price` (ex.
  `ani_dlc15elk`), absence de régression d'achat/revente.
- `reborn-core::Catalog` utilise encore l'ancien parseur `prices.rs` (décalé
  d'un `u32`, hors périmètre Q2) ; l'app compense pour l'affichage, l'achat et
  la revente, mais une correction de `Catalog`/`prices.rs` reste souhaitable
  (tâche ultérieure).
- `21_029` et `21_015` sont chargés mais pas appliqués (sémantique non
  confirmée en jeu).
- Le libellé d'en-tête du panneau succès n'a pas de clé `.LANG` identifiée
  (`SUCCES  [K]` conservé) ; les libellés de diagnostic internes restent en
  français codé en dur.
- Les autres identifiants de panneaux de la pile retour (`6`, `0x6d`, `7`,
  `0x2f`, `0x67`, `0x55`, `0x56`, `0x59`) ne sont pas encore utilisés : leur
  correspondance ID ↔ écran n'est pas établie (`research/30` §9).
- `reward_b` appliqué à `game.acorns` par hypothèse index portefeuille 1.

## Prochaine action

Corriger `prices.rs`/`Catalog` (hors périmètre Q2), puis brancher la pile de
panneaux et les libellés restants quand les IDs d'écrans seront associés.
