# Consigne · lot `levelup-recompenses-2` — finir les récompenses du niveau 2

Worktree `agent/levelup-recompenses-2`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-levelup-recompenses.md` et
`research/138-levelup-recompenses.md` (le lot précédent, fusionné : les
récompenses et les déblocages sont dessinés), puis `relais-levelup-ui-2.md` et
`research/132-levelup-ui-2.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## État de départ

Le lot `levelup-recompenses` a livré : ancrage du panneau sur son fond
(déplacement des enfants, y compris les zones de clic), **fiches 27–31 = deux
récompenses puis trois déblocages**, **bandeau 61**, la **fiche 25 hors écran**
(ancrage), 11 tests. Le propriétaire n'a **pas encore jugé** ce rendu.

Le lot précédent (`levelup-ui-2`) avait signalé la mise en page « pas bien
disposée » : c'est le point à reprendre si le propriétaire le confirme.

## Ce qui reste ouvert (dit par le lot lui-même, proposition U038)

- la correspondance exacte des polices `+28d8` et `+28e8` avec les atlas locaux
  (le panneau utilise le rendu texte existant du HUD) ;
- **`006aea64`** n'est couvert que pour le profil neuf : à étendre aux profils
  avec promotions et modèles acquis ;
- **`005e0850`** pour les autres effectifs et les paliers `+b08` non nuls ;
- **`+954`** pour les callbacks au-delà du niveau 2 ;
- le parcours manuel complet et **la fermeture** du panneau restent à valider.

## Ce qu'il faut faire

1. **Demande au propriétaire ce qui ne va pas** s'il a pu juger : mets en tête de
   ton relais la liste de ce que tu as constaté, pour qu'il n'ait qu'à cocher.
2. Reprends **la mise en page** (ancrages, centrage, ordre des fiches 27–31,
   position du bandeau 61) et compare-la au binaire, fiche par fiche.
3. Étends le modèle (`006aea64`, `005e0850`, `+b08`, `+954`) hors du profil neuf
   si la source le permet.
4. Ajoute les tests déterministes correspondants.

⚠️ Une valeur sans source = pas de code + entrée `UNKNOWNS`.

## Outils

```bash
python3 tools/cases.py --addr 0x5e0850 --show --lines 120
python3 tools/cases.py --addr 0x6aea64 --show
python3 tools/resumes.py --query récompense
python3 tools/correspondance.py --lookup 0x6aea64
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).
⚠️ `/tmp` est un tmpfs de 7,5 Go : vérifie l'espace, supprime ta copie après.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/level_up.rs`,
`crates/reborn-app/src/loading/hud.rs`,
`research/141-levelup-recompenses-2.md`,
`docs/progress/relais-levelup-recompenses-2.md`.

**Interdits** : `loading/intro.rs`, `village.rs`, `walkers.rs`, `birds.rs`,
`market.rs`, `coin_price.rs`, `companion.rs`, `quest.rs`,
`crates/reborn-core/src/{tutorial,quests,village,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
jusqu'à la montée de niveau.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Note `research/141-levelup-recompenses-2.md`, fichier de progression. Commits
par responsabilité. **Ne pousse pas, ne fusionne pas** : termine par le **SHA
complet** (`git rev-parse HEAD`), le résultat de `./dev check`,
`git log --oneline main..HEAD` et la **commande de lancement du jeu** recopiée en
clair, avec ce que le propriétaire doit voir.
