# 269 — Extensions de territoire (`land_lock`)

Lot `extensions-territoire` (problème B des problèmes du 1er janvier 2027).
Sources : dump local `~/tmp/reborn-exports/all.txt` (hors dépôt) et tables du
cache local. Aucune valeur n'est reprise d'une capture.

## 1. Le geste du joueur

| Étape | Fonction | Ce qu'elle fait |
|---|---|---|
| tap sur une parcelle verrouillée | `005522d0` | choisit l'objet sous le doigt ; les `land_lock` (+`0x2ab` = 1, `+0xe4` = 0) sont sélectionnables |
| panneau du prix | `005f7218` → `00516210` | ouvre P14 (`00497640(0x14)`), trois variantes : 3 (prix nul), 0 (glands), 2 (autres) ; `0051713c` donne le prix |
| achat en glands | `00517a30` | `008087d0(monnaie, 1, −prix)` contrôle le solde ; solde suffisant : dialogue `006f36cc` avec `MessageLandExpansionConfirm` et les boutons `MessageCashConfirmYes` / `MessageCashConfirmCancel` ; sinon `MessageIAP_Popup_ConnectionFailedCash` avec le montant manquant (`+0x9cc`), son `sfx_ui_denied` et fermeture de P14 |
| acceptation | `00517218` | débite `008085cc(monnaie, 1, −prix)`, incrémente le compteur `profil + 0x2b4` des extensions (ou `+ 0x2b8` en monde dino), `sfx_buck_expand`, `0051744c` (effet de révélation) |
| achat en pièces | `00517870` | même chose avec la monnaie 0 (`0083b0e8` au lieu de `0083a9a8`) |
| fin de révélation | `004e590c` (`UI + 0xa41`) | `0050f44c(UI, +0x470)` ouvre la parcelle |
| ouverture de la parcelle | `0050f44c` | `0065cf68(grille, x, y, 7, 14, 0x400)` puis quatre `004c829c` |

`0050f44c` appelle `004c829c` en `(x, y ± 14)` et `(x ± 7, y)` : la parcelle
suivante est une **voisine bord à bord**, jamais une diagonale. `004c829c`
refuse ce qui est hors grille (`0065d268`).

## 2. Adjacence et limites

- `004bba68` lit les parcelles de `start.data` et crée un `land_lock` par
  parcelle ; `004c743c` rouvre chaque `land_lock` dont `+0xe4 == 1` sur
  7 × 14 (`0068455c`, `+0x13c` = 7, `+0x13a` = 14).
- `004c6dc4` pose au chargement les trois verrous voisins `(14, 0)`,
  `(7, 14)`, `(0, 14)` avec `+0xe4 = 0` (profil neuf, deux parcelles
  `(0, 0)` et `(7, 0)`).
- Grille 98 × 98 (`walkers::SIDE` ; filtre de carte `004bba68` : 0x29, 0x37,
  0x45, 0x61). Une parcelle valide vérifie `0 ≤ x ≤ 91` et `0 ≤ y ≤ 84`, soit
  au plus 14 × 7 = 98 parcelles (96 extensions).
- Le compteur `_expansions` de la sauvegarde nuage (`006e914c`,
  `+0x2b4 + +0x2b8 − 2`) et le compteur mémoire `profil + 0x2b4` (monde
  glace) partent de 1 (deux parcelles de base). `004c743c` recalcule
  `+0x2b4 = nombre de land_lock ouverts − 1` au chargement (branches de
  correction 0x14 / 0x2b4).

## 3. Prix (monde glace, glands)

`0051713c(profil, param_2 = 1, param_3 = 1)`, `UI + 0x11fe8` nul :

```
compteur = profil + 0x2b4
compteur < 0x11 (17) : clé = 2 × (compteur − 1)
compteur < 0x1f (31) : clé = 0x1b4 + 2 × (compteur − 17)
compteur < 0x31 (49) : clé = 0x2fa + 2 × (compteur − 31)
sinon                : clé = 0x35c + 2 × (compteur − 49)
```

La clé indexe `21_000` via `0067cd78` (map `int → f32`) ; le flottant est
tronqué en entier, puis `0049ae38` ajoute la remise VIP
`int(prix × pct / 100)` (`LandExpansionPrice_Discount`, table `21_023`).
Valeurs de `21_000.bin` (cache local) pour les clés paires :

| compteur | clé | prix glands |
|---|---|---|
| 1 | 0 | 0 (première extension offerte) |
| 2 | 2 | 10 |
| 3 | 4 | 20 |
| … | … | +10 jusqu'à 99 (clé 30) |
| 17 | 0x1b4 | 105 |
| 18 | 0x1b6 | 110 |
| … | … | +5 jusqu'à 170 (compteur 30) |
| 31..48 | 0x2fa..0x31c | 170 |
| 49+ | 0x35c.. | 170 |

