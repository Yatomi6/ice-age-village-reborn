# Prompt Codex — C19 « Décodage Ghidra des fonctions du HUD original »

Tu es l'agent **Codex** de la tâche C19 (worktree `agent/decodage-hud`,
branche `agent/decodage-hud`), sous la coordination de l'orchestrateur.
N'intègre pas dans `main`. Tâche **Ghidra uniquement** : ne modifie aucun
fichier Rust, aucune capture, aucun asset.

## À lire d'abord

`AGENTS.md`, `docs/orchestration.md`, `docs/prompts/worker.md`,
`docs/progress/tasks/c19-decodage-hud.md`, `docs/progress/board.md`,
`research/30-interface-1to1.md` (§2 limite du bloc UI, §3 gestionnaire de
panneaux, §5 mesures HUD), `research/58-references-originales.md`,
`docs/design/ui-reborn.md` (§4.1 HUD), `docs/design/ui-reborn-controle-captures.md`
(R20), `crates/reborn-app/src/ui_reborn.rs` (lecture seule du `HudLayout`
actuel), et les scripts `tools/ghidra/*.java` (style des scripts existants).
Vérifie `git status -sb` et `./dev agent conflicts --mine`.

## Accès Ghidra (exclusif)

Aucune autre session Ghidra ne tourne. **Ne jamais ouvrir en `-readOnly` un
projet que tu dois modifier.** Ne touche jamais aux projets d'origine dans
`/home/yatomi/tmp/ghidra_proj_*` : copie d'abord un projet existant vers une
copie privée hors dépôt, par exemple :

```sh
mkdir -p /home/yatomi/tmp/ghidra_proj_c19
cp -a /home/yatomi/tmp/ghidra_proj_e7/. /home/yatomi/tmp/ghidra_proj_c19/
/home/yatomi/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless \
  /home/yatomi/tmp/ghidra_proj_c19 iav -process libiceage.so -noanalysis \
  -scriptPath tools/ghidra -postScript Info.java
```

Vérifie que le projet s'ouvre, que la base d'image est `0x100000` et que
`libiceage.so` est bien la cible (source :
`/home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so`). Si aucun projet ne
s'ouvre ou si le binaire manque, documente le blocage exact et arrête-toi sans
inventer.

## Objectif

1. Recréer les fonctions du bloc UI fusionné : FDE unique
   `0x45e820..0x4de9fc` (ELF), `0x55e820..0x5de9fc` (Ghidra, base `0x100000`).
   Les xréfs UI pertinentes tombent dans cette zone sans fonction créée. Écris
   si besoin un script Ghidra (`tools/ghidra/**`) qui crée/désassemble les
   fonctions aux points d'entrée (cibles d'appels, xréfs de chaînes) puis
   décompile. Documente la méthode exacte et les limites.
2. Identifier les fonctions du HUD du village à partir des chaînes `.LANG` et
   des noms de textures/BSPRITE, ainsi que des adresses déjà connues
   (`0x599260`, `0x5a4ba8`, `0x5b9ea4`, `0x4bcc38`, etc.) :
   - barre supérieure (nom, niveau, avatar, VIP) ;
   - pastilles pièces et glands, boutons `+` ;
   - bouton menu et boutons GOALS + badge, STUFF ;
   - colonne d'actions droite (shop, nursery, collection, amis, options) ;
   - zoom ±, plein écran, pied XP ;
   - indices d'affichage, badges, tooltips, survol/appui/focus, hitboxes et
     callbacks associés.
3. Pour chaque fonction utile, extrais et consigne dans `research/63-hud-code.md` :
   adresse Ghidra, paramètres/structures lues, rectangles et ancrages,
   couleurs, IDs de textures/BSPRITE, tailles/échelles de police, marges,
   ordre de dessin, hitboxes, conditions d'affichage et d'état. Chaque valeur
   porte sa provenance (fonction/adresse, offset, chaîne `.LANG`, table,
   capture) et une confiance (élevée/moyenne/basse). Ne mélange pas les
   adresses ELF et Ghidra : rappelle `adresse Ghidra = vaddr ELF + 0x100000`.
4. Fais une synthèse actionnable pour l'implémentation : tableau
   élément HUD → fonction(s) → constantes/boîtes → texture/police → priorité,
   et liste explicite des fonctions/zones non attribuées avec la raison.
5. Consigne commandes, scripts, résultats, tests/limites dans
   `docs/progress/decodage-hud.md`.

N'invente aucune valeur : si une constante n'est pas lisible dans le code,
marque-la « à confirmer » et indique la capture ou l'expérience qui permettrait
de la trancher. Ne recopie aucun contenu propriétaire (textes `.LANG`, images)
dans le dépôt : seules les clés, adresses et valeurs de layout/mesures sont
documentées.

## Concurrence à respecter

- FreeBuff C6 (UI VIP) et C5 (reprise) travaillent sur `crates/reborn-app/**` ;
  n'y touche pas.
- FreePi R21 travaille sur `tools/ui_hud_measure.py` et docs de mesure ; ne
  modifie pas ces fichiers.
- Aucun autre agent n'utilise Ghidra ; tu en as l'exclusivité pendant C19.

## Périmètre fichiers

Autorisés : `research/63-hud-code.md`, `docs/progress/decodage-hud.md`,
`tools/ghidra/**` (nouveaux scripts uniquement si nécessaires).

Interdits : `crates/**`, `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
`docs/progress/board.md`, autres docs/tools, assets, captures, sauvegardes,
secrets, projets Ghidra (`.gpr`, bases) dans le dépôt.

## Tests et remise

- `bash tools/agent.sh env ./dev agent check` (doit rester vert ; aucun Rust
  modifié).
- Vérifie `git status -sb` : aucun projet Ghidra, PNG ou fichier propriétaire
  dans le dépôt.
- Commits courts par responsabilité. Termine par `./dev agent finish` et donne
  le SHA complet, les chemins touchés, les commandes/scripts Ghidra exécutés,
  les limites et les fonctions restant à confirmer.
