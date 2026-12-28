# C19 — Transmission du 27 décembre 2026

Branche `agent/decodage-hud`, base `8e551eddaf6a0e87f265d3b5c6897e17bee5eaa1`.
Périmètre limité à cette note, [l'étude](../../../research/63-hud-code.md)
et [HudFlow.java](../../../tools/ghidra/HudFlow.java). Aucun changement client,
aucune capture, aucun actif, aucune intégration sur main.

## Reproduction

`git status -sb`, `./dev agent status`, `./dev agent conflicts --mine`
au départ. Le chevauchement annoncé sur main.rs est hors périmètre.
Projet iav de e7 copié par `cp -a` (iav.gpr, iav.rep seulement) dans
`~/tmp/ghidra_proj_c19`, avec copies fraîches dans clean puis final pour
éviter les découpages exploratoires. Copies modifiables, traitements
sérialisés. SHA-256 du fichier et métadonnée Ghidra identiques,
`4b3b342b8ac7350ce78d8792362a09612e9d563811ea0a4fa003cbbe7f94d037`.
Recette consolidée des passes utiles, dans un nouveau dossier privé.
Les journaux contiennent du désassemblage et restent hors Git.

```bash
umask 077
sha256sum ~/apks/iav_work/lib/arm64-v8a/libiceage.so
d=$(mktemp -d "$HOME/tmp/ghidra_proj_c19.XXXXXXXX")
cp -a ~/tmp/ghidra_proj_e7/iav.{gpr,rep} "$d/"
rungh() {
  bash tools/agent.sh env "$HOME/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless" \
    "$d" iav -process libiceage.so -noanalysis -scriptPath "$PWD/tools/ghidra" -postScript "$@"
}
rungh Info.java 55e820 599260 -postScript ListFns.java 55e820 5de9fc \
  -postScript FindStr.java MessageHUD MainCollectButton \
  -postScript DecompAt.java 4bcc38 55e820 > "$d/initial" 2>&1
rungh HudFlow.java \
  56156c-5615ec 59a738-59a7a8 59abb8-59ac0c 59a844-59a878 \
  59ac10-59ae58 59a87c-59ab34 59a65c-59a6c4 59b140-59b278 \
  599cb0-599e08 599174-5992f4 5992f8-599440 599b2c-599c74 \
  59b540-59b6dc 59b6e0-59b87c 5a4a98-5a4c70 59a33c-59a658 > "$d/flow" 2>&1
rungh DecompAt.java 55e500 5f68d0 4db290 73f004 619cb0 542f48 5e0050 5e0300 \
  53f910 792cb4 792cf8 78b9a0 78b638 78b65c 78b8e8 78b62c 54313c 5def8c \
  -postScript FindStr.java HUD. hud. HUD_ hud_ FullScreen ZoomIn ZoomOut \
  -postScript FindStr.java hud.png HUD.png Hud.png HUD.bsprite hud.bsprite vip.png VIP.png \
  > "$d/render" 2>&1
rungh ListFns.java 664800 665600 -postScript DecompXrefs.java -n6649bc -n6647f4 \
  -n55e1c8 -n5e05ac -n55e500 -postScript DecompAt.java 663d7c 6642c0 6649bc \
  664c70 664c94 49d20c 55e1c8 5e05ac 5e0850 5540c4 4cbf70 4e3c54 \
  78b830 78b868 78bbfc 78baac > "$d/input" 2>&1
rungh DecompAt.java 49e3a4 4945ec 4d0708 493fcc 4cc4b8 4e0efc 4e39bc \
  493de0 4e3b1c 4e3858 4cce64 4cc6d0 514f14 5f148c 4e501c 4e5028 \
  4e5034 4e5040 4e504c 4e5058 4954b4 4cfbf8 494228 4cc148 493ebc \
  493f44 4ce0c4 497640 4e590c 6ad3e4 > "$d/callbacks" 2>&1
```

## Résultats et vérifications

- Info confirme libiceage.so à 0x100000. Décompilation monolithique en échec.
  Une cible d'appel reconnue dans la FDE. Après résolution des tables,
  16 découpages décompilés et 8 entrées indirectes recréées hors FDE.
  Les bornes passées sont les adresses inclusives des instructions. Les
  branches sortantes peuvent élargir le résultat du décompilateur.
- Panneau 0, indices des textes, clips, fontes, transitions, boutons,
  callbacks et marges documentés. Les essais exploratoires et leurs
  sorties restent locaux. La validation est statique.
- `bash tools/agent.sh env ./dev agent check` (via tools/check.sh) réussi
  avant documentation. Un passage intermédiaire a détecté le lien vers
  cette note avant sa création. Contrôle relancé avec les deux documents, succès, 142 tests Python,
  tests Rust sans échec, avertissements existants et tests ignorés signalés.
- Suite conseillée pour l'intégrateur après revue du SHA, relever à
  l'exécution les fiches de panneau 0 et les frames associées, puis tester
  les deux modes d'achat sans transaction, les badges, les tiroirs et
  le fondu nom/XP. Zoom, plein écran, avatar, solde par devise et position
  du pied restent à confirmer. Ne pas remplacer les boîtes du client à
  partir des seuls indices de texte.
- Coordination avant remise. `./dev agent conflicts --mine` signale main.rs
  avec menu-pause (base commune d29b0b0) et vip-evenements (e3c2199).
  `tools/infra/agents.py` compare chaque paire depuis sa propre base.
  Les changements de main.rs, dont 2c4a551, précèdent C19.
  `git diff --exit-code 8e551ed -- crates/reborn-app/src/main.rs` réussit.
  Si finish refuse pour ces chemins, l'orchestrateur doit revoir les trois
  seuls chemins du lot et coordonner les branches plus anciennes.
