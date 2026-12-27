#!/usr/bin/env python3
"""Matrice de contrôle visuel captures ↔ écrans UI Reborn (tâche R20).

Lit le dossier des 28 captures originales (hors dépôt, lecture seule) et
produit, pour chaque capture numérotée de `docs/design/inventaire-captures.md` :

- la vérification de présence et de compte des 28 PNG attendus (fichiers
  manquants, captures en trop, noms inattendus) ;
- l'écran / la famille, le module Reborn actuel (`crates/reborn-app/src/*.rs`),
  les raccourcis de `docs/joueur.md`, les états / variantes observés, les
  familles de clés `.LANG` (`tools/ui_reborn_labels.py`) et le statut de
  couverture (`couvert`, `partiel`, `non couvert`, `à confirmer`) ;
- les écrans sans capture (options, succès, carte, tutoriel, survol/appui).

Aucune image n'est copiée ni décodée : le dossier n'est que listé. Sortie
texte / Markdown reproductible (aucun horodatage, aucun tri dépendant du
système de fichiers). Python 3 standard uniquement, aucune dépendance.

Usage :
    python3 tools/ui_capture_matrix.py [DOSSIER_CAPTURES]
    python3 tools/ui_capture_matrix.py --md FILE --json FILE [--strict]
    python3 tools/ui_capture_matrix.py --list-captures
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

DEFAULT_CAPTURE_DIR = Path(
    "/home/yatomi/code/perso/ice-age-village-reborn/screenshots"
)
CAPTURE_DATE = "2026-12-26"
CAPTURE_PATTERN = re.compile(
    r"^screenshot-\d{4}-\d{2}-\d{2}_\d{2}-\d{2}-\d{2}-\d+-default\.png$"
)
EXPECTED_COUNT = 28

# Statuts de couverture (valeurs stables, utilisées dans le JSON et les tests).
COVERED = "couvert"
PARTIAL = "partiel"
UNCOVERED = "non couvert"
TO_CONFIRM = "à confirmer"
STATUSES = (COVERED, PARTIAL, UNCOVERED, TO_CONFIRM)

SOURCES = (
    "docs/design/inventaire-captures.md",
    "docs/design/ui-reborn-ecrans.md",
    "docs/design/ui-reborn-libelles.md",
    "docs/joueur.md",
    "crates/reborn-app/src/*.rs",
)

HUD_SHORTCUTS = (
    "Clic gauche, clic droit+glisser, molette, F, flèches, C, X, Z, S, "
    "P, G, N, O, K, L, M, Échap"
)
SHOP_SHORTCUTS = (
    "P (ouvrir/fermer), ←/→ catégorie, ↑/↓ objet, I fiche, Entrée acheter, "
    "Échap fermer, molette"
)
NURSERY_SHORTCUTS = (
    "N (ouvrir/fermer), ←/→ emplacement, Entrée action, Échap fermer, molette"
)
COLLECTIONS_SHORTCUTS = (
    "O (ouvrir/fermer), ↑/↓ collection, Entrée ouvrir, Échap fermer"
)
DIALOGUE_SHORTCUTS = "Entrée/Espace avancer, Échap fermer"
CONFIRM_SHORTCUTS = "Entrée/Espace = oui, Échap = non"
LOADING_SHORTCUTS = "Entrée ou Espace (écarte le chargement)"
MINIGAME_MENU_SHORTCUTS = (
    "M (ouvrir/fermer), 1 Kung Fu Scrat, 2 Sid's Egg Rescue, Échap/M quitter"
)


def capture_file(hour: str) -> str:
    """Nom de fichier stable d'une capture à partir de son heure `HH:MM:SS`."""
    return (
        f"screenshot-{CAPTURE_DATE}_{hour.replace(':', '-')}-1-default.png"
    )


