# 49 — Round-trip complet des tables restantes

Cette note décrit uniquement les schémas binaires et les limites de leur
représentation Rust. Les tables du cache `~/iav-cache/tables/` sont consultées
en lecture seule pour valider les octets ; aucun contenu ni enregistrement réel
n'est copié dans le dépôt.

## Schémas ajoutés

Toutes les entiers sont little-endian. Les chaînes ont le format `u16 longueur`
suivi d'octets UTF-8 ; les parseurs dédiés rejettent les séquences UTF-8
invalides. Les tables comptées acceptent au plus huit octets terminaux nuls,
que le round-trip conserve sans les interpréter.

| Table | Structure conservée | Provenance / confiance |
|---|---|---|
| `21_003` | Enregistrements de quête avec la liste exacte des cases de tâches, y compris les chaînes vides ; l'API historique `QuestDef.tasks` continue d'omettre les cases vides. | `research/23-quest-rewards.md`, lecteur `FUN_0087108c` / confiance élevée pour la structure. |
| `21_010` | En-tête opaque de 8 octets, puis listes de mots ordonnées : code de langue et liste de chaînes. Les doublons et l'ordre sont conservés. | `tools/wordlist_extract.py`, `research/06-xor32.md` / format documenté, confiance élevée. |
| `21_017` | Nombre d'événements ; pour chacun, nom et nombre d'articles ; pour chaque article, nom, monnaie d'achat, montant, durée, liste de coûts et liste de récompenses (chaque jeton = chaîne + `u32`). | `FUN_0088cab8`, schéma repris dans `crates/reborn-core/src/collections.rs` / confiance élevée pour la structure. |
| `21_018` | Enregistrements nom, description, catégorie, quatre `u16`, puis liste de `u16`. Tous les champs numériques et la liste sont conservés sans interprétation. | `research/28-mini-jeux-dino.md` §5.1 et ancien lecteur app / confiance élevée pour la structure. |

`parse_quests` garde sa sémantique de gameplay et ne publie que les tâches non
vides ; `parse_quest_records` expose en plus les cases binaires complètes pour
la sérialisation sans perte. Il n'est donc pas nécessaire de modifier les
consommateurs de `QuestDef`.

## Limites et validation

Le format de `21_010` ne contient pas de longueur globale ni de marqueur de
terminaison : son parseur lit jusqu'à EOF et refuse toute section tronquée. Son
en-tête est conservé comme octets opaques ; son sens n'est pas établi.

Les autres tables ne donnent pas de sens aux champs non interprétés dans cette
couche. Le succès du round-trip valide la structure des octets observés, pas
leur sémantique de gameplay ni toutes les versions possibles. Les parseurs
bornent les nombres d'enregistrements par la longueur restante avant
d'allouer, rejettent les chaînes invalides et le round-trip refuse toute
différence non expliquée par un suffixe nul d'au plus huit octets.
