# 29 — Familles, nurserie et économie d'adoption

Analyse statique de `libiceage.so` dans la copie privée
`/tmp/ghidra_proj_a2`, base Ghidra `0x100000`, ouverte avec
`analyzeHeadless -readOnly -noanalysis`. Les tables `21_001`, `21_002` et
`21_023` ont été lues depuis `~/iav-cache/tables`; aucune table ni ressource
propriétaire n'est ajoutée au dépôt.

## État familial et identité des membres

| Règle / valeur | Preuve et source | Confiance |
|---|---|---|
| `state == 1` est le prédicat de sélection d'un emplacement libre. | `FUN_00670858` parcourt au plus 3 emplacements et compare `+0xc0 + i*4` à `1`. | Élevée sur le prédicat. |
| Des prédicats vérifient le nom exact de l'espèce et un `state` respectif de `2`, `3` ou `4`. | `FUN_006704f8`, `FUN_00670618`, `FUN_00670738` comparent `+0x48 + i*0x18` puis `+0xc0 + i*4`. `FUN_0067032c` appelle les trois pour les entités dont le champ `+0xec` vaut `2` ou `3`. | Élevée sur les comparaisons, faible sur le sens biologique. |
| Le code ne permet pas d'assigner avec certitude les labels mâle, femelle et bébé à ces états ou aux codes passés en paramètre. | `FUN_00670858` recopie `param_5`; les appelants `FUN_004e2fc8` et `FUN_004d5a1c` transmettent des codes différents, dont `5` dans une branche. Aucun test de sexe n'est visible dans ces fonctions. | Faible pour toute attribution mâle/femelle/bébé ; non implémentée. |
| La sauvegarde contient trois emplacements; le champ `+0xc0` vaut `1` pour l'emplacement libre observé. | `FUN_0082ecdc`, `FUN_0082edbc` et captures par défaut `/tmp/cap1`, `/tmp/cap2`; détails de structure dans [22-breeding.md](22-breeding.md). | Élevée. |
| Les deux mots du template à `+0xec` et `+0xf0` sont recopiés dans les deux champs `i64` de sauvegarde à `+0x18` et `+0x30`. | `FUN_00670858` après recherche de nom via `FUN_00683f84`; le parseur d'entités `FUN_006658e4` lit ces offsets depuis `21_001`. | Élevée pour la copie, faible pour leur sémantique. |

Les champs historiquement appelés `parent_a` et `parent_b` dans
`reborn-formats` ne sont donc pas prouvés comme des identifiants de parents.
Par exemple, l'enregistrement `ani_up8wombat` de `21_001` porte les mots
`ints[1]=86 400 000` et `ints[2]=129 600 000` (correspondant aux offsets
`+0xec`/`+0xf0` du template). Ils sont compatibles avec des durées
millisecondes, mais aucune fonction examinée n'en établit l'unité ou le rôle.
Ils sont conservés comme valeurs brutes.

## Adoption et coûts

