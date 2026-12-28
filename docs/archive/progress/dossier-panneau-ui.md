# C23 — Transmission du 27 décembre 2026

Branche `agent/dossier-panneau-ui`, base
`3c17d552f17b74166406807a838c972d47f05204`. Périmètre : cette note,
[l'étude](../../../research/66-panneau-ui.md) et deux scripts de lecture
(`tools/ghidra/UiTable.java`, `tools/ghidra/Asm.java`). **Aucun fichier Rust
modifié**, aucun asset, aucune capture, aucun projet Ghidra dans le dépôt.

## Panneau retenu

**P=12 « Menu / pause »** (recommandation C21, non contredite) : ouvert par
le bouton Menu du HUD (`49e3a4` → `497640(UI,0x0c,0,1)`), fermé par
`4bcc38(UI,0x0c,0)`. Hub des réglages (`MainSettings`, `MainHelp`,
`MainAbout`, `MainPrivacyPolicy`, `MainTermsOfUse`, `MainCustomerSupport`,
`MainAccount_Deletion`, `MessageDidomigate_Title`, `DLC`,
`MessageDisclaimer_CookiesPolicy`) et console de debug cachée.

## Reproduction

Projet privé neuf (jamais les projets d'origine) :

```bash
umask 077
mkdir -p /home/yatomi/tmp/c23 /home/yatomi/tmp/ghidra_proj_c23
cp -a /home/yatomi/tmp/ghidra_proj_e7/iav.{gpr,rep} /home/yatomi/tmp/ghidra_proj_c23/
sha256sum /home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so
d=/home/yatomi/tmp/ghidra_proj_c23
rungh() {
  bash tools/agent.sh env "$HOME/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless" \
    "$d" iav -process libiceage.so -noanalysis -scriptPath "$PWD/tools/ghidra" -postScript "$@"
}
rungh Info.java 55e820 562200 1659640 165a528
rungh UiTable.java /home/yatomi/tmp/c23/18-table-debug.txt 165a260 26
rungh Asm.java /home/yatomi/tmp/c23/05-normal-switch.txt 566240-5662d0 55e820-55e870
rungh UiSlice.java /home/yatomi/tmp/c23/09-arms-decomp.txt \
  56628c-566330 58f420-58f510 58f518-58f550 58f554-58f650 58f658-58f768 \
  58f76c-58f86c 58f870-58f970 58f974-58fa74 58fa78-58fb78
rungh DecompAt.java 55328c 5e0850 497640 543028 5e0050 792d90 49ea08 49e3a4 \
  52694c 52229c 4c97bc 4cbf70 4e3c54 5f1340 82582c 825ac8 646394 4db290 6563b4 53f500
rungh DecompXrefs.java -n165a2c8 -n165a260 -n165a528
```

Les autres passes (listings des bras de texte, des callbacks, tables,
`ListFns`) sont détaillées dans
[la section Provenance de l'étude](../../../research/66-panneau-ui.md#11-provenance).

## Résultats et vérifications

- `Info.java` confirme la base `0x100000` et le binaire
  `libiceage.so` SHA-256
  `4b3b342b8ac7350ce78d8792362a09612e9d563811ea0a4fa003cbbe7f94d037`.
- **Correction C21** : P=12 n'a pas ~200 bras mais **deux** tables bornées,
  `165a2c8` (11 entrées, `i` 27…37, mode normal) et `165a260` (26 entrées,
  `i` 27…52, mode debug `UI+1200f`). La table `165a528` n'a aucune xréf.
- Cadre de dessin (`55e500`), formule de position `X = x + (L>>1)`,
  `Y = T + (H>>1) + Y3(12,i)`, ordre des fiches par indice croissant,
  fondu `UI+8f4 = 2` : documentés avec adresses.
- 11 libellés de texte (clés `.LANG`, polices `0x51a/0x51b/0x51c/0x51f`,
  alignement 3, alpha 255, ombre +1/+1 à 85) et 26 libellés de debug.
- 14 boutons liés (callbacks, cibles P=15/16/17/25/34/41, sons), conditions
  de visibilité (fiches 5, 7, 14, 15, 16, 17, 19), hitbox bouton
  `[a−2,a+w+2]×[b−2,b+h+2]` et zones tactiles de texte (`5f1340`/`82582c`).
- `bash tools/agent.sh env ./dev agent check` exécuté avant remise (voir
  journal de la session) : voir résultat ci-dessous.

## Limites

- **Validation statique uniquement** : aucune capture, aucun point d'arrêt,
  aucun émulateur. Les positions, tailles, clés affichées et identifiants de
  sprites vivent dans les **données de panneau** (`UI+1190[12]`,
  `UI+11b0[12]`), chargées depuis le cache local : le dossier donne les
  formules et les clés du code, pas les rectangles absolus.
- Appariement bouton ↔ libellé : confirmé pour 27/5, 28/6, 32/7 ; sémantique
  (confiance moyenne) pour les autres.
- Correspondance polices `0x51a/0x51b/0x51c/0x51f` et sprites de boutons vers
  des fichiers du cache : non établie (« à confirmer »).
- Durée du fondu (`DAT_165ba00`, nul dans le fichier) et activation de
  `UI+1200f = 1` non résolues.
- Panneaux cibles (P=15/16/17, 25, 34, 41) hors périmètre.

## Prochaine vérification

1. Relever à l'exécution les fiches de P=12 (`UI+11b0[12]`, `UI+1190[12]`) :
   nombre, type, `x/y/L/H`, clés, `+0x12/+0x14/+0x1a/+0x1c/+0x2e`.
2. Capturer le menu ouvert (menu principal et pause) et comparer libellés,
   polices et positions avec les fiches 27…37.
3. Tester chaque bouton (retour, réglages, support, aide, consentement, DLC,
   à propos, politique de confidentialité, conditions, cookies) hors-ligne et
   en ligne, et mesurer la durée du fondu d'ouverture.
4. Confirmer sur capture si les libellés de texte sont cliquables
   (`fiche[0x1a]`).

## Concurrence et remise

`./dev agent conflicts --mine` signale un chevauchement annoncé sur
`crates/reborn-app/src/main.rs` avec `agent/menu-pause` ; ce lot ne touche
aucun fichier Rust.

- Base de comparaison de l'outil : `d29b0b097aa84c508cb8f26526f26417960fedd5`
  (merge-base avec `agent/menu-pause`) ; `main.rs` y a évolué côté `main`
  depuis, d'où le faux positif hérité de C19.
- Contrôle direct : `git diff --exit-code 3c17d55 HEAD --
  crates/reborn-app/src/main.rs` réussit ; les trois commits du lot ne
  touchent que `tools/ghidra/Asm.java`, `tools/ghidra/UiTable.java`,
  `research/66-panneau-ui.md`, `docs/progress/dossier-panneau-ui.md`.
- `./dev agent finish` s'arrête donc sur « Coordinate overlapping files
  before handoff » avant de lancer `tools/check.sh`. La vérification a été
  faite séparément : `bash tools/agent.sh env ./dev agent check` sort en 0
  (142 tests Python OK, tests Rust sans échec, avertissements Clippy
  existants sur `crates/reborn-app/src/main.rs` uniquement).
- L'orchestrateur doit relire ces quatre chemins et intégrer la branche
  (`./dev agent integrate dossier-panneau-ui <SHA>`).
