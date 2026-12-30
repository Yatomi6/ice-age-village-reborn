# 129 — Panneau `0xb` : les chiffres du niveau (et le reste de la revue)

Suite de [114](114-suite-panneau-b.md) et [121](121-suite-apres-ami.md). Le
panneau `0xb` s'ouvre bien après l'achat de l'ami, mais son rendu n'était pas
celui de l'original : « **L'écran de l'augmentation de niveau n'est pas bon, il
est bogué** » (essai du propriétaire, 30 décembre). Aucune capture de
l'original ; toutes les valeurs viennent du dump et de la table `19_011` du
cache local.

## 1. Le défaut : `005e0850` cas `0xb` pose les chiffres du niveau

Le panneau affiche le mot `LEVEL` (fiche 4, sprite `36_004` frame 11) suivi de
trois places de chiffres (fiches 5, 6, 7, sprite `36_004`, frames 0 à 9 = les
chiffres 0..9, vérifié sur la planche : 60 × 78, 45 × 78, 57 × 77…).

Dans la table `19_011`, ces trois fiches portent **toutes la frame 0** : ce sont
des valeurs de départ. `005e0850` cas `0xb` les réécrit à l'ouverture, à partir
du niveau courant `player+0x280`
(`*(int *)(*(long *)(param_1 + 0x4c0) + 0x280)`), dans trois branches :

| Condition | Fiche 5 (`+0x28`) | Fiche 6 (`+0x30`) | Fiche 7 (`+0x38`) |
|---|---|---|---|
| `niveau < 10` | `word[10] = 0` (éteinte) | frame `niveau % 10` | `word[10] = 0` |
| `niveau < 100` | frame `niveau / 10` | frame `niveau % 10` | `word[10] = 0` |
| sinon | frame `niveau / 100` | frame `(niveau / 10) % 10` | frame `niveau % 10` |

Le client gardait `rows[i][6]` (0) : le panneau affichait « LEVEL **000** ». Le
niveau 2 du tutoriel affiche maintenant « LEVEL 2 » (`MessageLevel_2`).

Deux points sourcés mais non modélisés (voir §3) : la frame du mot `LEVEL`
(`table 0x165b840`, défaut `0xb`) et la **reposition des fiches 4 à 7** par
`005e0850` (branche `param_1 + 0x11e84 == 0xb`) à partir de largeurs rendues
par `FUN_0078b830(font, glyphe)`.

## 2. Ce que la revue a confirmé (aucun autre défaut)

| Question de la consigne | Constat | Preuve |
|---|---|---|
| Ancrage `x * width / 960` | **conforme** : `005536bc` calcule des deltas `(W × x) / 0x3c0 − x` (bit 0) et `(H × y) / 0x280 − y` (bit 2) ; type 1 lit `word[28]`, type 7 lit `word[10]` (les deux blocs du corps). Seule la fiche 0 (fond) et la fiche 23 (bandeau) portent un drapeau dans `19_011` | `anchor()` |
| Échelle | **conforme** : `0053f500` ne divise que si l'échelle vaut `0.0` ; le panneau appelle avec `0x3f800000` (1.0), donc aucun rétrécissement | `text_layer(…, 1.)` |
| Centrage | **conforme** : `00791230` avec alignement `3` → `x − (largeur >> 1)` (bit 0) et `y − (hauteur >> 1)` (bit 1), soit le centre `x + w/2`, `y + h/2` de la fiche | `005df594` §alignement |
| Ordre de dessin | **conforme** : composition dans l'ordre de la table ; `00497640` empile `0xb` **au-dessus** de P0 (`UI+0x240`), la couche P0 reste peinte dessous | `draws_p0_layer` |
| `DISABLED` | **exact** : 8 par `word[10] = 0` (`+0x40`), 10, 12, 15, 19, 21 par `004cbf70`, 11 et 16 par `word[7] = 0` (`+0x58`, `+0x80`), 18 activée (`+0x90`), 17 rallumée par `004e3c54(UI, 0xb, 0x11)` | cas `0xb` du dump |
| `MessageLevel_<niveau>` | **clé présente** : `MessageLevel_2` = « T'es vraiment doué pour ça ! » (22.pak_001), `MessageLevel_1` n'existe pas, `MessageLevel_111` non plus ; aucun repli si elle manque (U017) | `.LANG` du cache |
| Clic | **conforme** : `00553e64` remet `005540c4(UI, 0xb, i)` pour **toute** fiche de type 7 dont `word[7] != 0` (aucun test de souris) | `hit()` |

## 3. Ce qui reste ouvert (U038, complété)

- **Reposition des fiches 4 à 7** : `005e0850` réécrit leur `word[2]` (x) à
  l'ouverture ; les largeurs viennent de `FUN_0078b830(font, glyphe)`, sur un
  objet rendu par `FUN_006e1844(…, nom 3 caractères à 0x165ceb4, 4)`. Ce nom et
  la table `0x165b840` (frame du mot `LEVEL` par panneau) vivent dans la zone
  chiffrée du `.so`, illisible hors exécution. Le client **garde donc les x de
  la table** (`230`, `581`, `651`, `721`) au lieu d'inventer des largeurs.
  C'est une différence de positionnement possible sur les grands écrans.
- La frame (`level / 100`) d'un niveau à quatre chiffres n'est pas une frame de
  chiffre : la place est éteinte au lieu de sortir de l'atlas `36_004`.
- Toujours ouverts : cases de déblocage 47 à 60, bandeau 61,
  `MessageLevelUpUnlock`, `MessageLevel_Generic_%i`, `MessageLevel_Number`
  (fiche 25, ancrée hors écran), `UI+0xb34`, `UI+0xb18`, `UI+0x11fff`,
  `UI+0x17f2`.

## 4. Vérification

Parcours réel sur affichage privé (`Xvnc :123`, 1280 × 720), sans achat
scripté : logo → P55 → tiroir → boutique → carte → pose confirmée → animal →
achat → `Stage::Exhausted` → `Sortie du tutoriel : niveau 2` →
`Panneau 0xb : composition chargée`. Le panneau affiche **LEVEL 2**, le bandeau
bleu « T'es vraiment doué pour ça ! », le bouton CONTINUER et les onze
étincelles ; `DISABLED` et l'ordre de la table inchangés.

Tests déterministes (`crates/reborn-app/src/loading/level_up.rs`) :

- `level_up_digits_follow_the_level` : 2 → `[None, Some(2), None]`, 10 →
  `[Some(1), Some(0), None]`, 110 → `[Some(1), Some(1), Some(0)]`, 1234 →
  `[None, Some(3), Some(4)]` ;
- `level_up_composition_keeps_the_digit_places` : fiches 5, 6, 7 = places 0, 1,
  2 et ordre de la table conservé.
