# 131 — Après le second dialogue : `0050b734` n'est pas la suite

Complète [99](99-suite-niveau2.md) §6–7. Adresses **Ghidra** du dump
`~/tmp/reborn-exports/all.txt` (`libiceage.so` ARM64 de travail, ELF =
Ghidra − 0x100000). Aucune capture, aucune valeur inventée : tout vient du dump
ou des tables du cache local.

## 1. `0050b734` est la relance « notez le jeu »

Le corps décompilé de `0050b734(UI, niveau, 0)` (1 388 octets) cite trois
chaînes : `IOS_RateGame_Rate_MSG`, `MessageCashConfirmCancel`,
`MessageCashConfirmYes`. Il construit un message par `0072ea74` puis empile un
`006f36cc` (type 0, deux boutons `LAB_00522f7c` / `LAB_00523580`, côté 1) dans
la file globale `&DAT_019ac3a8`, avec `DAT_019ab76a = 1` (drapeau lu par
`004e6668` cas 3). **Ce n'est pas une étape du tutoriel** : c'est la requête
d'avis App Store, appelée par la queue commune de `004e7784` (ELF `0x3f6a98`,
`if (UI+0x17f2 == 0) 0050b734(UI, niveau, 0)`), donc aussi bien après le second
dialogue qu'après l'ouverture d'une quête.

### Les gardes, dans l'ordre du code

| Garde | Effet |
|---|---|
| `player+0x274 < 2` et `player+0x2e4 != -1` | sortie immédiate (`return`) |
| `player+0x2e8 < 5` | sinon sortie : au plus **5 relances** par profil |
| `player+0x35b != 0` et `player+0x360 != 0` | sinon sortie ; mêmes drapeaux que `007f23f8` teste avec `Breeding1` |
| file `&DAT_019ac3a8` vide (`DAT_019ac3f8 == &DAT_019ac3a8`) | sinon sortie |
| `UI+0x12048 <= (int)réglage 0x323` | sinon sortie |
| `player+0x353 == 0` ou `00475988(player+0x208, "3.6.9a") != 0` | sinon sortie |
| `niveau == (int)0x142`, ou `niveau > 0x142` et `(niveau − 0x142) % (int)0x143 == 0` | sinon sortie |
| sinon | compteurs `+0x2e4`/`+0x2e8`, message, `DAT_019ab76a = 1` |

Réglages `21_000` lus par `0067cd78` : **0x142 = 6**, **0x143 = 1**,
**0x323 = 4**.

Conséquence pour notre parcours : `0050b734(UI, 2, 0)` avec `niveau = 2` tombe
sur `if (iVar2 != param_2) { if (param_2 <= iVar2) return; }` (`2 <= 6`) →
**aucun effet**. Le journal « `0050b734(UI, 2, 0)` attendu (U038) » n'annonçait
donc aucune étape : il n'y avait rien après le second dialogue *de ce côté*.

### Les compteurs et le bit 0 de `UI+0x8e0`

- `player+0x2e4` et `player+0x2e8` ne sont lus et écrits **que** par
  `0050b734` (recherche sur les 20 233 fiches : deux seules lignes de lecture,
  dans ce corps). `+0x2e8` compte les relances déjà émises (borne 5) ; `+0x2e4`
  est le compteur du second chemin (`param_3 != 0`), remis à 0 quand il atteint
  un multiple de `0x323 + 1`. Aucun autre lecteur : aucun effet de jeu en aval.
