# 98 — Panneau P6 : vignette, rendement et temps de production

Reprise de [88](88-p6.md), [86](86-consigne-animal.md),
[87](87-selection-compagnon.md) et [90](90-prix.md). Profil neuf sans
sauvegarde, sans avantage VIP, sans décoration posée. Les adresses sont
celles de Ghidra (base d'image `0x100000`, adresse Ghidra = vaddr ELF +
`0x100000`). Vérifications par décompilation locale des fonctions et lecture
des tables du cache privé.

## Dispatcher du panneau P6

`0055e820` (fonction englobante non découpée par le projet d'analyse)
dessine les fiches de `19_006`. En `005657b0–005657dc`, l'indice de fiche
`w25` est décalé de 10 et borné à 10 (11 entrées), puis la cible relative
est lue dans la table `0165a6a0`.

| Fiche | Cible | Contenu |
|---|---|---|
| 10 | `005657e0` | titre (`modèle+0x18`, police `0x520`) |
| 11 | `005cc1dc` | pas de dessin propre |
| 12 | `00573104` | libellé d'action (`+0xec` 1, 2, 3 ou 4) |
| 13 | `00572d74` | offre et prix (déjà traité en 90) |
| 14 | `005733a4` | **vignette du modèle sélectionné** |
| 15 | `005733e4` → `0061a748` | **temps de production** |
| 16 | `00572dbc` | **rendement en pièces** |
| 17 | `005731b4` | `MessageContextButtonMove` |
| 18 | `005732ac` | `MessageContextButtonPutAway` |
| 19 | `005cc1dc` | pas de dessin propre |
| 20 | `00573424` | second rectangle du modèle |

Les lignes `14`, `15` et `16` de `19_006.bin` sont de type 7, parent 96 :

- 14 : centre `(355, 435)`, largeur 50, hauteur 50 ;
- 15 : centre `(550, 595)`, largeur 150, hauteur 26 ;
- 16 : centre `(392, 595)`, largeur 150, hauteur 26.

Le centre et les dimensions sont calculés en tête de `0055e820`
(`x + largeur/2`, `y + hauteur/2`, accents parent compris).

## P1 — vignette de l'animal (fiche 14, `005733a4`)

La branche lit l'objet sélectionné `UI+0x710`, résout son modèle par
`00683f84`, puis :

1. si l'état `objet+0xec` vaut 2 ou 3 : `index_anim = modèle+0x12e` ;
2. si l'état vaut 1 ou 4 : `index_anim = modèle+0x12e + 2` ;
3. sinon rien.

Le profil neuf du tutoriel est dans l'état `+0xec = 1` : la clé
`MessageContextButtonBuy` est choisie pour cette valeur en `00573124`
(research 86), donc `index_anim = 2` pour `ani_sloth` (`v12e = 0`).

Le lecteur d'archive est obtenu par `006e1f58(manager, modèle+0xb8,
modèle+0x12c)` : `modèle+0xb8` est la chaîne de bucket (`/48` pour
`v12c = 100`) et `v12c % 100 = 0` donne le blob `48_000`. Le lecteur
`0078b9a0(reader, index_anim, 0)` retourne la frame du premier AFrame de
cette animation. Pour `ani_sloth`, l'animation 2 pointe sur la frame 40.

`00543434` dessine la **frame 40** avec le premier rectangle de la frame
(table par frame `reader+0x200`, entrée 0) : rectangle `(-29, -90, 56, 110)`.
L'échelle est `min(1, hauteur_fiche / rect.h, largeur_fiche / rect.w)` ; le
rectangle est recentré par `axis_shift` (origine négative : `-origine -
étendue/2`, sinon `origine + étendue/2`), comme pour P19
(`00543434` / `0078baac`). La vignette correspond donc à l'image du
modèle sélectionné dans la fiche 14, pas à une image statique de `19_006`.

## P2 — rendement de l'habitat (fiche 16, `00572dbc`)

La branche récupère l'objet par `__dynamic_cast` depuis `UI+0x710` et
appelle la méthode virtuelle `+0x100` (rendement de base, `ints[4]` de
`21_001`) puis applique le bonus de décoration `objet+0x27c` :

```
rendement = base + (base * bonus_pct) / 100
```

(formule déjà établie en research 24 §3.4 et 33 §5 ; `ints[4] = 50` pour
`ani_sloth`, soit 50 pièces sans bonus). Le profil neuf ne contient aucune
décoration posée : le bonus cumulé est nul.

Le montant est formaté par `00730534` (séparateurs localisés
`MainNumberSeperator1000` / `MainNumberSeperator10000`). Le modèle de chaîne
de la branche normale `0059f608` est en `016607c6` : `\[%i]+%s`, avec
`%i = 182` (`0x49f630`, icône pièce de l'atlas `24_000`) et `%s` le montant
formaté. La fiche 16 affiche donc icône 182, `+`, puis le montant, centrée,
police `0x51f` (`00542f48`). La branche `UI+0x11e84 == 0xb` utilise l'autre
modèle `016607bd`, hors FR/EN.

## P3 — temps de production (fiche 15, `005733e4` → `0061a748`)

La fiche 15 appelle d'abord `0066f1c8` puis `0061a748`. Après le filtre de
type (`00665054`, types 2 et `0x5e` exclus), `0061a748` lit le temps restant
de l'objet sélectionné par `0073dba0`.

`0073dba0` :

1. lit l'horloge courante `00825060` (millisecondes epoch, `00729978` =
   `gettimeofday` + `DAT_019b4ad8`, nul par défaut) ;
2. si l'horloge est antérieure à `objet+8`, appelle `0073d19c` pour
   réinitialiser ;
3. sinon `écoulé = maintenant - (objet+8)` ;
4. `durée = modèle.ints[0] / UI+0x920` (`UI+0x920 = 1` sur profil neuf,
   `0048c6b4`), et `restant = durée - écoulé`, borné à 0.

L'origine du temps est fixée au placement de l'objet par `0073d19c` :

- placement depuis la boutique/inventaire (`UI+0xa45 != 0`, cas du
  tutoriel) : `objet+8 = maintenant` (sans réduction VIP, `ints[0]`) ;
- placement hors inventaire (`UI+0xa45 == 0`) : `0073d19c(objet, 0)` donne
  un départ nul, donc un état immédiatement prêt.

La mise à jour est continue : `0073dba0` est appelé à chaque dessin de la
fiche 15, lit l'horloge courante et recalcule le restant. Rien n'est figé à
l'ouverture du panneau.

Si `restant < 1`, `0061a748` affiche `MessageReady` (« Prêt » en FR,
« Ready » en EN) sur la police `0x51f` (`00542f48`). Sinon il compose
`MessageContextButtonTimer` (valeur `.LANG` FR/EN : `\[183]%s`) avec le
texte produit par `0072cb8c(..., restant, 0, 0, 0, 1, 1)`. L'icône
`183` vient de `24_000` (avance 35 : `|x| 5 + largeur 30`).

Format de `0072cb8c` pour ces paramètres (unités ms, secondes tronquées) :

- `secondes_totales = ms / 1000`, `secondes = % 60`, `minutes = (% 60)`,
  `heures = ms / 3 600 000` (total, sans modulo 24) ;
- si heures ≥ 1 : `heures:MM:SS` (minutes et secondes sur deux chiffres) ;
- sinon si minutes ≥ 1 : `minutes:SS` (secondes sur deux chiffres) ;
- sinon : `SS` sur deux chiffres ;
- dans le dernier cas seulement (heures et minutes nulles), ajoute un espace
  et la clé localisée `GameTimeShortSecond` (0 ou 1 seconde) ou
  `GameTimeShortSeconds` (≥ 2) : FR « s », EN « secs ».

Une clé manquante n'est jamais remplacée par un texte anglais ou inventé
(U017) : la branche est alors masquée.

## Tests

- Calcul du rendement : base et bonus positifs, division entière.
- Temps restant : fonction pure `(durée, départ, maintenant)` avec
  maintenant injecté ; vérifie la décroissance, la borne 0 et le cas
  horloge antérieure.
- Formatage : secondes, minutes, heures, singulier/pluriel EN/FR, clés
  absentes ; formatage des montants avec séparateurs localisés.
- Sélection de l'animation de la vignette selon l'état `+0xec`.

## Limites

- Le projet Ghidra ne définit pas la fonction englobante `0055e820` ; les
  cibles de la table ont été décompilées par création de fonctions locales
  sur une copie privée du projet. Les adresses et constantes citées sont
  relues dans les branches.
- La réduction VIP des durées n'est pas simulée : le profil neuf n'a aucun
  avantage actif. `UI+0x920` vaut 1 (`0048c6b4`).
- La comparaison visuelle avec la capture privée de l'original reste à faire
  par le propriétaire ; les tests automatiques ne suffisent pas.
