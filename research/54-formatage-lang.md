# 54 — Formatage des chaînes `.LANG` (PC-08, PC-11, PC-18)

Date : 2026-12-26. Auteur : agent C1 (`agent/correctifs-clic`).
Provenance : cache local hors dépôt `~/iav-cache/lang/22.pak_00{0..15}.bin`
(16 langues ; `_000` anglais, `_001` français) décodé par
`reborn_formats::lang::parse_lang`. Confiance : **élevée** pour les
observations de chaînes (extraction directe), **moyenne** pour le sens des
échappements (déduit des usages, sans décodage du moteur d'origine).

## 1. Grammaire observée dans les valeurs

| Séquence | Occurrences (anglais) | Interprétation retenue |
|---|---|---|
| `\n` | nombreuses | saut de ligne (ex. `MainLostBaby_FindNow`). |
| `\t` | — | tabulation, traité de la même façon. |
| `\[nn]` | 106 | **icône inline** (sprite de l'atlas UI) : `nn` = id d'icône. |
| `%i`, `%d` | 298 / 1518 | substituant entier fourni par l'appelant. |
| `%s` | 4270 | substituant texte fourni par l'appelant. |
| `%G`, `%U`, `%c`, `%L`, `%p`, `%F`, `%R`, `%C`, `%b`, `%a`, `%S` | 31 à 106 | non décodés : laissés littéraux (aucun usage UI concerné). |
| `\1...\0` | `MainCredits_Text` | marqueurs de style de ligne (crédits), hors périmètre. |

Exemple source (FR, `Quest_SkipBTN`) : `Passer pour %i\[29]` — valeur affichée
brute avant correctif dans le panneau Quêtes (rapport V11 §Écarts P1 §7).

## 2. Icônes inline `\[nn]` → libellé localisé

Le sens des ids utilisés par l'UI est déduit d'autres chaînes du même fichier
(provenance = la chaîne elle-même) :

| Id | Clé `.LANG` du libellé | FR | Preuve textuelle |
|---|---|---|---|
| `\[22]` | `MainHelp_Resources_Coins_Title` | « Pièces » | `MarketBuyWithCoins` = `Buy with \[22]`, `MarketNeedMoreCoins` = `Need more \[22]` |
| `\[29]` | `MainHelp_Resources_Cash_Title` | « Glands » | `MarketBuyWithCash` = `Buy with \[29]`, `MarketNeedMoreCash` = `Need more \[29]` |
| `\[50]` | `MainHelp_Resources_Reputation_Title` | « Cœurs » | `MarketBuyWithHearts` = `Buy with \[50]` |
| autres (`\[183]`, `\[147]`, `\[119]`…) | — | retirés | `MessageContextButtonTimer` = `\[183]%s` : icône décorative, aucun libellé identifiable. |

Confiance : **moyenne** (trois associations cohérentes avec les libellés de
ressources de `MainHelp_Resources_*_Title`, non confirmées par le rendu
original). Aucun rendu de sprite icône n'est tenté : le texte localisé de la
ressource remplace le jeton.

## 3. Convention de formatage retenue (client Rust)

Implémentée dans `crates/reborn-app/src/main.rs` (`format_lang`) :

1. `\n`/`\t` décodés ; `\[nn]` remplacé par le libellé localisé de la
   ressource, id inconnu retiré (jamais affiché brut) ;
2. `%i`/`%d`/`%s` consommés dans l'ordre des arguments fournis ;
3. si un substituant n'a **pas** de valeur, `format_lang` renvoie `None` :
   `label()` retombe sur son libellé de repli (le plus souvent `""`), donc la
   chaîne est **masquée** au lieu d'afficher un jeton brut.

Application : `label()` (tous les libellés `.LANG`) et `element_name()` /
`element_label()` (noms d'éléments `21_001` chargés depuis `.LANG`).

Cas `Quest_SkipBTN` : aucun prix de passe débloqué n'est décodé, donc aucun
argument n'est fourni → le libellé est masqué (le bouton n'est pas affiché,
comme en V10 §9). Si le prix est un jour décodé, `format_lang` produira
`Passer pour <prix>Glands`.

## 4. Confirmation d'achat (PC-11)

Aucune clé « Confirmer l'achat » spécifique n'existe dans `22.pak_*`. Clés
existantes utilisées :

- `MessageCoppa_Confirm` — FR « Confirmer », EN « Confirm » (FR : 22.pak_001) ;
- libellé courant du bouton d'achat : `MainMiscBuy` (FR « Acheter »).

Comportement retenu (documenté, confiance moyenne : l'écran de confirmation
original n'a pas été capturé) : premier `Entrée` sur l'objet sélectionné =
armement (le bouton affiche `MessageCoppa_Confirm`, bandeau `Confirmer : <nom>`,
entrée de journal `shop confirm: <name>`) ; second `Entrée` sur le même objet =
`attempt_buy`. Tout changement d'onglet, de ligne ou `Échap` annule.

## 5. Libellé de repli (PC-18)

Aucune clé `.LANG` générique « objet inconnu » n'existe (recherche sur les
valeurs FR « Objet », « Élément », « Inconnu », « Indisponible » : aucune).
Repli retenu : clé existante `MessageQuestionMark` (FR « ? »), accompagnée
d'un diagnostic journalisé hors capture `loc key missing for <name>` (niveau
`info`, donc visible avec `REBORN_LOG` par défaut). L'identifiant technique
`ani_*`/`deco_*` n'est plus affiché.

## 6. Limites

- Les séquences `%G`, `%U`, `%c`… restent littérales (aucun usage UI actuel).
- Les marqueurs de style `\1...\0` (crédits) ne sont pas interprétés.
- Le rendu icône (sprite) n'est pas restauré : substitution par le libellé
  localisé de la ressource.