def _row(
    num: int,
    hour: str,
    screen: str,
    family: str,
    modules: list[str],
    shortcuts: str,
    states: str,
    lang: str,
    status: str,
    check: str,
) -> dict:
    return {
        "num": num,
        "time": hour,
        "file": capture_file(hour),
        "screen": screen,
        "family": family,
        "modules": modules,
        "shortcuts": shortcuts,
        "states": states,
        "lang": lang,
        "status": status,
        "check": check,
        "source": f"{SOURCES[0]} #{num}",
    }


# Catalogue stable des 28 captures : ordre et heures repris de
# `docs/design/inventaire-captures.md`. Les modules cités sont ceux du code
# client au 27 décembre 2026 (branche `agent/controle-captures-ui`) ; un
# module absent est noté `aucun` et justifié dans `check`.
CAPTURES: list[dict] = [
    _row(
        1,
        "22:03:58",
        "Village (hiver, neige)",
        "HUD / village",
        ["ui_reborn::draw_hud", "main.rs (scène)"],
        HUD_SHORTCUTS,
        "HUD complet (neige), badge GOALS 6, STUFF",
        "MessageHUD_*, MessageContextButton*, Achievement_Popup_Complete",
        PARTIAL,
        "barre supérieure et boutons latéraux dessinés ; pastilles de "
        "collecte (`MainCollectButton*`) absentes du code",
    ),
    _row(
        2,
        "22:04:17",
        "Village + fiche de bâtiment",
        "Village / popup contexte",
        ["aucun"],
        "Clic gauche (sélection), X, Z",
        "popup « Longdan Tiger » (Get Companion 70, Move 5,312, Put Away)",
        "MessageContextButtonMove, MessageContextButtonPutAway, "
        "MessageContextButtonBuy",
        UNCOVERED,
        "popup de contexte bâtiment absent : aucune clé MessageContextButton* "
        "utilisée par le code",
    ),
    _row(
        3,
        "22:04:38",
        "Village + tiroir latéral gauche",
        "Village / navigation",
        ["aucun (tiroir)", "ui_reborn::draw_hud"],
        "Clic gauche, C",
        "tiroir 5 icônes (bâtiment, gland, pomme, plante, mammouth) + GOALS",
        "MessageHUD_*, MessageHUD_Tools_*",
        UNCOVERED,
        "tiroir latéral absent du HUD (aucun filtre dessiné)",
    ),
    _row(
        4,
        "22:04:41",
        "Popup quête « GLORIOUS FOOD »",
        "Dialogue / quête",
        ["ui_quests::draw_flow (QuestFlow::Objective)"],
        DIALOGUE_SHORTCUTS,
        "panneau bleu, ligne « 10 / 400 », bouton Skip",
        "Quest_SkipBTN, Quest_Task_*, MessageHUD_Quest",
        PARTIAL,
        "flux d'objectif présent ; bouton Skip masqué tant que SKIP_PRICE "
        "n'est pas décodé (C1 PC-08)",
    ),
    _row(
        5,
        "22:04:52",
        "Village (hiver)",
        "HUD / village",
        ["ui_reborn::draw_hud", "main.rs (scène)"],
        HUD_SHORTCUTS,
        "variante du HUD sans tiroir latéral",
        "MessageHUD_*, Achievement_Popup_Complete",
        PARTIAL,
        "même couverture que #1 (pastilles de collecte absentes)",
    ),
    _row(
        6,
        "22:04:58",
        "STUFF → nouvel onglet",
        "Boutique STUFF",
        ["ui_shop::draw_shop", "ui_shop::draw_store_tabs"],
        SHOP_SHORTCUTS,
        "onglet actif orange, « 104/104 Unlocked », 2 fiches",
        "Mainstore_category_*, Market*",
        COVERED,
        "onglets, compteur Unlocked, fiches et prix dessinés",
    ),
    _row(
        7,
        "22:05:02",
        "STUFF → Decorations",
        "Boutique STUFF",
        ["ui_shop::draw_shop", "ui_shop::draw_store_tabs"],
        SHOP_SHORTCUTS,
        "onglet Decorations actif, « 92/96 Unlocked »",
        "Mainstore_category_decoration, Market*",
        COVERED,
        "même gabarit que #6",
    ),
    _row(
        8,
        "22:05:11",
        "STUFF → Friends (grille)",
        "Boutique STUFF",
        ["ui_shop::draw_shop"],
        SHOP_SHORTCUTS,
        "onglet Friends actif, grille 3×2, cœur comme monnaie",
        "Mainstore_category_social, MarketBuyWithHearts",
        PARTIAL,
        "grille présente ; prix en cœur (3ᵉ monnaie) non géré, "
        "`draw_currency` ne distingue que pièce et gland",
    ),
    _row(
        9,
        "22:05:35",
        "STUFF → Animals (grille)",
        "Boutique STUFF",
        ["ui_shop::draw_shop"],
        SHOP_SHORTCUTS,
        "onglet Animals actif, grille 3×2, prix gland (marron) ou pièce (or)",
        "Mainstore_category_animals, Market*",
        COVERED,
        "grille, prix et badge de déblocage dessinés",
    ),
    _row(
        10,
        "22:05:46",
        "Nurserie — 3 nids",
        "Nurserie",
        ["ui_nursery::draw_nursery"],
        NURSERY_SHORTCUTS,
        "3 nids EMPTY NEST / verrouillés, pied « Families Completed 1 / "
        "Available 4 »",
        "MessageBreedingMenu_*, MarketHatch_*",
        PARTIAL,
        "nids et boutons dessinés ; compteur « Families Completed » affiché "
        "`-` (table des familles complétées non décodée)",
    ),
    _row(
        11,
        "22:05:51",
        "Nurserie — 2 nids vides + 1 verrouillé",
        "Nurserie",
        ["ui_nursery::draw_nursery"],
        NURSERY_SHORTCUTS,
        "badges violets sur les nids, 2 « Get a Baby » + 1 « Unlock »",
        "MessageBreedingMenu_*, MarketHatch_*",
        PARTIAL,
        "même limite que #10 (compteur Families Completed)",
    ),
    _row(
        12,
        "22:06:08",
        "Nurserie — œuf en cours",
        "Nurserie",
        ["ui_nursery::draw_nursery"],
        NURSERY_SHORTCUTS,
        "carte LONGDAN TIGER, œuf, compte à rebours, « Instant Finish »",
        "MessageBreedingMenu_UntilRdy, MessageBreedingMenu_Instant",
        COVERED,
        "état Egg, minuterie et bouton Instant Finish dessinés",
    ),
    _row(
        13,
        "22:06:12",
        "Nurserie — bébé prêt",
        "Nurserie",
        ["ui_nursery::draw_nursery"],
        NURSERY_SHORTCUTS,
        "message « before leaving », compte à rebours, « Get a Baby »",
        "MarketHatch_BeforeLost, MessageBreedingMenu_Families",
        COVERED,
        "état Ready + bandeau d'avertissement dessinés",
    ),
    _row(
        14,
        "22:06:15",
        "Mini-jeu d'éclosion",
        "Mini-jeu",
        ["aucun (terrain générique ui_minigames::draw_play)"],
        "—",
        "3 œufs dans un nid, barre de progression en bas (bleu clair)",
        "Minigame_*",
        UNCOVERED,
        "mini-jeu d'éclosion absent : le terrain générique ne dessine ni les "
        "3 œufs ni de fraction (`bar_fraction` renvoie None) ; `main.rs` ne "
        "déclenche pas de flux d'éclosion",
    ),
    _row(
        15,
        "22:06:42",
        "Inventaire (onglet INVENTORY)",
        "Inventaire",
        ["ui_shop::draw_collections (StoreTab::Inventory)"],
        COLLECTIONS_SHORTCUTS,
        "onglet INVENTORY actif, grille, quantités « xN », bouton « Place »",
        "MessageInventory_Title, MainLottery_Button_Place",
        COVERED,
        "grille, quantités et bouton Place dessinés",
    ),
    _row(
        16,
        "22:06:45",
        "Collections (onglet COLLECTIONS)",
        "Collections",
        ["ui_shop::draw_collections (StoreTab::Collections)"],
        COLLECTIONS_SHORTCUTS,
        "onglet COLLECTIONS actif, coche verte, prix, barre « Reward »",
        "MessageCollection_Title, MarketCollectionReward_Reward, "
        "Collection_Collect_*",
        COVERED,
        "onglet, carrousel, coche et barre de récompense dessinés",
    ),
    _row(
        17,
        "22:07:13",
        "VIP — Platinum",
        "VIP",
        ["scene_ui::draw_page (Panel::Vip)"],
        "V (ouvrir/fermer), Échap",
        "médaillon VIP, bandeau doré, liste d'avantages",
        "VIP_*",
        PARTIAL,
        "page texte simple (scene_ui::draw_page) ; gabarit violet/or de la "
        "capture prévu par C6, en attente",
    ),
    _row(
        18,
        "22:07:22",
        "Boutique pièces (IAP)",
        "Boutique monnaie",
        ["aucun (C6 en attente)"],
        "—",
        "onglet « Costs real money », grille 3×2 de coffres, boutons « FREE »",
        "MessageIAP_*, IOS_IAPL_RealMoney",
        UNCOVERED,
        "aucun écran IAP dans le code (C6 bloquée)",
    ),
    _row(
        19,
        "22:07:25",
        "Boutique glands (IAP)",
        "Boutique monnaie",
        ["aucun (C6 en attente)"],
        "—",
        "même gabarit que #18 avec des glands, solde en haut à droite",
        "MessageIAP_*, IOS_IAPL_RealMoney",
        UNCOVERED,
        "aucun écran IAP dans le code (C6 bloquée)",
    ),
    _row(
        20,
        "22:07:53",
        "Écran de chargement",
        "Chargement",
        ["main.rs (phase Screen::Loading)", "scene_ui::intro"],
        LOADING_SHORTCUTS,
        "illustration jungle, bandeau de tip vert, barre de progression",
        "MainMiscLoading, MainMiscTapToCont",
        PARTIAL,
        "décor et libellé de chargement dessinés ; bandeau de tip et barre de "
        "progression absents (à confirmer)",
    ),
    _row(
        21,
        "22:08:04",
        "Village (jungle/savane)",
        "HUD / village",
        ["ui_reborn::draw_hud", "main.rs (scène)"],
        HUD_SHORTCUTS,
        "même HUD sur un biome différent (jungle)",
        "MessageHUD_*, Achievement_Popup_Complete",
        PARTIAL,
        "même couverture que #1 (pastilles de collecte absentes)",
    ),
    _row(
        22,
        "22:09:34",
        "Dialogue « CRYSTALS ARE A MOTH'S BEST FRIEND » (étape 1)",
        "Dialogue / quête",
        ["ui_quests::draw_flow (QuestFlow::Intro)"],
        DIALOGUE_SHORTCUTS,
        "panneau vert citron, personnage, bouton « Let's Go »",
        "Quest_Intro_*, Quest_AcceptBTN",
        COVERED,
        "flux d'introduction dessiné (panneau vert, personnage, bouton)",
    ),
    _row(
        23,
        "22:09:36",
        "Même dialogue (étape 2)",
        "Dialogue / quête",
        ["ui_quests::draw_flow (QuestFlow::Objective)"],
        DIALOGUE_SHORTCUTS,
        "en-tête vert, bandeau « 1 / 2 », « Go There! », « Skip for 3 »",
        "Quest_GoToBTN, Quest_SkipBTN",
        PARTIAL,
        "bandeau d'objectif et bouton Go There! présents ; bouton Skip masqué "
        "(SKIP_PRICE non décodé)",
    ),
    _row(
        24,
        "22:09:41",
        "Confirmation",
        "Modale de confirmation",
        ["ui_quests::draw_flow (QuestFlow::Destination)"],
        CONFIRM_SHORTCUTS,
        "petit panneau vert, « Not Now » et « Yes »",
        "MessageToIceWorld, MessageToDinoWorld",
        COVERED,
        "modale de destination dessinée (2 boutons + fermeture)",
    ),
    _row(
        25,
        "22:09:45",
        "Écran de chargement (glace)",
        "Chargement",
        ["main.rs (phase Screen::Loading)", "scene_ui::intro"],
        LOADING_SHORTCUTS,
        "illustration glacier, bandeau de tip bleu, barre de progression",
        "MainMiscLoading, MainMiscTapToCont",
        PARTIAL,
        "même limite que #20 (pas de tip ni de barre)",
    ),
    _row(
        26,
        "22:10:03",
        "Village + popup jeu « Kung Fu Scrat »",
        "Village / popup contexte",
        ["aucun (popup contexte)"],
        "M (ouvre le menu des mini-jeux)",
        "bouton « Play game! », « Move » (1), « Put Away » (17:59:57)",
        "MessageContextButtonMinigameKungFuScrat, MessageContextButtonMove, "
        "MessageContextButtonPutAway",
        UNCOVERED,
        "popup de contexte absent ; le mini-jeu s'ouvre directement par M",
    ),
    _row(
        27,
        "22:10:06",
        "Menu mini-jeu",
        "Mini-jeu",
        ["ui_minigames::draw_menu"],
        MINIGAME_MENU_SHORTCUTS,
        "« SLICE PIRANHAS! » / « AVOID SPIKY FISH! », aperçu, Practice, "
        "Play for 1 ticket",
        "Minigame_KungFuScrat_*",
        PARTIAL,
        "menu, règles, aperçu et boutons dessinés ; bouton Play inactif et "
        "coût `?` tant que le coût d'entrée n'est pas décodé",
    ),
    _row(
        28,
        "22:10:19",
        "Carte du monde",
        "Carte du monde",
        ["aucun (C12 en attente)"],
        "—",
        "océan, îles, boutons-ruchers nommés, HUD simplifié",
        "Network_WorldMap_*, MessageFriend*",
        UNCOVERED,
        "aucun écran de carte du monde dans le code (C12 bloquée) ; "
        "`scene_ui` ne cite que `Network_WorldMap_Next`",
    ),
]

