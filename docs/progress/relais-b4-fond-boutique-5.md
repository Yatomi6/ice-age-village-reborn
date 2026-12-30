# Relais B4 — décor périphérique de la boutique

## Résultat

Le travail reste bloqué sur l'identification du ciel variable, du nuage et de la bordure enneigée/rocheuse vus dans la capture Waydroid. Les fonctions demandées (`00494228`, `004cff30`, `004d0208`, `00497640`, et l'autre appelant `0051ad10`) initialisent ou sélectionnent P19 ; elles ne peignent pas ces éléments. Le vrai chemin de dessin (`0052adb0`) saute le terrain/parcelles en boutique puis peint l'eau `58_006` frame 32 via `0052b70c`. Le client suit déjà ces passes ; aucun calque n'a été inventé ni ajouté à `village.rs`.

## Pixels obtenus / attendus

| Zone | Attendu d'après le dump et les tables | Mesuré dans la capture originale, d'après [198](../../research/198-b4-fond-boutique-mesure.md) |
|---|---|---|
| Ciel | Effacement uniforme RGB `(41, 173, 255)` jusqu'au coin d'eau `y=327` logique ; pas d'asset identifié par les fonctions étudiées. | À `x=50` : RGB `(42,163,229)` à `y=0`, puis `(103,204,237)` à `y=250`; nuage à `(1800,400)`. Origine du décor inconnue. |
| Eau | `58_006` sprite 606, animation 2 frame 32 ; origine `y=327` logique, soit `535,46` px à l'échelle mesurée. | Transition vers l'eau vers `y≈520–540`; visible jusqu'à `y≈950`, avec des marges d'environ `168/181` px. |
| Bas | La boucle d'eau se poursuit ; les couches de terrain et de parcelles sont sautées. Les objets de la liste triée restent soumis au rendu natif. | Neige/rochers dès `y≈990`; aucun asset ni passe ne permet encore d'en attribuer les pixels. |
| P19 | Cadre de conception `924 × 555`, origine `(14,57)` sur la référence `960 × 640`. | `1048/640 = 1,6375`; largeur logique active `1863 × 640/1048 ≈ 1137,71` (≈1138); cadre projeté `1513,05 × 908,81` px, haut à `y≈93,34`. Cohérent avec la mesure à ±15 px. |

Le client conserve donc l'aperçu P19, l'eau animée et les couches connues. Il n'a pas été relancé pour une comparaison de capture dans ce lot ; l'essai visuel du propriétaire reste nécessaire et devra constater explicitement l'écart de ciel/bordure avant de déclarer B4 terminé.

## Changements et validation

- Note de recherche : [205](../../research/205-b4-fond-boutique-5.md). `village.rs` inchangé : l'APK saute ces boucles en boutique, et aucune source ne justifie une passe supplémentaire.
- Inconnue à ajouter par l'intégrateur : **U045 — Boutique / décor périphérique**. Identifier la source et les assets du ciel non uniforme, du nuage et de la bordure neige/rochers de la capture Waydroid, en expliquant la différence avec le clear uniforme `0073f208` et le rendu boutique de `0052adb0`. Preuve attendue : branche et asset de l'APK, puis comparaison propriétaire. Ne pas réutiliser U044, déjà affecté à la caméra du tutoriel.
- `cargo test --locked -p reborn-app loading::village` : 70 passés, 0 échec.
- `./dev check` : à exécuter une seule fois après ce commit ; résultat à consigner à la livraison.
- Aucun asset, texte `.LANG`, capture ou autre donnée propriétaire ajouté au dépôt. `UNKNOWNS.md`, `PROGRESS.md` et le tableau de bord restent inchangés, comme l'exige le périmètre du relais.

## Essai propriétaire

Depuis la racine du worktree :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Le client doit afficher l'aperçu P19, son eau pavée animée, le ciel bleu uniforme du clear source et les objets de scène déjà chargés. Cet essai ne doit pas être présenté comme une validation de la capture originale : le ciel variable, le nuage et la bordure mesurée restent non reproduits et non sourcés.