# Tranche 1 · journal de quêtes du client
Le HUD conserve 21_003 seul et P8 recharge 21_004. QuestLog::load lit les deux.
Le chemin P24 → P8 (004e5064) change seulement la phase dans le HUD initial.
QuestLog::accept sélectionne le nom et démarre son statut à l’heure injectée.
ensure_active_status démarre aussi le statut, donc contrôler la sélection avant cet appel.