# Écrans sans capture de référence (hors 28 PNG) : options, succès, carte si
# absente du code, tutoriel, états non observables. `capture` = "aucune".
UNCOVERED_SCREENS: list[dict] = [
    {
        "screen": "Menu pause / options / langue / aide",
        "capture": "aucune",
        "modules": ["scene_ui::draw_page (Panel::Options|Help|Guide)"],
        "status": TO_CONFIRM,
        "note": "aucune capture ; page texte simple, C5 en attente ; "
        "géométrie et états de R14 à confirmer",
    },
    {
        "screen": "Succès",
        "capture": "aucune",
        "modules": ["main::draw_achievements_panel (Panel::Achievements, K)"],
        "status": TO_CONFIRM,
        "note": "écran hors captures ; contenu et mise en page non observables",
    },
    {
        "screen": "Déblocages",
        "capture": "aucune",
        "modules": ["main::draw_unlocks_panel (Panel::Unlocks, L)"],
        "status": TO_CONFIRM,
        "note": "écran hors captures ; contenu non observable",
    },
    {
        "screen": "Statut du village",
        "capture": "aucune",
        "modules": ["scene_ui::draw_page (Panel::Status, B)"],
        "status": TO_CONFIRM,
        "note": "aucune capture ; page texte simple, C7 en attente",
    },
    {
        "screen": "Événements calendaires / bonus quotidien",
        "capture": "aucune",
        "modules": ["scene_ui::draw_page (Panel::Events, E)"],
        "status": TO_CONFIRM,
        "note": "aucune capture ; contenu et champs numériques à confirmer (C6)",
    },
    {
        "screen": "Nom du village",
        "capture": "aucune",
        "modules": ["aucun"],
        "status": UNCOVERED,
        "note": "aucune capture, aucun module (C7)",
    },
    {
        "screen": "Carte / social complet (liste d'amis)",
        "capture": "aucune (proche de #28)",
        "modules": ["aucun (C12 en attente)"],
        "status": UNCOVERED,
        "note": "aucune capture de l'écran complet ; carte du monde non "
        "implémentée (#28)",
    },
    {
        "screen": "Tutoriel de première partie",
        "capture": "aucune",
        "modules": ["aucun (C15 en cours, ui_tutorial.rs)"],
        "status": UNCOVERED,
        "note": "aucune capture ; module réservé à C15, hors périmètre R20",
    },
    {
        "screen": "Détail d'objet boutique / confirmation d'achat",
        "capture": "aucune",
        "modules": ["ui_shop::draw_shop (shop_detail, shop_confirm)"],
        "status": TO_CONFIRM,
        "note": "géométrie de R14 (décision de design), non observable sur "
        "les captures #6–#9",
    },
    {
        "screen": "Résultat de mini-jeu / pause en partie",
        "capture": "aucune",
        "modules": [
            "ui_minigames::draw_result",
            "ui_minigames::draw_pause",
        ],
        "status": TO_CONFIRM,
        "note": "aucune capture ; gabarit R14 (modale centrée), à confirmer",
    },
    {
        "screen": "États survol / appui / focus clavier / transitions",
        "capture": "aucune (images fixes)",
        "modules": ["ui_reborn::ButtonState", "ui_reborn::focus"],
        "status": TO_CONFIRM,
        "note": "non observables sur les 28 PNG ; règles R14 §0 à confirmer",
    },
]