- `UI+0x8e0` est un **champ de bits d'actions différées** : `004b4ba0` le vide
  et exécute un traitement par bit. Bit 0 → `0048d4fc`, qui sérialise le
  profil (`IceAgePlayerVO`) après `00834e44`/`004b7418` : c'est la
  **sauvegarde du profil**, la même que réclame `00510318` (octroi d'XP).
  Les bits 2..7 mènent à `004b4ebc`, `004b5024`, `004b5114` (sauvegarde de la
  partie), `004b53b0`, `004b5494`, `004b55e0`.

## 2. Ce qui suit réellement : la quête ouverte au niveau 2

`004d1858` (appelé par les handlers de fermeture du panneau `0xb`), dans
l'ordre exact :

1. `004bcc38(UI, 0x2b)`, `004bcc38(UI, 0xb)` (pose `UI+0xabe = 0x100`),
   `004bcc38(UI, 0xc)` ;
2. **`00642de4()`, puis `006c57b8()`** ;
3. `004c9264(UI)` ;
4. `004e7784(UI, "", player+0x280)` — le second dialogue.

`006c57b8` (88 octets) est la garde de rafraîchissement des quêtes : il ne
travaille que si `*(char *)(UI+0xabe) == 0` **et** `UI+0xac0 == 0`. Or
`004bcc38(UI, 0xb, 0)` vient d'écrire l'`ushort` `0x100` : l'octet bas est
nul, la garde passe. Il appelle alors :

- **`006c9af0`** : parcourt les quêtes définies et retient celles dont les
  prérequis sont réunis ;
- `006c7e48` et `006cc798`.

Le test des prérequis est `006ca0c0`, dont le `switch` sur le mode donne :

| mode | test |
|---|---|
| 0, 3 | ignoré |
| 1 | la quête nommée doit être terminée (`FUN_006d30d4` sur `quest`) |
| 2 | `player+0x280` (niveau) `>= atoi(value)` |
| 4 | comparé à `player+0x294` |
| autre | branche par défaut `006ca168` → **refus** |

`006c9af0` passe ensuite chaque quête retenue à **`006ca48c`** : celle-ci
l'inscrit dans la liste active (`param_1 + 0x1f8`), pose `+0x50 = 1`,
`+0x52 = 0`, et fabrique le message **`Quest_NewQuest`** (`0072ea74`), donc un
tutoriel de quête (`TutorialsTutorial_Quest_*`).

### La quête de notre parcours

Dans `21_003` (1 320 quêtes), les modes utilisés sont **0, 1 et 2** seulement.
Une seule quête est débloquable à l'instant où `player+0x280` passe à 2 :

```
Breeding1   prérequis (2, "2")             tâches kind 10 et 11 sur ani_sloth
```

`Placement1` (mode 2 niveau 2 **et** mode 1 `Breeding1` terminée) reste fermée.
Vérifié sur la table livrée : aucune quête sans prérequis, et une seule dont
toutes les conditions sont satisfaites à niveau 2.

**Conclusion.** Ce qui manque après le second dialogue n'est pas un drapeau de
dialogue : c'est l'ouverture de la quête `Breeding1` (nurserie) par
`006c57b8` → `006c9af0` → `006ca48c`, et son affichage (panneau de quête
`006ce860`, tutoriel `TutorialsTutorial_Quest_*`). C'est la tranche *quêtes /
nurserie*, hors tranche 1 : le client ne peut pas peindre ce panneau sans
inventer (aucune composition `19_0xx` de panneau de quête n'est décodée ici).

## 3. Ce qui bloque la chaîne

- Aucun drapeau non armé : `UI+0xabe` (octet bas) et `UI+0xac0` sont nuls dans
  ce chemin, la garde de `006c57b8` passe.
- Le bloqueur est l'**absence d'appel de `006c57b8`** dans le client :
  `Habitat::release_exit` fermait le panneau `0xb` puis ouvrait directement le
  second dialogue. La quête n'était donc jamais inscrite.
- `UI+0x17f2` (garde du `0050b734` de la queue commune) n'a aucune écriture
  dans le dump ; il est traité comme nul, ce qui reste sans effet ici puisque
  `0050b734` sort de toute façon sur le palier 6.

## 4. Code livré

- `crates/reborn-core/src/tutorial.rs`
  - `RatePrompt` (`first_level` = réglage `0x142`, `step` = `0x143`) et
    `RatePrompt::fires(niveau)` : transcription de la branche `param_3 == 0` de
    `0050b734` ;
  - `quest_prereqs_met(QuestDef, niveau, terminées)` : `006ca0c0` modes 0/1/2,
    refus par défaut ;
  - `unlocked_quests(defs, niveau, terminées)` : `006c9af0` + `006ca48c`.
  - Tests : `rate_prompt_stays_silent_below_the_first_level`,
    `quest_gate_matches_the_native_mode_table` (formes réelles de `Breeding1`
    et `Placement1`).
- `crates/reborn-app/src/loading/hud.rs`
  - chargement de `21_003` et des réglages `0x142`/`0x143` (`21_000`) ;
  - `release_exit` : après `close_panel(0xb)`, exécute le rafraîchissement
    `006c57b8` → `006c9af0` → `006ca48c` et **journalise la quête ouverte** ;
  - `update` : journalise le verdict de `0050b734(UI, 2, 0)` au lieu d'une
    inconnue.
- `crates/reborn-app/src/loading/intro.rs` : `SecondScreen::update` rend
  `Option<bool>` (queue commune franchie) au lieu de journaliser `U038`.

## 5. Non établi (U038, à jour)

- La sémantique de `player+0x274` (garde `< 2`) et de `UI+0x12048` ;
- `player+0x353` / `player+0x208` (version `3.6.9a`) ;
- le rôle exact de `player+0x35b` et `player+0x360` (drapeaux liés à
  `Breeding1`, testés aussi par `007f23f8`) ;
- l'affichage du panneau de quête et des bulles `TutorialsTutorial_Quest_*`
  (tranche quêtes/nurserie).
