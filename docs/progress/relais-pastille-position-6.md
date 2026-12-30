# Relais `pastille-position-6` — la mesure multi-habitats : `h` n'est pas le levier

Consigne : [`docs/prompts/relais-pastille-position-6.md`](../prompts/relais-pastille-position-6.md).
Note de recherche : [`research/166-pastille-position-6.md`](../../research/166-pastille-position-6.md).
Lot précédent : [`relais-pastille-position-5.md`](relais-pastille-position-5.md)
(`h = −88`, fusionné).

Retour du propriétaire (essai du 30 décembre) : « **ce n'est pas assez haut
encore, il faut continuer les recherches** ».

## 1. Réponse courte et chiffrée

| | lot 163 | ce lot |
|---|---|---|
| `BADGE_LABEL_HEIGHT` | −88 | **−90,5** |
| point de la pastille, échelle 1 | `[320, 358]` | **`[320, 355,5]`** |
| point en boutique (`× 0,7`) | `[320, 384,4]` | **`[320, 382,15]`** |
| point à zoom caméra 2,2 | `[320, 252,4]` | **`[320, 249,3]`** |
| gain | — | **2,5 px** à l'échelle 1, **1,9 px** en boutique |

Ce n'est **pas** un cinquième tour à l'aveugle : la mesure dit que la constante
est déjà au milieu de la seule plage mesurable, et que le reste de l'écart ne
se corrige pas avec `h`.

## 2. Ce que la mesure multi-habitats établit

Relevé neuf des **huit** pastilles de `screenshot-2026-12-26_22-03-58` par
masques de couleur (anneau bleu / pièce d'or), refait au lot 166 :

- **le réseau des abscisses** est un pas de 45,0 px de canevas = `24 × zoom`
  (`0065bfe4`) → **zoom du village de l'original : 1,884 ± 0,012** dans le
  canevas 960 × 600 (2,292 px par maille sur la capture 1168 × 730). Le second
  relevé (`22-04-38`) redonne les mêmes abscisses au dixième ;
- **le réseau des ordonnées** (`12 × zoom` = 22,6 px) place le point de pose sur
  une maille entière et la pastille à `34 + |h| × 1,884` px de canevas au-dessus
  → **|h| = 81,6 ou 93,6**, soit **|h| = 88 ± 6**. `−88` est au milieu : monter
  n'est pas sourcé ;
- **l'ancre « sommet de l'habitat » est écartée** : pastille → premier pixel
  coloré sous la pastille = 29,6 / 32,1 / 35,8 / 41,5 / 44,8 / 48,5 / 48,9 px
  de canevas sur les sept pastilles lisibles → aucune constante ;
- **l'ancre « centre de la parcelle »** est écartée : elle déplacerait la
  pastille de `12 × (w + h) / 2` mailles selon l'empreinte (90 px de canevas
  pour une 4 × 4), incompatible avec la dispersion mesurée (±6 mailles) ;
- **le pied de l'empreinte reste la seule ancre compatible**, comme le dit
  `0073c1b0`, qui projette le point de pose `0073c23c` partagé avec le corps de
  l'habitat.

## 3. Ce qui explique « encore trop bas » (angle B)

Le **monde du client est 9,5 % plus grand** que celui de l'original :

```text
original : 1,884 / 600 = 3,14·10⁻³ px par maille et par px de canevas
client   : 2,2  / 640 = 3,44·10⁻³   (village.rs l. 80 ; REFERENCE_HEIGHT = 640)
```

L'habitat est peint à `zoom × 0,5 × facteur` (`004c78b8`), la pastille à
l'échelle **fixe 1,0** (`008565e4(0x3f800000)`) avec un aframe **fixe** de
34 px (`00856964` reçoit l'échelle 1,0 du sprite ; la bulle mesure 57 px de
canevas pour un module de 60). Un monde plus grand fait donc grossir l'habitat
sans écarter la pastille : elle se lit plus bas.

`h` ne peut pas rattraper cet écart sans sortir de la mesure ; il faudrait le
zoom ou `REFERENCE_HEIGHT` (`loading.rs`, hors périmètre).

## 4. Angles clos par ce lot

- **C** — `rect.y` : désassemblage complet de `0070bdd0`
  (`60bdd0`–`60c490`) ; `add x3, sp, #0x60` (`60c0dc`) et `ldr w8, [sp, #0x64]`
  (`60c39c`) sont les seuls accès au créneau, aucun écrivain. Aucune métrique
  latine sous −40.
- **D** — les deux décalages de fmodule sont appliqués (`Painter::frame`,
  `delta[i] × item.scale[i]`) : bulle `(−29, −30)`, pièce `(−18, −19)`.
- **E** — un seul `fadd` dans `0070d28c` (ELF `60d350`), aucun second terme.

## 5. Fichiers touchés

- `crates/reborn-app/src/loading/village.rs` : `BADGE_LABEL_HEIGHT = -90.5`,
  documentation de la mesure, test neuf
  `the_label_height_follows_the_measured_badge_lattice`, deux tests mis à jour.
- `research/166-pastille-position-6.md`, ce fichier.

## 6. Commandes lancées

```bash
cargo test --locked -p reborn-app loading::village   # 58 passés, 0 échec
./dev check                                          # voir ci-dessous
```

## 7. UNKNOWNS à ajouter par l'intégrateur

1. **Écart d'échelle du monde** : le client rend à `zoom / 640 = 3,44·10⁻³` px
   par maille et par px de canevas, l'original à `1,884 / 600 = 3,14·10⁻³`
   (mesure sur `screenshot-2026-12-26_22-03-58`, 8 pastilles, ±0,012). Cause
   probable du « encore trop bas » ; corriger touche `REFERENCE_HEIGHT`
   (`loading.rs`) ou le zoom d'intro (`village.rs` l. 80).
2. **`h` par habitat** : les résidus de la mesure sont tous du même signe et
   vont jusqu'à 6 mailles ; `0070bdd0` lit la police de l'étiquette du modèle
   (`def+0xb8`, `def+0x12c`), dont `y(k = 1)` va de −8 à −40. Une constante
   unique ne peut pas être exacte pour les huit habitats.
3. **`rect.y`** : pile non initialisée de `0070bdd0` (`sp + 0x64`), aucun
   écrivain dans toute la fonction ; valeur non mesurable.

## 8. Jalon pour le propriétaire

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

La pastille se pose 2,5 px plus haut qu'au lot 163 (34 px d'aframe + 90,5 px de
hauteur d'étiquette à l'échelle 1, 88,45 px en boutique). Si elle est **encore**
trop basse, ce n'est plus `h` qu'il faut toucher : c'est le zoom du monde
(9,5 %, §3) — un lot séparé, sur `loading.rs` / le zoom d'intro.

## 9. Retour propriétaire après `94ec21e` (30 décembre)

> « 94ec21e est toujours trop bas »

`h = −90,5` a déplacé la pastille de 2,5 px : insuffisant, comme le lot le
prévoyait. Le relais conclut que `h` n'est plus le levier : l'écart vient de
l'**échelle du monde** (9,5 %, §7.1), la pastille restant à l'échelle fixe 1,0
et son aframe à 34 px. Piste pour la suite : `REFERENCE_HEIGHT` /
`crates/reborn-app/src/loading.rs` et le zoom d'intro (`village.rs` l. 80), plus
`h` par habitat (§7.2). Lot non ouvert : pause demandée par le propriétaire.