def expected_files() -> list[str]:
    """Liste ordonnée des 28 noms de fichiers attendus (ordre de capture)."""
    return [row["file"] for row in CAPTURES]


def scan_captures(directory: Path) -> dict:
    """Vérifie le dossier de captures sans rien lire ni copier.

    Retourne `matched`, `missing`, `extra` (PNG au format de capture non
    attendu), `unexpected` (autres PNG au nom hors format) et `png` (compte).
    """
    directory = Path(directory)
    if not directory.is_dir():
        return {
            "exists": False,
            "png": 0,
            "matched": [],
            "missing": expected_files(),
            "extra": [],
            "unexpected": [],
        }
    entries = sorted(p.name for p in directory.iterdir() if p.is_file())
    pngs = [name for name in entries if name.lower().endswith(".png")]
    present = set(pngs)
    expected = expected_files()
    known = set(expected)
    return {
        "exists": True,
        "png": len(pngs),
        "matched": [name for name in expected if name in present],
        "missing": [name for name in expected if name not in present],
        "extra": [
            name
            for name in pngs
            if name not in known and CAPTURE_PATTERN.match(name)
        ],
        "unexpected": [
            name
            for name in pngs
            if name not in known and not CAPTURE_PATTERN.match(name)
        ],
    }


def build_report(capture_dir: Path, scan: dict | None = None) -> dict:
    """Construit la matrice complète (dict sérialisable en JSON)."""
    capture_dir = Path(capture_dir)
    scan = scan_captures(capture_dir) if scan is None else scan
    present = set(scan["matched"])
    rows = []
    for row in CAPTURES:
        entry = dict(row)
        entry["present"] = row["file"] in present
        rows.append(entry)
    counts = {status: 0 for status in STATUSES}
    for row in rows:
        counts[row["status"]] += 1
    uncovered_counts = {status: 0 for status in STATUSES}
    for item in UNCOVERED_SCREENS:
        uncovered_counts[item["status"]] += 1
    return {
        "tool": "tools/ui_capture_matrix.py",
        "capture_dir": str(capture_dir),
        "expected": {"total": EXPECTED_COUNT},
        "found": {
            "exists": scan["exists"],
            "png": scan["png"],
            "matched": len(scan["matched"]),
            "missing": list(scan["missing"]),
            "extra": list(scan["extra"]),
            "unexpected": list(scan["unexpected"]),
        },
        "complete": (
            scan["exists"]
            and len(scan["matched"]) == EXPECTED_COUNT
            and not scan["missing"]
            and not scan["extra"]
            and not scan["unexpected"]
        ),
        "summary": {
            "captures": len(rows),
            "statuses": counts,
            "uncovered_screens": len(UNCOVERED_SCREENS),
            "uncovered_statuses": uncovered_counts,
        },
        "rows": rows,
        "uncovered": [dict(item) for item in UNCOVERED_SCREENS],
        "sources": list(SOURCES),
    }


