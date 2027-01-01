# 271 — Un seul œuf par espèce, bouton « Breeding In Progress » et temps restant

Retour du propriétaire (problème **F**) : dans le jeu d'origine, un habitat
qui a déjà un œuf n'accepte pas un second achat de bébé, et son bouton
affiche **« Breeding In Progress »** suivi du temps restant. Adresses ELF
(`libiceage.so`, hors dépôt) sauf mention ; adresse Ghidra = ELF + `0x100000`.
Le dump local ne couvre pas `0x57xxxx` : tout vient du désassemblage ARM64.

## 1. Le libellé de la fiche 12 (00573104)

`ELF 0x473104` lit l'état `+0xec` de l'habitat sélectionné :
`sub w9, w8, #2 / cmp w9, #2 / b.lo 0x489bd4` — les états **2 et 3**
bifurchent vers la branche des nids, l'état 1 garde
`MessageContextButtonBuy` (`ELF 0x49f0c4`, état 0 trouvé en `0x49f0b4`),
l'état 4 passe par `MessageContextButtonChangeHabitat` (`0x473154`).

Dans la branche des états 2/3 (`0x489bd4` → `0x49f140`), trois tests de nid
se succèdent, dans cet ordre :

| Test (Ghidra) | Site ELF du test | Clé retenue | Site ELF de la clé | Valeur FR (`22.pak_000`) |
|---|---|---|---|---|
| `00670618` nid prêt | `0x49f140` | `MessageContextButtonBabyReady` | `0x49f174` (`0x156099d`, 29 o) | « Bébé prêt » |
| `006704f8` incubation | `0x4ae524` | `MessageContextButtonBabyBreedInProg` | `0x4ae550` (`0x15609bb`, 35 o) | **« Breeding In Progress »** |
| `00670738` expiré | `0x4b990c` | `MessageContextButtonBabyRecover` | `0x4b9938` (`0x15609df`, 31 o) | « Récupérer bébé » |
| aucun des trois | — | `MessageContextButtonComplete` | `0x4b99ac` (`0x15609ff`, 28 o) | « Bébé : » |

Les quatre clés passent par `0072ea74` (`ELF 0x62ea74`) avec un tableau
d'arguments **nul** (`x2 = xzr`) : le libellé est la chaîne traduite seule.
Aucune clé `MessageContextButtonTimer` (`\[183]%s`, `0x1562405`) n'est
référencée dans la branche. **Le temps n'est donc pas dans le libellé.**

## 2. Le temps restant : fiche 13 (le prix), sous le libellé

`00572d74` (fiche 13 de P6) teste `006704f8` sur le nom du modèle
(`ELF 0x4a4858`). Quand un œuf de l'espèce est **en incubation** :

1. `ELF 0x4b3f5c : bl 0x5717d8` → **`006717d8(nursery, nom du modèle)`** :
   la fonction cherche le nid de même nom et n'accepte que
   `*(int *)(nid + 0xc0) == 2` ; elle rend alors
   `(début − maintenant) + première durée` (`0064351c`, `00825060`), sinon
   `−1`. C'est la même grandeur que `nest_remaining` du client, sur l'état 2.
2. `ELF 0x4b3f8c : bl 0x62cb8c` → **`0072cb8c(ms, 0, 0, 0, 1, 1)`**, le
   formateur du minuteur de production déjà décrit en
   [98](98-compagnon-p6.md) §P3 : `H:MM:SS`, `MM:SS`, ou `SS` suivi de la
   clé courte localisée `GameTimeShortSecond` / `GameTimeShortSeconds`
   (`22.pak_001` : « s » / « s » en FR ; `22.pak_000` : « sec » / « secs »
   en EN).
3. Le texte est peint par `0053f500` (`ELF 0x4b3ef0`) avec la police
   `UI+0x1cf8` + `0x28e0` — police 2, atlas `1_002` ([76](76-demarrage.md)
   §2.13) — à l'échelle 1, alignement 3, dans la fiche 13 de `19_006` :
   centre `(403, 439)`, 194 × 25, juste sous la fiche 12 (centre
   `(373, 410)`, 247 × 25). Les deux textes sont donc sur **deux lignes**.

Le prix normal (`00668864`, `0049ab18`, `0049ac34`) n'est pas calculé dans
cette branche : l'œuf en incubation le remplace.

## 3. La règle d'unicité (clic de la fiche 3)

`004e1838` est le clic de la fiche 3 de P6, pour tous les états. Après le
refus de tutoriel (`006f7e3c`) il calcule :

- `bVar3 = (+0xec == 1)` **ou** un nid libre (`+0xc0 == 1` sur l'un des trois
  nids, `00643ad8`) ;
- si `006704f8` (incubation) ou `00670738` (expiré) sur le nom du modèle →
  `bVar5 = 0` ;
- `bVar5` vrai seulement sinon : alors seulement viennent le prix, le solde
  et `004e2368` → P30.

Un œuf de l'espèce **bloque donc tout nouvel achat** depuis la fiche 3, sans
débit, sans message et sans ouverture de panneau. L'état 3 (prêt) n'entre pas
dans cette exclusion : c'est `004e250c` / `00670e74` qui lancent la naissance
(recherche [268](268-achats-bebes.md)). Un nid **libre** est requis pour un
bébé de plus (états 2/3), ce que le client faisait déjà par
`nursery_full` / `Dialog::Full`.

## 4. Ce que le client fait maintenant

- `companion::ButtonLabels` + `action_label` : état 2/3 → prêt / incubation /
  expiré / « Bébé : » selon l'état du nid de l'espèce (`village_egg`), état 1
  et 4 inchangés.
- `companion::Panel` garde le nom de modèle, charge les trois clés et la
  police 2 (`1_002`) ; la fiche 13 peint `format_timer(nest_remaining)` à la
  place du prix quand le nid est en état 2.
- `hud::breeding_blocks` : `004e1838` refuse l'achat si l'espèce est en
  incubation ou expirée ; `free_nursery::buy_selected` sort alors sans rien
  changer.

## 5. Limites

- La branche peint le minuteur **sans** l'icône `\[183]` : la clé
  `MessageContextButtonTimer` n'est référencée nulle part dans `00573104` ni
  dans `00572d74`. À confronter à une capture de l'original.
- La comparaison visuelle avec l'original (`/tmp/ref-breeding-in-progress.png`,
  absente de cette session) et l'essai du propriétaire restent à faire.