| Règle / valeur | Preuve et source | Confiance |
|---|---|---|
| L'adoption sélectionne un emplacement libre, génère un identifiant avec `FUN_00825060`, puis copie le nom d'entité et les valeurs de template décrites ci-dessus. | `FUN_00670858`; emplacement d'espèce `+0x48 + i*0x18`, identifiant `+0x00 + i*8`. | Élevée sur les copies. |
| `param_4` est écrit dans `+0x90`; le chemin boutique de `FUN_004e2fc8` et celui de `FUN_004d5a1c` lui passent le coût calculé avec signe négatif. | `FUN_004e2fc8` calcule `uVar9 = -local_74`; `FUN_004d5a1c` calcule `local_c4 = -FUN_00668864(...)`, puis appelle `FUN_00670858`. | Élevée sur les chemins décompilés. |
| `param_5` est écrit dans `+0x9c` sans validation dans `FUN_00670858`; valeurs `0`, `1`, `3` apparaissent dans un appelant, et la branche `iVar9 == 12` de l'autre appelant transmet `5`. | `FUN_004e2fc8`, `FUN_004d5a1c`, `FUN_00670858`. | Élevée sur les valeurs observées; signification inconnue. |
| La table `21_002` contient un champ brut `price`; exemples: `ani_up8wombat=105`, `ani_up8panda=219`, `ani_aardvark=140000`. | Records `21_002`, champ `price`; le prix d'achat est ensuite traité dans `FUN_00668864` et les appelants d'adoption. | Élevée sur les octets décodés; faible sur unité/devise et sur le prix final. |
| Le bénéfice `AnimalFamilyMembersPrice_Discount` vaut `-15` à `VIP_LEVEL_4` et `-30` à `VIP_LEVEL_5`. | Records `family_discount_4`/`family_discount_5`, table `21_023`, `kind=4`; `FUN_0049ac34` récupère ce bénéfice par sa clé. | Élevée sur les valeurs et le lien par clé. |
| Le bénéfice familial modifie un prix selon `prix + prix * valeur / 100`. | `FUN_0049ac34`; `DAT_01658630` vaut `100.0f` (octets à `0x01658630..0x01658633` lus par `Info.java`). `FUN_004e2fc8` applique cette réduction au montant calculé. | Élevée; l'arrondi est celui de la conversion `float` vers entier. |

Le prix final dépend aussi d'autres ajustements de boutique (`FUN_0049ab18`,
`FUN_00668864`), donc les valeurs `price` de `21_002` ne doivent pas être
présentées comme coût final universel. Le moteur expose seulement la réduction
familiale sous forme d'une fonction pure qui reçoit le montant et la valeur de
bénéfice; il n'embarque ni prix, ni niveau VIP.

## Durées, croissance, accélération, nourrissage et collecte

`FUN_00670858` ne traite pas `param_4` comme un timer dans les chemins de
boutique examinés: il reçoit le coût négatif et le stocke à `+0x90`. La chaîne
`breeding_timer` est présente dans la requête construite par `FUN_006bbf64`,
mais sa source/calcul n'est pas établi par cette fonction.

Le parseur d'entités `FUN_006658e4` lit plusieurs mots de `21_001`, dont
`+0xe8`, `+0xec`, `+0xf0`; des valeurs telles que `36 000 000`,
`86 400 000` et `129 600 000` figurent dans les lignes animales. Elles ne
suffisent pas à prouver les durées de croissance, d'accélération ou de
nourrissage. Les fonctions décompilées ici ne confirment ni une formule de
progression temporelle, ni un prix d'accélération, ni un coût de nourriture,
ni un montant/intervalle de collecte pour une famille. La sémantique reste
non modélisée plutôt que déduite des seuls nombres.

`FUN_0067032c` recompte des objets familiaux en interrogeant les états bruts
`2`, `3`, `4`; `FUN_006d7d48` consulte les quêtes `Breeding1` et
`CollectFamily1`, mais ne décode pas à lui seul l'action de collecte. Ces
observations n'établissent pas le bonus d'une famille complète ni ses gains.

## Intégration et limites

- `reborn-core::breeding::Nursery::has_species_state` modélise la recherche
  espèce + état brut effectuée par les trois prédicats Ghidra, sans attribuer
  de rôle biologique aux codes.
- `apply_family_member_discount(price, benefit_value)` applique le calcul
  observé, avec le bénéfice fourni par la table plutôt qu'une constante.
- `Baby` conserve les deux valeurs de template sous des noms neutres; le code
  d'action reste opaque. La validation artificielle `kind ∈ {0,1,3}` a été
  retirée, car un appelant transmet aussi `5`.
- L'état `0` choisi par le modèle après adoption n'est pas écrit explicitement
  dans `FUN_00670858`; cette transition reste une hypothèse faible en attente
  d'une capture occupée ou de la trace du rappel qui met à jour la sauvegarde.
- Aucune capture occupée n'est disponible. Sexe, croissance, accélération,
  nourrissage, collecte familiale et sémantique des champs de timer restent à
  confirmer en jeu ou par décompilation ciblée supplémentaire.