def has_mismatch(report: dict) -> bool:
    """Vrai si une capture attendue manque ou si un PNG non attendu existe."""
    return not report.get("complete", False)


def _cell(value: object) -> str:
    text = "—" if value is None or value == "" else str(value)
    return (
        text.replace("\r", " ")
        .replace("\n", " ")
        .replace("\t", " ")
        .replace("|", "\\|")
    )


def render_markdown(report: dict) -> str:
    """Rend la matrice en Markdown reproductible."""
    found = report["found"]
    out: list[str] = []
    out.append("# Matrice de contrôle visuel captures ↔ écrans UI Reborn")
    out.append("")
    out.append(
        "> Généré par `tools/ui_capture_matrix.py` (R20). Aucune image n'est "
        "copiée ni décodée ; le dossier de captures est seulement listé. "
        "Les sorties restent locales (aucune capture dans Git)."
    )
    out.append("")
    out.append("## 1. Vérification des captures")
    out.append("")
    out.append(f"- Dossier : `{_cell(report['capture_dir'])}`")
    if found["exists"]:
        out.append(
            f"- Attendu : {report['expected']['total']} PNG — "
            f"trouvés : {found['png']} PNG — appariés : {found['matched']}"
        )
    else:
        out.append(
            f"- Dossier absent — attendu : {report['expected']['total']} PNG, "
            "0 trouvé"
        )
    out.append(
        "- Manquantes : "
        + (", ".join(f"`{_cell(n)}`" for n in found["missing"]) or "aucune")
    )
    out.append(
        "- Captures en trop : "
        + (", ".join(f"`{_cell(n)}`" for n in found["extra"]) or "aucune")
    )
    out.append(
        "- Noms inattendus : "
        + (", ".join(f"`{_cell(n)}`" for n in found["unexpected"]) or "aucune")
    )
    out.append("")
    out.append("| # | Heure | Fichier attendu | PNG |")
    out.append("|---|---|---|---|")
    for row in report["rows"]:
        out.append(
            f"| {row['num']} | {row['time']} | `{_cell(row['file'])}` | "
            f"{'oui' if row['present'] else 'non'} |"
        )
    out.append("")
    out.append("## 2. Matrice captures ↔ écrans")
    out.append("")
    out.append(
        "| # | Heure | Écran | Famille | Module Reborn actuel | "
        "Raccourcis (`docs/joueur.md`) | États / variantes | "
        "Familles `.LANG` | Statut |"
    )
    out.append("|---|---|---|---|---|---|---|---|---|")
    for row in report["rows"]:
        modules = ", ".join(f"`{m}`" for m in row["modules"])
        out.append(
            f"| {row['num']} | {row['time']} | {_cell(row['screen'])} | "
            f"{_cell(row['family'])} | {_cell(modules)} | "
            f"{_cell(row['shortcuts'])} | {_cell(row['states'])} | "
            f"{_cell(row['lang'])} | {row['status']} |"
        )
    out.append("")
    out.append("## 3. Écrans hors des 28 captures (non couverts / à confirmer)")
    out.append("")
    out.append("| Écran | Capture | Module Reborn | Statut | Point à confirmer |")
    out.append("|---|---|---|---|---|")
    for item in report["uncovered"]:
        modules = ", ".join(f"`{m}`" for m in item["modules"])
        out.append(
            f"| {_cell(item['screen'])} | {_cell(item['capture'])} | "
            f"{_cell(modules)} | {item['status']} | {_cell(item['note'])} |"
        )
    out.append("")
    out.append("## 4. Synthèse et légende")
    out.append("")
    statuses = report["summary"]["statuses"]
    out.append(
        f"28 captures : {statuses[COVERED]} couvertes, "
        f"{statuses[PARTIAL]} partielles, "
        f"{statuses[UNCOVERED]} non couvertes, "
        f"{statuses[TO_CONFIRM]} à confirmer."
    )
    out.append("")
    out.append(
        f"Écrans hors captures : {report['summary']['uncovered_screens']} "
        f"entrées ({report['summary']['uncovered_statuses'][UNCOVERED]} non "
        "couvertes, "
        f"{report['summary']['uncovered_statuses'][TO_CONFIRM]} à confirmer)."
    )
    out.append("")
    out.append("| Statut | Sens |")
    out.append("|---|---|")
    out.append(
        "| couvert | écran dessiné par un module Reborn, éléments clés de la "
        "capture présents |"
    )
    out.append(
        "| partiel | écran présent mais un élément, une monnaie, un compteur "
        "ou un bouton manque (précisé dans la note) |"
    )
    out.append(
        "| non couvert | aucun module Reborn ne dessine cet écran (tâche "
        "dédiée en attente : C5, C6, C7, C12, C15) |"
    )
    out.append(
        "| à confirmer | non visible sur les captures (états interactifs, "
        "écrans absents) ou décision de design de R14 non validée |"
    )
    out.append("")
    out.append("Sources : " + ", ".join(f"`{s}`" for s in report["sources"]) + ".")
    out.append("")
    return "\n".join(out)


