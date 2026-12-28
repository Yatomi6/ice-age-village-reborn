# Prompt FreePi — C23 « Dossier Ghidra complet d'un panneau UI »

Tu es l'agent **FreePi** de la tâche C23 (worktree
`agent/dossier-panneau-ui`, branche `agent/dossier-panneau-ui`), sous la
coordination de l'orchestrateur. Tu es l'**opérateur Ghidra exclusif**.
N'intègre pas dans `main`. Ne modifie aucun fichier Rust.

## Précondition

La carte C21 `research/64-ui-panneaux.md` doit être intégrée dans `main`.
Lis-la depuis le worktree. Si elle manque ou si C21 n'est pas intégrée,
arrête-toi et note le blocage sans inventer.

## Mise en place

Le worktree et la branche sont créés par l'orchestrateur avant lancement, sur
le `main` courant (après intégration C21 et C22). Depuis le worktree :

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn-agents/dossier-panneau-ui
bash tools/agent.sh env git status -sb
```

Ne relance pas `tools/agent.sh start`. Préfixe tes commandes par
`bash tools/agent.sh env`. Vérifie `./dev agent conflicts --mine`.

## À lire d'abord

`AGENTS.md`, `docs/orchestration.md`, `docs/prompts/worker.md`,
`docs/progress/tasks/c23-dossier-panneau-ui.md`, `docs/progress/board.md`,
`ROADMAP.md` (§ « Feuille de route UI 1:1 »), `research/64-ui-panneaux.md`
(carte C21, priorité des panneaux), `research/63-hud-code.md` (méthode
détaillée C19 et format des fiches), `docs/progress/decodage-hud.md`
(commandes de reproduction C19), `research/30-interface-1to1.md`,
`tools/ghidra/*.java`.

## Objectif

Produire un **dossier Ghidra complet** pour **un seul panneau UI**, celui qui
ouvre la file 1:1. La carte C21 (`research/64-ui-panneaux.md`) recommande
**P=12 « Menu/pause »** comme premier panneau non-HUD (ouvert par le bouton
Menu du HUD ; clés `MainHelp`, `MainSettings`, `MainAbout`,
`MainPrivacyPolicy`, `MainTermsOfUse`, `MainCustomerSupport` ; hub des écrans
de réglage). C'est la cible retenue. Le HUD `P=0` est déjà couvert par
C19/C20 : ne le reprends pas. Si un fait de C21 contredit ce choix, prends le
premier panneau non-HUD de la liste de priorité C21 et justifie-le au début
de ta synthèse.

Attention pour P=12 : la table de sous-branches est grande (compteur
approximatif dans C21) et certaines chaînes sont partagées avec d'autres
panneaux (P=19, etc.). Borne le dossier : vérifie les bornes de la table,
distingue les chaînes propres à P=12 de celles des queues partagées, et note
ce qui reste hors périmètre. Indique l'identifiant `P`, le rôle retenu et la
raison de ce choix au début de ta synthèse.

1. **Copie Ghidra privée** : ne modifie jamais les projets d'origine dans
   `/home/yatomi/tmp/ghidra_proj_*`. Copie `~/tmp/ghidra_proj_e7` vers une
   copie privée neuve, par exemple
   `/home/yatomi/tmp/ghidra_proj_c23` :
   ```sh
   cp -a /home/yatomi/tmp/ghidra_proj_e7/iav.{gpr,rep} /home/yatomi/tmp/ghidra_proj_c23/
   ```
   Vérifie la base `0x100000` et le binaire
   `/home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so`. Ne jamais ouvrir
   en `-readOnly` un projet que tu dois modifier. Traitements sérialisés.
2. **Découpage ciblé** : pars de la branche d'entrée du panneau identifiée
   par C21, de ses fiches et de ses callbacks. Ghidra peut ne pas reconnaître
   les fonctions du bloc UI fusionné : découpe aux cibles d'appel avec les
   scripts existants ou un script dédié (`tools/ghidra/**` si nécessaire),
   comme en C19. Vérifie les registres/paramètres hérités en assembleur quand
   le décompilateur les omet.
3. **Contenu obligatoire du dossier** dans `research/66-panneau-ui.md` :
   - identifiant `P`, nom d'écran/rôle, adresse(s) Ghidra de la branche
     d'entrée et des sous-fonctions, confiance ;
   - ordre de dessin et pile des panneaux/éléments ;
   - pour chaque élément visible : boîte/rectangle ou formule d'ancrage,
     découpage (clip), condition de visibilité, transition/fondu ;
   - pour chaque texte : indice de fiche, clé `.LANG` (pas le texte
     propriétaire), police/échelle/alignement, couleur/ombre ;
   - ressources : IDs internes de textures/BSPRITE et, seulement si elles
     sont établies, correspondance avec un fichier du cache local ; sinon
     marque « à confirmer » ;
   - boutons : identifiant, rectangle et zone cliquable exacte (marges
     incluses), états survol/appui/focus/relâchement, callback et panneau
     ou écran cible ;
   - transitions, sons/événements associés s'ils sont lus ;
   - liste explicite des inconnues, des valeurs non résolues et de ce qu'il
     faut vérifier à l'exécution par le propriétaire.
   Chaque valeur porte son adresse/provenance et un niveau de confiance
   (élevée/moyenne/basse). Ne mélange pas les adresses ELF et Ghidra :
   `adresse Ghidra = vaddr ELF + 0x100000`.
4. **Sorties brutes hors dépôt** : pseudocode, listings, logs et captures
   Ghidra restent dans `/home/yatomi/tmp/c23/` (ou un dossier privé
   équivalent). Seuls notre synthèse, nos scripts et la note de suivi entrent
   dans Git.

## Périmètre fichiers

Autorisés : `research/66-panneau-ui.md`, `docs/progress/dossier-panneau-ui.md`,
`tools/ghidra/**` (nouveau script seulement si nécessaire).

Interdits : `crates/**`, `docs/prompts/**`, `docs/progress/tasks/**`,
`docs/progress/board.md`, `AGENTS.md`, `PROGRESS.md`, `ROADMAP.md`,
`Cargo.toml`/`Cargo.lock` racine, `.github/`, `tools/check.sh`,
`crates/*/AGENTS.md`, autres `research/**`, assets, captures, sauvegardes,
secrets, projets Ghidra dans le dépôt.

## Concurrence

- Aucun autre agent n'utilise Ghidra pendant cette tâche.
- FreeBuff peut préparer le socle ou implémenter un autre module sans
  toucher à Ghidra ; ne modifie pas ses fichiers.
- N'intègre pas dans `main`.

## Tests et remise

- `bash tools/agent.sh env ./dev agent check` doit rester vert (docs/tools
  seulement, aucun Rust modifié).
- `git status -sb` propre : aucun pseudocode, PNG, projet Ghidra ou fichier
  propriétaire dans le dépôt.
- Commits courts par responsabilité (script, dossier, note).
- Termine par `./dev agent finish` et communique le **SHA complet**, l'ID et
  le nom du panneau retenus, les chemins touchés, les commandes Ghidra
  exécutées, les limites et les points à vérifier à l'écran.