Avec `param_2 = 0` (pièces), la clé est paire+1 : `1, 3, 5, …` (0, 10 000,
50 000, … dans `21_000`). En monde dino (`+0x11fe8` non nul), la clé vaut
`0x230` (glands, 30 puis +5) ou 500 (pièces), plus le compteur `+0x2b8`.

`008087d0` refuse sans débiter si `solde + (−prix) < 0` ; `008085cc`
applique le débit ensuite.

## 4. État et sauvegarde

- Mémoire : compteur `profil + 0x2b4` (monde glace) / `+0x2b8` (dino),
  parcelle `+0xe4 = 1`, grille `0x400` effacé sur 7 × 14.
- Disque d'origine (`IceAgeMap`, research 27 et 142) : un objet `land_lock`
  par parcelle, premier mot i16 à 1 (ouvert) ou 0 (verrouillé). La carte du
  propriétaire contient `(0,0)` et `(7,0)` à 1, `(0,14)`, `(14,0)`, `(7,14)`
  à 0. Le reste des 18 octets est constant sur ces cinq entrées (`07 00 00 00`
  puis zéros).
- Le client lit ces `land_lock` ouverts à `REBORN_SAVE_ON=1` et les réécrit
  au moment de l'achat (entrée existante mise à 1, sinon ajout d'une entrée
  recopiée du modèle `land_lock` de la carte ; aucune valeur inventée).

## 5. Implémentation livrée

- `crates/reborn-core/src/land.rs` : `parcel_at`, `neighbours`, `inside_grid`,
  `adjacent`, `buyable`, `price_key`, `price`, `debit` (+ 5 tests).
- `crates/reborn-app/src/loading/village.rs` : parcelles chargées depuis
  `start.data` puis les `land_lock` ouverts de la carte ; `land_click`
  (écran → case → parcelle), `buy_land` (0x400 libéré sur 7 × 14, sol
  redessiné), `land_count`.
- `crates/reborn-app/src/loading/hud.rs` et `land_dialog.rs` : confirmation
  P3 (`19_003`) avec `MainLand_Expansion_Confirmation` (`%d \[29]`), refus
  `MessageIAP_Popup_ConnectionFailedCash` (`%s`), débit retenu sur le solde
  de glands.
- `crates/reborn-app/src/loading.rs` : clic libre → `land_click` →
  `begin_land_purchase` ; `Oui` → `buy_land` + `land_paid` + carte locale ;
  `Plus tard` → fermeture.
- `crates/reborn-app/src/loading/profile.rs` : `load_plots` et `store_plot`
  sur `IceAgeMap` (+ test).

## 6. Limites et points ouverts

- Le panneau **P14** (`00516210`, prix et deux boutons pièces/glands) n'est
  pas peint : le client ouvre directement la confirmation de `006f36cc`,
  comme `00517a30` le fait pour la branche glands. La branche pièces
  (`00517870`) n'est pas câblée.
- La remise VIP `LandExpansionPrice_Discount` n'est pas appliquée : le client
  n'a pas d'état VIP et le profil neuf est niveau VIP 0 (0 %).
- Le déclencheur exact du tap dans l'interface d'origine (callback du
  panneau P14 vers `00517a30`) n'est pas dans le dump ; le client branche le
  clic sur la parcelle libre dès que le tutoriel est terminé.

## 7. Essais

- `cargo test --locked -p reborn-core land::` : 5 tests (adjacence, limites,
  clés de prix, croissance et plafond, débit/refus).
- `cargo test --locked -p reborn-app profile::` : persistance `land_lock`.
- Capture hors écran (`land_expansion_capture`, ignorée) :
  `REBORN_P55_LANG=1 REBORN_TEST_CACHE=... REBORN_TEST_CAPTURE=/tmp/land-fr
  cargo test --locked -p reborn-app land_expansion_capture -- --ignored --nocapture`
  → `/tmp/land-fr-confirmation.png` (prix affiché), `/tmp/land-fr-achetee.png`
  (parcelle achetée), `/tmp/land-fr-confirmation-2.png` (prix 10 glands),
  `/tmp/land-fr-deux-parcelles.png`.
- Essai en jeu (écran virtuel `:97`, `REBORN_DEBUG_MENU=open`,
  « Sauter le tuto ») : clic sur `(14, 0)` → confirmation « Acheter cet
  agrandissement pour 0 [gland] ? » ; « Oui » → journal
  `Extension achetée : parcelle (14, 0), 0 glands (00517218, 0050f44c)`.