def render_json(report: dict) -> str:
    """Rend la matrice en JSON indenté (tri et ordre stables)."""
    return json.dumps(report, ensure_ascii=False, indent=1) + "\n"


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "capture_dir",
        nargs="?",
        default=None,
        help=f"dossier des captures (défaut : {DEFAULT_CAPTURE_DIR})",
    )
    parser.add_argument(
        "--capture-dir",
        dest="capture_dir_opt",
        default=None,
        help="idem, sous forme d'option",
    )
    parser.add_argument("--md", default=None, help="écrit le Markdown dans ce fichier")
    parser.add_argument("--json", dest="json_path", default=None, help="écrit le JSON")
    parser.add_argument(
        "--list-captures",
        action="store_true",
        help="liste les 28 captures attendues et quitte",
    )
    parser.add_argument(
        "--strict",
        action="store_true",
        help="code retour 1 si une capture manque ou si un PNG non attendu existe",
    )
    args = parser.parse_args(argv)

    if args.list_captures:
        for row in CAPTURES:
            print(
                f"{row['num']}\t{row['time']}\t{row['file']}\t{row['status']}"
            )
        return 0

    capture_dir = Path(args.capture_dir_opt or args.capture_dir or DEFAULT_CAPTURE_DIR)
    report = build_report(capture_dir)
    markdown = render_markdown(report)
    payload = render_json(report)
    if args.md:
        Path(args.md).write_text(markdown, encoding="utf-8")
    if args.json_path:
        Path(args.json_path).write_text(payload, encoding="utf-8")
    if not args.md and not args.json_path:
        print(markdown, end="")

    found = report["found"]
    print(
        f"{found['matched']}/{report['expected']['total']} capture(s) "
        f"appariée(s), {len(found['missing'])} manquante(s), "
        f"{len(found['extra'])} en trop, {len(found['unexpected'])} nom(s) "
        f"inattendu(s) (source: {capture_dir})",
        file=sys.stderr,
    )
    if not found["exists"]:
        return 2
    if args.strict and has_mismatch(report):
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
