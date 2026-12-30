# Relais `connexion-ecrans` — écrans de connexion avant P55

Consigne : [`docs/prompts/relais-connexion-ecrans.md`](../prompts/relais-connexion-ecrans.md).
Note de recherche : [`research/123-connexion-ecrans.md`](../../research/123-connexion-ecrans.md).
Aucune vérification visuelle : aucune capture, le propriétaire juge l'écran.

Un seul point : manque-t-il un écran ou une boîte de connexion entre le
lancement et le début du tutoriel (P55) ?

## Résultat

**Rien ne manque au client** : le lancement original n'affiche aucun écran ni
aucune boîte de connexion avant le village, donc avant P55.

- `FUN_004a5568` aiguille toujours les **onze** écrans (table ELF `0x15589cc`,
  trampolines `3a558c..3a55b8`). Aucun état supplémentaire.
- **Un seul test réseau** dans la séquence : `isInternetConnectionPresent()`
  (PLT `2be160`) à ELF `3a8f44`, dans le handler de l'écran 5 (`004a8524`).
- **Hors ligne** : la branche `3a90b4` pose `d16=1`, `ee1=0`, `d88=0`, `d80=0`,
  ferme le panneau 42 s'il était ouvert, et **n'ouvre rien**. Le sous-état
  passe à `-1` ; le bloc `3a8778` pose `d78=7`, `d74=1`, `d10=3`, `d14=1` →
  écran 3 → écran 7 (village) par `FUN_004bf8a0`. Trajet identique en ligne.
  C'est la branche « hors ligne » de U028, désormais tranchée : elle **ne
  contient aucun appel à `0048c6b4`** et ne montre rien.
- **Les boîtes de connexion que l'état 5 contient sont inatteignables** :
  panneau 39 « Quitter / Réessayer » + texte `MessageConnectionPrompt`
  (section 367) dessiné par `FUN_005f4b2c`, cas écran 5 / mode 4, uniquement
  quand le panneau 39 est ouvert ; panneau 40 « OK » ; panneau 42
  « Téléchargement ». Relevé exhaustif des écritures de `UI+0xed4` : les
  valeurs `2, 4, 5, 10, 11` ne sont **jamais** écrites, donc les sous-états
  `6, 7, 8` (qui ouvrent 39 et 40) le sont seulement depuis des blocs morts.
  Seule chaîne atteignable : `0xc` → `9` → `-1`.
- **Aucune clé `.LANG` de connexion n'est citée par un handler du lancement** :
  balayage des 82 clés concernées du cache (lues par identifiant) et de leurs
  xréfs `adrp`+`add` ; les trois seules références proches sont dans les
  écrans 10 et 11 (`3b242c`, `3b279c`, `3b2b1c`), demandés hors lancement
  (`004e5e38`, `00638da0`).
- **Aucun écran de compte** : panneau 45 (SNS/Facebook) ouvert par
  `004c8f80`, `00635b58`, `00636a60` ; panneau 18 (Gameloft Connect) par
  `004cc6a4` (callback HUD). Aucun n'est un handler du lancement.

## Fichiers modifiés

- `research/123-connexion-ecrans.md` (nouveau) — la note complète.
- ce fichier.

**Aucun fichier de code modifié** : rien à ajouter au client, et la règle
« on n'invente rien » interdit d'ajouter un écran dont l'original n'a pas la
trace.

## Commandes lancées

```bash
# tables d'aiguillage (écrans 1..11 et sous-états de l'état 5)
python3 - <<'PY'   # voir research/123 §5
PY
llvm-objdump -d --no-show-raw-insn \
  --start-address=0x3a8524 --stop-address=0x3a9268 \
  ~/apks/iav_work/lib/arm64-v8a/libiceage.so
llvm-objdump -d --no-show-raw-insn ~/apks/iav_work/lib/arm64-v8a/libiceage.so \
  | grep 'isInternetConnectionPresent'
./dev check
```

## Ce qui reste non vérifié

- Aucun rendu à l'écran : ni le texte `MessageUpdateCheck` (mode 2 de
  `FUN_005f4b2c`, seul texte affiché pendant l'état 5), ni le retour au
  village. Le propriétaire juge.
- Les handlers des écrans 2, 3, 4, 5, 6 et une partie des écrans 8..11 ne
  sont pas dans le dump `~/tmp/reborn-exports/all.txt` (trou
  `0x4a7780..0x4b4aac`) : tout vient du désassemblage de la copie locale de
  `libiceage.so` (SHA-256 `4b3b34…d037`, la même que research 76).
- La clé de configuration LiveOps comparée à `none` / `optional` / `required`
  (bloc `3a8a4c`) n'est pas identifiée.

## Inconnues restantes (entrées `UNKNOWNS` proposées)

- **U014** (inchangée) : le client ne dessine pas l'état 5.
- **U028** (inchangée) : le trajet prouvé s'arrête à l'écran 7 ; aucun des
  handlers du lancement n'appelle `0048c6b4`.
- **U031** (proposée) : `MainConnect` (section 19) et `MainLiveOpsNotConnect2`
  (section 166) n'ont aucune référence dans `libiceage.so` — aucun écran de
  cette version ne les affiche.
- **U032** (proposée) : clé du réglage LiveOps qui décide de la mise à jour
  obligatoire (`UI+0xee0` / `UI+0xee1`) dans le bloc `3a8e10`.

## Commande de lancement pour le propriétaire

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Ce qu'il doit voir : le logo, puis **directement** le dialogue P55
(`Dialog_NewStoryDialog_1_1`), sans aucun écran de connexion, sans choix de
compte, sans boîte « pas de réseau » — conforme à l'original, qui n'en montre
aucun avant le village.
