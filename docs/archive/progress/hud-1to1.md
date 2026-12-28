# C27 — HUD du village 1:1 : dossier Ghidra complet (P=0)

Branche `agent/hud-1to1`, base `051b089`. Périmètre : cette note et
[68-hud-1to1.md](../../../research/68-hud-1to1.md). Aucun fichier Rust, aucun
script Ghidra ajouté, aucune capture ni actif dans Git.

## Résultat

- Les **fiches `P=0` sont extraites** : elles sont stockées dans l'asset
  APK `19` (AuroraX, 113 entrées) en blocs **LZMA1** par panneau. Bloc
  `P=0` : clé `0x5d` (lc 3, lp 0, pb 2), 6568 octets décompressés,
  **137 fiches** lues par le chargeur `4c135c`.
- Format de fiche décodé (13 champs `i16` utiles : type, id, x, y, k,
  sprite/largeur, frame/hauteur, animation, handler, visibilité, variante
  et drapeaux d'échelle) et **table brute** hors dépôt
  (`/home/yatomi/tmp/c27/p0_records.txt`).
- **Repère** : coordonnées **logiques** hauteur 640, largeur
  `W_écran × 640 / H_écran` (1024 pour 1168×730, 1150 pour 938×522, 1138
  pour 1280×720) ; conversion `× H_écran/640` sur les deux axes
  (`743f98`, `74409c`, `73f004`, `4c135c`). Les pourcentages de
  `HudLayout::new` ne correspondent à rien.
- **Ressource** : sprite `4` = `24_004` (`~/iav-cache/meta/24_004.bin`,
  `textures/24_004.png`), prouvé par les bornes de frames (barre XP
  208×33, icônes d'action 99×88, variantes 313…318, barres 57 de haut).
- **Colonne d'actions** : ordre Shop, Breeding, Collection, Social, Menu ;
  clip 57 `(849,99) 102×458`, icônes `99×88`, libellés `82×19`.
- **Écart tranché** : la géométrie et les clés `.LANG` des cas donnent
  `83 ↔ Collection`, `85 ↔ Breeding`, `87 ↔ Shop` (C19 proposait l'autre
  appariement) ; à confirmer d'un clic à l'écran.
- **zoom ±, plein écran, pied XP, infobulle** : absents de `P=0` (aucune
  fiche, aucune branche).
- Écarts détaillés client ↔ original : §11 de 68.

## Commandes exécutées (copie privée `~/tmp/ghidra_proj_c27`)

```bash
mkdir -p ~/tmp/ghidra_proj_c27 ~/tmp/c27
cp -a ~/tmp/ghidra_proj_e7/iav.{gpr,rep} ~/tmp/ghidra_proj_c27/
rungh() { bash tools/agent.sh env "$HOME/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless" \
  ~/tmp/ghidra_proj_c27 iav -process libiceage.so -noanalysis \
  -scriptPath "$PWD/tools/ghidra" -postScript "$@"; }
rungh DecompAt.java 4c135c 49f9fc 49fd9c 4a2a98 4a25d8 4a2644 4a275c 4a28a4 4a29f4
rungh DecompAt.java 54313c 49fc18
rungh DecompXrefs.java -n1986954 -n1986958 -n198695c -n1986960
rungh UiSlice.java ~/tmp/c27/slices/p0.txt 5614fc-561aac
```

Le décodage des blocs et l'extraction des 137 fiches se font hors dépôt en
Python (`~/tmp/c27/panels.py` + module `lzma` standard) ; la table des
sous-bras `P=0` a été relue à `155a888`, `155a974`, `155a9cc` et les clés
`.LANG` des cinq cas d'action relues à `499260`, `4993e4`, `499c18`,
`49b64c`, `49b7ec`.

## Vérifications

- `bash tools/agent.sh env ./dev agent check` : voir ci-dessous.
- `git status -sb` : seuls `research/68-hud-1to1.md` et cette note.
- Aucun fichier propriétaire (données brutes, PNG, `.LANG`, projet Ghidra)
  dans le dépôt ; seules des constantes de layout et des noms de clés sont
  cités.

## Limites

- Validation **statique** uniquement (pas d'exécution du moteur ARM64).
- Ancrage à droite (`Δ = largeur_logique − 960`) déduit de deux captures
  (1168×730, 938×522), confiance moyenne.
- Appariement bouton ↔ callback : conflit résiduel avec C19 (voir §8).
- Fiches `92` (6e icône hors cadre) et `39` (GOALS animé) non
  identifiées.
- Sprites `200/201/202/500/501/903` non rapprochés d'un fichier du cache.

## Prochaine action

C28 peut réécrire `HudLayout` sur les tables du §4/§6 de 68 (repère
logique, sprite `24_004`, 5 actions dans l'ordre Shop/Breeding/
Collection/Social/Menu) puis comparer le rendu aux captures locales
(#1, #5, #21) et trancher l'appariement des callbacks par capture.
