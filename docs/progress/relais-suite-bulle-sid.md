# Relais `suite-bulle-sid` — caméra sur Sid, arrêt, bulle de texte, clic

Branche `agent/suite-bulle-sid`. Preuves :
[144-suite-bulle-sid.md](../../research/144-suite-bulle-sid.md).

## Résultat

Quatre réponses sourcées, trois livrées en code, la quatrième décodée mais pas
peinte.

| Point du propriétaire | Source | État |
|---|---|---|
| 1. la caméra va sur Sid | `008697e0(x, y − 160/zoom, zoom, 0x42480000, 0x3ecccccd)` : seuil **50 px**, tolérance de zoom **0,4**, interpolation 1000 ms (`008699fc`) | **livré** |
| 2. Sid arrête de marcher | **`+0x310`** : première ligne de `0071ee64`, `if ((char)param_1[0x62] == '\0')` saute toute la machine d'état ; `006cc45c` l'écrit à 0, `006cd254` à 1 | **livré** |
| 3. la bulle de texte de Sid | surface **P55** (`19_055`) par `006f36cc`, texte `loc_intro` (`Quest_Intro_Breeding1`), sorte 3, libellés `MessageCashConfirmYes` / `MessageCashConfirmCancel`, icône `+0xf0` | **livré** (sans les deux boutons) |
| 4. le clic ouvre l'interface de quête | `006c89b0` branche `+0x52` nul → `00497640(UI, **8**, 1, 1)` ; panneau `19_008`, 23 fiches ; dessin `006ce860` | **décodé, non peint** (U038) |

## Ce qui a changé

| Fichier | Contenu |
|---|---|
| `crates/reborn-app/src/loading/walkers.rs` | `Walker::active` (`+0x310`, nul à la création), `Herd::tick` qui saute la machine d'état quand il est nul (le contrôle de case de `LAB_0071f0bc` reste), `Herd::activate` (`006cd254` + queue de `006cc798` : `0071ed54(3|2)` puis `0071ed8c`) ; 1 test. |
| `crates/reborn-app/src/loading/village.rs` | la requête de caméra de la quête offerte passe `quest::CAMERA_THRESHOLD` (50) et non plus 0 ; journal `008697e0` ; à l'arrivée de l'offre : `activate` puis `stop` ; l'arrêt `00499958` est réappliqué tant que la bulle est offerte. |
| `crates/reborn-app/src/loading/quest.rs` | `CAMERA_THRESHOLD` (50), `CAMERA_ZOOM_TOLERANCE` (0,4) ; 1 test. |
| `crates/reborn-app/src/loading/intro.rs` | `Dialogue::load_keys` (file de clés `.LANG` arbitraire sur la surface P55) ; `QuestScreen` (`006f36cc`, sorte 3, `MessageCashConfirmYes/Cancel`). |
| `crates/reborn-app/src/loading/hud.rs` | `DialogueSource`, `quest_def`, `quest_screen` ; clic sur la bulle → `006c89b0` branche `+0x52` → `006f36cc` ; relâchement suivant → acceptation `00497640(UI, 8, 1, 1)` (journal, U038) ; `draw` peint la file de la quête sur P55. |
| `crates/reborn-app/src/loading.rs` | `LoadedLang` devient `Clone` pour `DialogueSource`. |

## Journal observé (parcours complet, affichage privé)

```
006c9af0 : quête « Breeding1 » ouverte au niveau 2 (006ca48c, message Quest_NewQuest).
Bulle de quête /24 entrée 4 (24_004) animation 48 et icône /34 entrée 1 animation 36, échelle 1.0, sur l'acteur QuestNPC 0 (0071e6bc, 00499958) pour « Breeding1 ».
Second dialogue ouvert (004e7784 cas 2), attente 1000 ms.
008697e0 : caméra vers (24, 107), seuil 50 px (00869888), tolérance de zoom 0.4 (00869948).
Acteur QuestNPC 0 réactivé (+0x310, 006cd254) puis arrêté (0071ed54 ×2, 0071b7fc, 00499958).
006c89b0 : quête en attente (+0x52) → 006f36cc, texte « Quest_Intro_Breeding1 » sur P55 (19_055), icône 36 et deux commandes MessageCashConfirmYes / MessageCashConfirmCancel, acteur 0 ; +0x52 remis à zéro (0071eae8 éteint la bulle).
006c89b0 : acceptation de « Quest_Intro_Breeding1 » → 00497640(UI, 8, 1, 1), panneau de quête 19_008 (23 fiches, 13 sprites), acteur 0 ; dessin 006ce860 non reproduit (U038).
```

La cible de caméra ne bouge plus après l'arrêt (plus aucun `008697e0` dans le
journal) : Sid reste sous la caméra.

## Ce que le propriétaire doit voir

1. après le second dialogue, la **caméra se recentre sur Sid** (seuil 50 px,
   même zoom) ;
2. **Sid ne marche plus** (immobile sur sa case, bulle orange au-dessus de lui) ;
3. **clic sur la bulle** → la surface P55 s'ouvre avec le texte
   `Quest_Intro_Breeding1` ; un second clic referme la file et journalise
   l'ouverture du panneau 8 — **le panneau de quête lui-même n'est pas peint**.

## Non vérifié et limites (U038)

- **Boutons** `MessageCashConfirmYes` / `MessageCashConfirmCancel` : libellés
  connus, images non décodées (`005e1844` cas 55).
- **Panneau 8** (`006ce860`, `blobs/19_008.bin`) : fiche, sprites et textes
  inventoriés dans [144](../../research/144-suite-bulle-sid.md) §4 ; le dessin
  n'est pas reproduit.
- **`*PTR_DAT_01984190`** : second test de la branche « acteur à l'arrêt » de
  `0071ee64` ; il n'apparaît nulle part ailleurs dans les 20 233 fonctions et
  le `.so` n'est pas dans cet environnement. Le client réapplique l'arrêt
  (`00499958`) tant que la bulle est offerte plutôt que d'inventer une règle.

## Commandes

```bash
cargo test --locked -p reborn-app
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
./dev check
```
