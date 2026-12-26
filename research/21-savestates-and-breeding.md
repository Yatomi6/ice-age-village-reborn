# 21 — Inventaire des sauvegardes `IceAge*` et élevage (Ghidra)

Relevé le 26 décembre 2026 depuis `libiceage.so` (projet Ghidra, base
`0x100000`). Confiance élevée sur les noms de fichiers (chaînes lues par les
chargeurs/sauvegardes), moyenne sur la structure interne.

## Fichiers de sauvegarde du jeu

`FUN_007abba4` construit la liste des sauvegardes chargées au démarrage ;
`FUN_004b6cb8` vérifie la présence de `IceAgePlayerVO`, `IceAgeQuestStatuses`
et `IceAgeMap`. Chaque fichier est chiffré XTEA (clé `0x007FA1E9`).

| Fichier | Contenu / statut Reborn |
|---|---|
| `IceAgePlayerVO` | profil joueur (nom, niveau, XP, glands…) — parsé/encodé (`save.rs`) |
| `IceAgeMap` | carte du village (456 objets) — parsé/encodé 1:1 (`save.rs`) |
| `IceAgeQuestStatuses` | statuts de quêtes — parsé/encodé 1:1 (`save.rs`) |
| `IceAgeBreeding` | nurserie / familles — **structure préliminaire ci-dessous** |
| `IceAgeInventory` | inventaire — non décodé |
| `IceAgeCollections` | collections — parsé/encodé (`collections.rs`) |
| `IceAgeNewAchievements` | succès — parsé/encodé (`collections.rs`) |
| `IceAgeAchievement` | succès (ancien format ?) — non décodé |
| `IceAgeAnimalLevels` | niveaux des animaux — non décodé |
| `IceAgeDailyBonus` | bonus quotidien — non décodé |
| `IceAgeFirstAction` | tutoriel / première action — non décodé |
| `IceAgeLostBaby` | bébé perdu — non décodé |
| `IceAgeDinoMap` | carte du Dino World — non décodé |
| `IceAgeMovieAd101` | pub vidéo — non décodé |
| `IceAgeHighMemoryLandLock` | verrous d'extension (haut niveau mémoire) — non décodé |
| `IceAgeDTData` | données Dino World / événements — non décodé |

Des fichiers courts auxiliaires (`d`, `h`, `f`, `i`, `o`, `q`, `1`… voir
`FUN_007abba4`) existent aussi comme sauvegardes secondaires.

## `IceAgeBreeding` — structure préliminaire

- Sérialiseur : `FUN_0082ecdc(long state, buffer)`.
- Désérialiseur / chargement : `FUN_0082edbc(manager, buffer)` (appelé par
  `FUN_004b90e4` après déchiffrement XTEA).
- La boucle sérialise **3 emplacements** de nurserie. Par emplacement :
  - 1 `std::string` (24 octets) à l'offset `+0x48 + i*0x18` ;
  - 3 blocs de 8 octets aux offsets `+0x00 + i*8`, `+0x18 + i*8`, `+0x30 + i*8` ;
  - 1 octet à `+0xd8 + i` ;
  - 3 `u32` à `+0x90 + i*4`, `+0x9c + i*4`, `+0xc0 + i*4`.
- `FUN_00670858` (adoption d'un bébé, `kind == 10`) remplit un emplacement
  libre (`+0xc0 + i*4 == 1`), copie le nom de l'espèce, génère un identifiant
  via `FUN_00825060`, et lit deux ids parents aux offsets `+0xec` et `+0xf0`
  de la définition d'entité, plus une valeur à `+0x110`.
  Le sexe / type de bébé est passé en paramètre (`param_5` ∈ {0,1,3}).

Mise à jour du 26 décembre 2026 : format complet décodé avec le
sérialiseur `FUN_0082ecdc`, le désérialiseur `FUN_0082edbc` et les captures
`/tmp/cap1` + `/tmp/cap2` (`IceAgeBreeding`, 120 octets, identiques).
Implémenté dans `crates/reborn-formats/src/breeding.rs` ; détail et limites
dans `research/22-breeding.md`.
