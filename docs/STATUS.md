# État d'avancement de Corde

> Corde s'appelait anciennement Muret (nom de travail) ; renommée le 11 novembre 2026 (version 0.3.0).

> Fichier de reprise : n'importe qui (humain ou agent) doit pouvoir repartir d'ici.
> Mis à jour à chaque jalon. Dernière mise à jour : 2026-12-09 (**version 1.16.0 : liste des sessions refaite pour plusieurs jeux, nom du jeu affiché, session fantôme d'Assetto Corsa Rally corrigée — première étape de l'étude d'ergonomie `docs/ERGONOMIE.md`** ; voir « Demande du 9 décembre ») ; 2026-12-08 au soir (**version 1.15.1 : Courses — consigne `robots.txt` des sites suivie, lien d'inscription vers le site officiel, bibliothèques mises à jour** ; le nouveau RaceControl n'a pas encore pu être vu, voir « Suivi du 8 décembre au soir ») ; 2026-12-08 (**version 1.15.0 : DiRT Rally 2.0, expérimental — premier jeu écouté par le réseau** ; Le Mans Ultimate 1.5 et le nouveau RaceControl : à suivre, voir « Demande du 8 décembre ») ; 2026-11-27 (**version 1.14.1 : Assetto Corsa Rally n'était pas détecté, corrigé d'après des pages relevées dans le jeu** ; 2026-11-26 : **version 1.14.0 : export d'un tableau de bord pour l'écran d'un volant MOZA, expérimental** ; 2026-11-22 : **version 1.13.0 : rFactor 2, expérimental** ; le même jour : **version 1.12.0 : Corde serveur sur un NAS pris dans un registre et mis à jour en deux clics, Assetto Corsa Rally expérimental** ; 2026-11-21 : **version 1.11.0 : Assetto Corsa EVO, expérimental** ; le même jour : **version 1.10.0 : un profil par jeu, interface de départ par jeu** ; le même jour : **version 1.9.1 : corrections après le premier essai en jeu d'ACC et d'iRacing** ; 2026-11-17 : **version 1.9.0 : iRacing, expérimental** ; le même jour : **version 1.8.1 : revue de sécurité de tout le code, durcissements** ; le même jour : **version 1.8.0 : le premier Assetto Corsa, expérimental** ; le même jour : **version 1.7.0 : détection automatique du jeu, Assetto Corsa Competizione expérimental** ; la veille : **version 1.6.0 : « Mes courses » partagées entre le PC, le serveur Corde et l'application du téléphone** ; avant, le même jour : **version 1.5.0 : onglet Studio, format libre et forme des tableaux de bord (rectangle, coins arrondis, rond)** ; avant, le même jour : **version 1.4.3 : nouveau logo (le compte-tours), page d'appairage du serveur correcte dans un conteneur** ; avant, le 15 nov. : **version 1.4.2 : l'application du téléphone accepte l'adresse d'un VPN maillé (100.64/10), commande d'appairage correcte dans un conteneur** ; avant, le même jour : **version 1.4.1 : correction de l'interblocage du premier envoi PC → serveur, guide Synology relu sur un vrai NAS** ; avant, le même jour : **version 1.4.0 : Corde serveur en conteneur pour NAS Synology** ; avant, le même jour : **version 1.3.0 : Studio — images, vidéos, fonds de page, seuils de couleur, « afficher quand… », style, polices, jauge circulaire, formes, bandeau d'alerte, rampe réglable, sélection multiple, copier / coller** ; avant, le même jour : **version 1.2.0 : le tableau de bord dans le menu des dispositions du PC, et le Studio (tableaux de bord personnalisés)**, fusionnée dans `main` ; fiche de présentation `docs/PRESENTATION.md` pour le site ; avant, le 14 nov. : **version 1.1.0 : tableau de bord du téléphone**, quatre pages, écran allumé, démonstration dans l'application, fusionnée dans `main` ; avant, le même jour : lot **« certificat de distribution stable »** (iOS, CI seulement), fusionné dans `main` ; avant, le même jour : **application Android 1.0.0**, lot 1 sans widgets, fusionnée dans `main` ; avant, le même jour : **version 1.0.0, première version officielle** : PC, Corde serveur et application iPhone au même numéro, demandée par le propriétaire ; avant, le même jour : widget « Courses en images », application iPhone 0.10.0, fusionné dans `main` ; avant, le même jour : « Widgets iOS et activité en direct », application iPhone 0.9.0, branche `ios-widgets` ; premier build iPhone dans TestFlight ; « Application iPhone », version 0.8.0, le 12 ; avant : « Défilé des courses en ligne sur l'Accueil », 0.7.1 ; lot « Corde serveur » — serveur domestique Raspberry Pi, appairage, synchronisation depuis le PC —, version 0.7.0 ; avant : « Mises à jour depuis l'application », 0.6.0 ; « Widgets dans OBS », 0.5.0, et son correctif 0.5.1 ; « Courses en ligne », 0.4.0 ; publication dans `dultra123/corde`, sécurité réseau, adresse masquée sur l'accueil ; lot « Corde : renommage, migration des données, licence GPL, logo » ; avant : « S2 — calibration de l'ingénieur sur des données réelles », « réglages réels : fichiers .svm lus et écrits », « ressenti → symptômes → itération du plan », « Précision des tours », « Accueil » et « Application de bureau »).

## Où on en est

| Phase | État | Détail |
|---|---|---|
| 0 — Fondations | **Terminée, poussée, CI verte** | protocole, adaptateur LMU (mémoire partagée native, REST, .svm), simulateur, serveur local, dashboard v0 (10 widgets), docs, base de connaissances, CI Linux + Windows |
| 0 — Test réel sur le PC du pilote | **Fait** (alpha 1 en console, 43 sessions du 4 au 10 nov.) ; **à refaire avec l'application de bureau** | guide : `docs/TESTING-ON-PC.md` ; installeur : page Releases → « Corde — dernière version » (pré-release `continuous`, recréée par la CI à chaque poussée sur `main`) |
| 1 — Enregistrement des sessions | **Terminé** (crate `corde-store`, intégré au serveur) | SQLite `corde.db` (sessions / tours / événements / setups) + Parquet par session (163 canaux, zstd), enregistreur automatique (`--record-rate`, `--no-record`, `POST /api/recording/start` / `stop`), API `GET /api/sessions`, `/api/sessions/{id}`, `/api/sessions/{id}/laps/{n}/samples`, `DELETE`, `/api/storage`, `/api/recording` ; événements WS `recording_started/stopped` ; CLI `corde-store` ; tests unitaires + intégration `record_sim` ; ≈ 60 Mo/h à 50 Hz sur le simulateur. Reste : remplir `setups` (REST `getPlayerGarageData`), mesurer la volumétrie réelle sur LMU |
| 1 — Navigateur de sessions dans l'UI | **Terminé** (`packages/ui/src/sessions`) | onglets « Direct / Sessions » dans la barre (routes `#/sessions`, `#/sessions/<id>`, `#/sessions/<id>/laps/<n>`, `#/sessions/<id>/compare?a=&b=`, sans lib de routing ; le flux WS continue en arrière-plan). Page Sessions : pastille d'enregistrement (circuit, tour, Mo) + Démarrer / Arrêter, filtres circuit / type, tableau (date FR, circuit, type, voiture, tours, meilleur tour, météo, durée, taille ≈), suppression avec confirmation, stockage total. Page Session : en-tête, KPI (meilleur, moyen, régularité = écart-type, conso / tour, V. max, tours valides), graphe des temps au tour, tableau des tours coloré (violet = meilleur, vert = meilleur perso du moment, gris = invalide / stands, secteurs idem, mini-barres pneus / freins / usure), sélection 1 ou 2 tours → Analyser / Comparer. Page Tour : 9 graphes uPlot synchronisés (curseur, zoom, axe distance ou temps), T° pneus centre / zones, sélecteur de canaux (`/api/channels`) pour des graphes personnalisés, comparaison A plein / B pointillé + delta temps interpolé côté client, rechargement plus fin (6000 pts) au zoom, export CSV client. Mobile 390 px OK. Tests : routes, delta / interpolation, stats, CSV. Captures : `packages/ui/scripts/screenshot-sessions.mjs` → `screenshots/sessions.png`, `session.png`, `lap-compare.png`, `lap-mobile.png`. Manques côté API notés : taille par session absente de `GET /api/sessions` (estimée côté client), pas d'horloge serveur (durée d'une session en cours = `now − started_wall_ms`) |
| 1 — Import des résultats XML → profil | **Terminé** (`corde-lmu::results`, `corde-store::results`, `corde-server::results_import`, `packages/ui/src/profile`) | Parseur `roxmltree` tolérant des fichiers `UserData\Log\Results\*.xml` (format rFactorXML : en-tête, section `Practice1` / `Qualify1` / `Race`…, `Driver` + `Lap` + `Stream`), vérifié sur les deux fichiers réels de `reference/samples` : **`isPlayer=1` pour tous les humains en multijoueur** (ne désigne pas le pilote local), secteurs = durées, `--.----` = pas de chrono, `pit="1"`, pas de `fuel`/`twfl` dans ces fichiers (parsés s'ils existent). Pilote local résolu par `--player-name`, sinon nom du joueur de la session live, sinon noms déjà importés, sinon « l'humain présent dans le plus de fichiers » (un fichier multijoueur seul reste en attente avec un message). Stockage : migration v2 de `corde.db` (`results` : en-tête + colonnes joueur + `driver_names_json` + fichier parsé en JSON zstd ; `result_laps` : tours du joueur). Importeur : scan au démarrage puis toutes les 60 s (dossier = `--lmu-results-dir`, sinon `UserData` annoncé par le jeu dans `LMU_Data`, sinon bibliothèques Steam), nouveaux fichiers par nom + mtime, fichiers rejetés listés dans l'état, `--no-import`. API : `GET /api/profile` (totaux, par circuit, par voiture, 10 derniers, état d'import), `POST /api/profile/import`, `GET /api/results?track=&kind=&vehicle=&limit=`, `GET /api/results/{id}` (tours du joueur + classement complet + `linked_session_id` = session enregistrée même circuit à ±10 min). UI : onglet « Profil » (`#/profile`, `#/profile?track=`) : KPI, tableau par circuit (clic = filtre), graphe uPlot « progression du meilleur tour », par voiture, derniers résultats, état d'import + « Réimporter », état vide expliquant quel dossier configurer ; page `#/results/<id>` : classement par classe (écart au vainqueur de classe / au meilleur tour), tes tours colorés, incidents. Mobile 390 px OK. Tests : parseur (2 échantillons), store, importeur, API (`tests/profile_api.rs` avec `--lmu-results-dir reference/samples`), UI (`profile/lib.test.ts`, routes). Captures : `screenshot-sessions.mjs --spawn --profile-only` → `screenshots/profile.png`, `result.png`, `profile-mobile.png`. Limites : `Points`/`ClassPoints`, `fuel`, usure pneus absents des fichiers LMU 1.42 observés ; pas de `DELETE /api/results` ; `ServerName` vide dans les fichiers → pas de regroupement par serveur ; rapprochement avec les sessions enregistrées non vérifié sur le PC du pilote |
| 1 — Précision des tours (retour pilote du 10 nov.) | **Terminé**, vérifié sur les 43 sessions réelles du pilote | **Constats sur données réelles** (base `corde.db` + fichiers de résultats du pilote) : (1) l'enregistrement s'arrêtait au drapeau à damier du *leader* → dernier tour de course / de qualif coupé ; (2) le compteur de tours de la télémétrie (100 Hz) bouge ≈ 0,2 s avant le temps officiel du classement (5 Hz) → temps du tour précédent attribué au tour ; (3) Échap vers le garage incrémente le compteur → faux « tour valide » de quelques secondes, devenu meilleur tour ; (4) échantillons horodatés avec l'horloge du classement → marches de 0,2 s, ≈ 30 Hz effectifs en rafales ; (5) l'ingénieur exigeait 60 % de la cadence *nominale* → tours propres écartés au hasard. **Corrections** : `corde_core::LapTracker` v2 (frontière sur la télémétrie, verdict du jeu à la mise à jour du classement, durée mesurée entre deux passages, `timed_by_game`, `LapNote` = `out_lap` / `in_lap` / `not_timed` / `aborted` / `start_lap`, départ de course au feu vert, damier sans compteur) ; fin de session quand *le pilote* a pris le drapeau (`events.rs`, 3 s de stabilisation, 15 min max) ; horloge de session à la cadence télémétrie et distance au tour extrapolée (`corde-lmu::convert`) ; canaux `laps_completed`, `lap_start_s`, `last_lap_s`, `count_lap_flag` (163 → 167) ; migration v5 (`laps.timed_by_game`, `note`, `time_source`, `sessions.reconciled_result_id`) ; **recalage sur les fichiers de résultats du jeu** (`corde_store::reconcile`, lancé à chaque scan : temps et secteurs officiels, tours non chronométrés, tour manquant ajouté avec ses échantillons, meilleur tour recalculé, analyse en cache supprimée ; CLI `corde-store reconcile [--all]`) ; réparation des axes des anciennes sessions (`corde_store::legacy`) + rééchantillonnage régulier côté ingénieur ; sélection des tours explicite (`corde_engineer::load::classify`, 107 %, tour de départ, raisons listées en français) ; numéros de tour affichés comme dans le jeu (`lap_number + 1`, convention 0-based documentée dans le protocole, simulateur aligné) ; colonne « Statut » et légende dans la page Session. **Résultat sur la copie des données du pilote** : 34 sessions recalées, 285 tours corrigés, 13 derniers tours retrouvés, 79 tours non chronométrés identifiés, les 9 courses ont le nombre de tours et le meilleur tour du jeu. **À vérifier au prochain roulage** : `mLapInvalidated` de la télémétrie reste à 0 (non fiable) ; `count_lap_flag` enregistré pour voir s'il donne l'invalidation en direct ; `front_ride_height_mm` toujours 0 ; accélération verticale sans gravité (métrique vibreurs corrigée) |
| 1 — Écran d'accueil + navigation automatique | **Terminé** (`packages/ui/src/home`, `nav/auto`, `corde-server::settings`) | Page `#/home` ouverte au lancement : chaîne d'état Corde → jeu → session → piste → enregistrement, dernière session (meilleur tour, tours comptés, régularité, graphe), dernières courses, accès téléphone (QR code, `lan_access`), guide, état vide de première ouverture. `nav/auto` : le dashboard s'ouvre quand le pilote **prend la piste**, le résumé de session quand il **rentre au garage** (deux réglages par appareil). Serveur : `<données>/settings.json`, `GET/PUT /api/settings` (modifiable depuis ce PC seulement), écoute sur `127.0.0.1` par défaut — plus d'invite du pare-feu — `--lan` / `--bind` pour forcer. Icônes PWA + manifest. Captures : `packages/ui/scripts/screenshot-home.mjs` → `screenshots/home.png` (image du README : `docs/images/accueil.png`), `home-empty.png` |
| 1 — Application de bureau (Tauri 2) | **Livrée ; premier lancement réel réussi chez le pilote le 11 nov.** (`apps/desktop`, workspace Cargo à part, compilée par le job CI `desktop` sur windows-latest) | `Corde.exe` : fenêtre native + serveur embarqué (même code que `corde-server`), pas de console, port 8471…8480, instance unique, icône de zone de notification (Ouvrir / Dashboard / Quitter), fermer = cacher, démarrage avec Windows optionnel (`--hidden`), mémoire de la position de la fenêtre, journal `%LOCALAPPDATA%\Corde\logs\corde-desktop.log`, page locale de démarrage / d'erreur. À l'entrée en piste : la fenêtre cachée ou réduite réapparaît **sans prendre le premier plan au jeu**. Installeur NSIS par utilisateur (`%LOCALAPPDATA%\Programs\Corde`, aucun droit administrateur), WebView2 par amorçage. Pré-release glissante `continuous` publiée par la CI (installeur + zip console). **Windows** : pare-feu réglé (boucle locale par défaut) ; SmartScreen reste tant que l'installeur n'est pas signé — décision du propriétaire, options et coûts dans `docs/adr/0007-windows-smartscreen-signature.md` (étape de signature Azure câblée, inactive sans secrets). **Vérifié dans le journal du pilote (11 nov., build du 11 à 05 h UTC)** : installation sans blocage, démarrage du serveur embarqué en 0,4 s, page d'erreur « port 8471 occupé » (un ancien `corde-server.exe` tournait) puis **Réessayer**, instance unique (« second lancement reçu »), migration de la base et recalage automatique de ses sessions sur les fichiers de résultats. Un fichier de résultats du jeu finissait par un octet parasite après `</rFactorXML>` et était refusé : corrigé (`corde_lmu::results::trim_after_root`). **Pas encore vu en jeu** (zone de notification, autostart, entrée en piste avec le jeu en plein écran, désinstalleur). Sans Windows côté développement : logique sans Tauri testée sous Linux (harnais hors dépôt : `server`, `settings`, `edges`, `logging`), le reste à vérifier chez le pilote (fenêtre, zone de notification, instance unique, autostart, installeur / désinstalleur, comportement à l'entrée en piste avec le jeu en plein écran). Mise à jour intégrée : faite en 0.6.0 (ligne dédiée plus bas). Reste : signature de code |
| 2 — Ingénieur : analyse et 3 orientations | **Terminé** (crate `corde-engineer`, intégré au serveur, sans UI) | `GET /api/sessions/{id}/analysis` → `AnalysisReport` (types dans `corde-protocol` / `@corde/protocol`) : qualité des données, stats de tours (meilleur, moyenne, σ, régularité, dégradation, conso), style (S-01…S-05, S-09), pneus (I/M/O remappé, carrossage, pression, usure), freins (fenêtre, blocages, répartition), matrice d'équilibre phase × vitesse (angles de dérive + gradient volant − lacet, virages segmentés sur `|g_lat|` et appariés à ±40 m), plateforme (talonnage, saturation, histogramme amortisseurs), constats `Finding` (ids de `knowledge/diagnostics.yaml`, FR/EN, preuves, confiance) et trois plans `SetupPlan` (agressif / sûr / pluie) produits par le moteur de règles sur `knowledge/setup-rules.yaml` (score, agrégation par paramètre, conflits ARB-01/02, ≤ 8 changements, ordre méthodologique, clés `.svm`). Cache `analyses` (migration v3), recalcul `POST …/analysis/recompute`, 404 / 422. Doc : `docs/ENGINEER.md`. Tests : unitaires (virages, métriques, règles), intégration `analysis_sim`. **Limites** : ~~température optimale des pneus non enregistrée~~ (enregistrée depuis S2), seuils indicatifs à calibrer sur de vraies sessions (§5 de ENGINEER.md ; équilibre et freins recalibrés en S2), pas de correction carburant de la dégradation, plan pluie générique sur session sèche, aucun blocage / talonnage produit par le simulateur |
| 2 — Ingénieur : page Ingénieur + ressenti stocké | **Terminé** (`packages/ui/src/engineer`, migration v4 de `corde-store`) | Route `#/sessions/<id>/engineer` (bouton « Ingénieur » sur la page Session, icône casque dans la liste des sessions) : chargement de `GET /api/sessions/{id}/analysis` avec états chargement / 422 (message FR du serveur + « roule au moins 3 tours propres ») / 404 / erreur réseau, bouton « Recalculer » (`POST …/analysis/recompute`, rapport précédent estompé pendant le calcul). Contenu : en-tête (circuit, voiture, date, tours analysés / total, pastille qualité des données avec cadence, canaux absents, `notes`), « En résumé » (`summary_fr` / `summary_en`), style de pilotage (5 barres 0–100 avec explication au survol / tap, blocages et patinages par tour, roue libre, étiquettes en chips), tours (meilleur, moyenne, régularité + σ, dégradation, conso, V max), pneus (4 tuiles disposées comme la voiture, zones I / M / E colorées, carrossage, pression + dérive, usure / tour), freins (moyenne / max, fenêtre froid / ok / chaud, répartition, blocages AV / AR), équilibre (matrice 3 phases × 3 vitesses, bleu survirage → rouge sous-virage, alpha = confiance, échantillons, `overall_fr`, liste des virages repliable), suspension (talonnages, hauteur mini, saturation par roue, histogrammes amortisseurs 4 × 4), constats (cartes triées majeur → mineur → info, preuves chiffrées, chips phase / vitesse / confiance / tours, filtre par gravité), réglages proposés (onglets Agressif / Soft & sûr / Pluie, `intent_fr`, avertissements repliés, changements numérotés dans l'ordre méthodologique du serveur avec flèche ▲/▼, crans ou quantité, priorité en points, justification, effets secondaires et conflits repliables, « Copier en texte », « Exporter JSON », mention `.svm` à venir et `current_setup_known`). « Ton ressenti » : texte libre (1–2000 caractères) + plan testé → `POST /api/sessions/{id}/feedback`, liste des ressentis (`GET …/feedback`). Serveur : table `feedback` (migration v4, cascade avec la session), `Db::{add,list}_feedback`, types `Feedback` / `NewFeedback` dans `corde-protocol` / `@corde/protocol`, routes GET / POST (201, 400 texte vide ou > 2000 caractères ou plan inconnu, 404). Tests : `db.rs` (migration + CRUD + cascade), `tests/feedback_api.rs` (routes), UI (`engineer/lib.test.ts` : couleur de l'indice d'équilibre, formatage des changements en texte / JSON, preuves, qualité des données ; routes). Captures : `screenshot-sessions.mjs --spawn --engineer-only` → `screenshots/engineer.png`, `engineer-full.png`, `engineer-mobile.png` (images du README : `docs/images/ingenieur-*.png`). **Limites** : pas de `.svm` (lot suivant ; l'interprétation du ressenti est livrée, ligne suivante) ; le simulateur ne produit ni blocage, ni talonnage, ni virage rapide (colonne « Rapide » vide) ; `steps` côté serveur est l'entier de tête de la magnitude (« 15 Nm » → 15), l'UI n'affiche « crans » que pour une magnitude sans unité physique |
| 2 — Ingénieur : ressenti → symptômes → itération du plan | **Terminé** (`corde-engineer::{feedback,iterate}`, migration v6 de `corde-store`, `packages/ui/src/engineer/IterationSection.tsx`) | **Interprétation** hors-ligne par défaut (`DictionaryExtractor` : `knowledge/feedback-dictionary.yaml` embarqué + motifs FR/EN intégrés ; normalisation, découpage en propositions, phase / vitesse / essieu / intensité / négation / pluie, familles génériques `US_ENTRY`, `BRK_LOCK`…, questions de clarification FR/EN) ; `AnthropicExtractor` **optionnel, expérimental**, désactivé par défaut (`CORDE_ANTHROPIC_API_KEY` ou `--llm anthropic`, `--llm none` pour forcer le dictionnaire ; `ureq`, 8 s, schéma JSON strict, repli silencieux sur le dictionnaire ; jamais appelé contre le vrai service). **Itération** (`iterate_plan`) : symptômes → constats virtuels, fusion avec les constats du dernier rapport (concordance +0,15 ; contradiction : données si confiance > 0,6, sinon ressenti, expliqué ; négation retire un constat faible), moteur de règles en mode itération (une famille de paramètres, ≤ 3 nouveaux changements, 1 cran, pas de retour arrière sur l'itération précédente sauf ressenti précis et non « léger »), plan cumulé + delta, numéro par (session, plan). **Protocole** : `FeedbackInterpretation`, `DetectedSymptom`, `PlanIteration`, `Axle`, `SymptomIntensity`, `ExtractorKind` ; `Feedback.interpretation`. **Stockage** : migration v6 (`feedback.interpretation_json`, table `plan_iterations`, cascade). **API** : `POST /api/sessions/{id}/feedback` → 201 `{feedback, interpretation, iteration}`, `GET …/feedback` (interprétation jointe), `GET /api/sessions/{id}/iterations?plan=`, `/api/health` → `llm`. **UI** : symptômes en chips (phase, vitesse, essieu, intensité, « absent » barré), questions + « Préciser » qui préremplit la zone de texte, « Itération n » (delta ▲/▼ en crans avec justification, concordances vertes / désaccords orange, notes, plan cumulé repliable, « Copier en texte »), historique des itérations. Doc : `docs/ENGINEER.md` § 7. Tests : 45 phrases FR/EN + messages mixtes, négations, fautes (`feedback.rs`), itération (`iterate.rs`), store (dont v5 → v6 sans perte), `tests/feedback_api.rs`, UI (`engineer/lib.test.ts`). Captures : images du README `docs/images/ingenieur-*.png`. **À calibrer sur de vrais ressentis** : seuil d'arbitrage 0,6, poids des familles génériques, vocabulaire du pilote (les ressentis stockés servent de corpus), crans réels (lot `.svm`) |
| 2 — Ingénieur : fichiers `.svm` (réglages réels) | **Terminé, vérifié sur 6 fichiers réels du pilote (3 voitures)** ; bornes exactes à lire sur son PC | **Lecture** : `corde_lmu::svm` relit / réécrit les fichiers du jeu à l'octet près (CRLF, UTF-8, commentaires, `Notes` entre guillemets même avec `//`), `is_adjustable` (`Non-adjustable` / `N/A` / `Fixed` / `Détaché`), `Notes`, `vehicle_class()` ; fixtures `crates/corde-lmu/tests/fixtures/svm/` (BMW ×2, Ligier ; `.gitattributes` : `-text`). **Bibliothèque** `corde_lmu::svm_library` : `Settings/*/*.svm` (tolérant), voiture (mots distinctifs de `vehicle_model` dans `VehicleClassSetting`), dossier du circuit (table d'alias des 18 circuits + flou), base = dernier fichier avant la fin de la session (jamais un fichier écrit par Corde après le début), chemins `Dossier/Fichier.svm` validés. **Garage du jeu** (`corde-server::lmu_garage`) : 8 `GET` en liste fermée, au garage / au stand, une fois par voiture et session, ≥ 60 s, réponses brutes dans `<données>/diagnostics/lmu-api/garage/<voiture>/`, `--no-game-api` ; extracteur tolérant des bornes (`corde_lmu::garage`, formes supposées). **Ingénieur** (`corde_engineer::setup`) : table paramètre → clés / sections / sens de l'index / pas par défaut (`setup-parameters.yaml` schéma v2 : `index_sign`, `index_step`, `label_is_index`, `svm_translation` pour `aero.rake`), libellés et pas **appris** sur les fichiers de la même voiture (loi linéaire vérifiée), magnitudes → crans, bornes (min 0, max du garage sinon ≤ +2 crans), statuts `applied` / `clamped_*` / `unknown_bounds` / `manual` / `not_adjustable` / `unknown_key` / `duplicate`, plans recalculés sans les paramètres non réglables, itérations résolues à la lecture, `build_setup` (`Notes="Corde - …"` ASCII ≤ 200). **Protocole** : `SetupChange.resolved`, `SetupPlan.dropped`, `SetupPlans.base`, `PlanIteration.{current_setup_known, dropped}`, `SetupFileInfo`, `ResolveStatus`, `ResolvedValue`, `ResolvedChange`, `SetupLibrary`, `SetupPreview`, `NewSetupFiles`, `CreatedSetupFile`, `SetupFilesCreated`. **API** : `GET /api/setups?session=`, `GET …/analysis?base=`, `GET …/iterations?base=`, `GET …/setup-preview?base=&plan=aggressive\|safe\|wet\|iteration:<n>`, `POST …/setup-files` (201 ; jamais d'écrasement, `_2`… ; 400 hors `Settings`, 403 hors de ce PC, 409 sans dossier du jeu ; chaque fichier journalisé) ; `--game-user-data <dossier>`. **UI** : bloc « Ton réglage » (base proposée, liste, date, notes, bornes), avant → après dans chaque plan et itération, écartés avec raison, « Créer les fichiers de réglage » + marche à suivre ; états jeu jamais vu / aucun réglage. Doc : `docs/ENGINEER.md` § 8. Captures : `screenshot-sessions.mjs --spawn --engineer-only` (faux `UserData` avec les fixtures) → `docs/images/ingenieur-reglage-fichiers.png`. **Correctif** : « LMU_Data events not delivered… » une fois par connexion (puis `debug`) |
| 2 — Ingénieur : calibration sur données réelles (S2) | **Terminé, vérifié sur 5 sessions réelles du pilote** (copie locale ; Spa essais + course et Long Beach ×2 en BMW M4 GT3, Road Atlanta course en Porsche 992 GT3 R ; aucune session prototype avec échantillons) | **Équilibre** : l'indice absolu sortait positif partout (43 cellules sur 45, 29 constats de sous-virage, aucun de survirage) parce que les dérives avant dépassent naturellement l'arrière et que `Δα` croît × 4–8 avec la charge ; le gradient volant − lacet est mort sur LMU (`steering_angle_deg` = 0). Désormais : rapport `ρ = (α_AV − α_AR)/(α_AV + α_AR)` (plat en charge), **référence de la session** = médiane des passages, σ robuste (1,4826 × MAD, plancher), indice relatif (±1 = 5 σ), constat à 1,5 σ sur ≥ 2 passages, majeur à 3 σ ; indice absolu gardé (`BalanceCell.raw_index`, `BalanceAnalysis.reference`). Résultat : 29 → 1 constat (Spa essais : plus survireuse en sortie de virages lents, −3,1 σ). Le ressenti passe toujours devant un constat d'équilibre relatif (`iterate.rs`). UI : matrice et textes « par rapport à ta référence de la session », référence affichée, écart en σ et indice absolu au survol ; ancien rapport signalé. **Freins** : fenêtre jugée sur le pic typique par tour (`typical_peak_c`), GT3 350–750 °C (ex-300–650 sur le maximum : « chauds » sur 4 sessions sur 5), proto 400–1000 °C (non vérifié) ; reste « chaud » l'avant à Long Beach. **Pneus** : canal `optimal_temp_c_*` enregistré (167 → 171 canaux, colonne absente d'un ancien fichier = nulls au lieu d'un fichier ignoré), `has_optimal_temp`, D-TYR-03 (±8 °C). **Cache** : `AnalysisReport.engine_version` (= 2), les rapports plus anciens sont recalculés. Doc : `docs/ENGINEER.md` § 3 et 3.1. **À vérifier chez le pilote** : que LMU remplit `optimal_temp_c` ; associer des ressentis aux constats relatifs ; une session prototype pour la fenêtre carbone |
| Corde 0.3.0 — renommage, licence, logo | **Terminé** (branche du lot, non poussée) ; **migration à vérifier sur le PC du pilote** | Nom **Corde** (le point de corde), crates `corde-*`, paquets `@corde/*`, `Corde.exe`, identifiant `app.corde.desktop`, installeur `Corde_<version>_x64-setup.exe`, variables `CORDE_*` (anciennes lues en repli avec avertissement), fichiers `Corde_<Plan>_<base>.svm` (les anciens restent reconnus comme les nôtres). **Reprise des données** (`corde_store::migrate`, partagé par `corde-server`, `corde-store` et la coquille) : avant toute ouverture, l'ancien dossier de données est renommé en `%LOCALAPPDATA%\Corde` ; si le déplacement échoue (ancienne application encore ouverte), l'ancien dossier est utilisé tel quel et la reprise est retentée au démarrage suivant ; si les deux existent, le nouveau gagne et rien n'est fusionné (sauf nouveau dossier vide, retiré, ou sans base : l'ancien est utilisé) ; la base est renommée `corde.db` avec ses `-wal` / `-shm` (retour arrière complet si un renommage échoue). La coquille reprend aussi le profil WebView et l'état de la fenêtre de l'ancien identifiant ; l'UI relit les anciennes clés du navigateur. Vérifié : tests unitaires (ancien seul, nouveau seul, les deux, déplacement impossible simulé et réel, nouveau vide, base avec `-wal`), bout en bout sur une copie de la base réelle du pilote (49 sessions avant, 49 après, sous Linux). **Non testé** : Windows (verrous de fichiers, profil WebView2, clé de démarrage automatique). **Licence GPL-3.0-or-later** (`LICENSE`, ADR 0008 décidée), **nouveau logo** (trajectoire en « C » et point de corde : `apps/desktop/assets/corde-icon.svg`), captures de la documentation régénérées. |
| Corde 0.4.0 — page « Courses » (planning en ligne, rappels) | **Terminé** (branche du lot, non poussée) ; **à vérifier chez le pilote** : lecture des vrais sites, son dans l'application Windows, rappels sur le téléphone | Onglet **Courses** (`#/races`, drapeau, entre Sessions et Profil) d'après le script iPhone du propriétaire (« LMU Courses » v2.2). **Serveur** (`crates/corde-server/src/races/`) : réglage `online_schedule` de `settings.json` (faux par défaut, changé depuis le PC seulement) ; `GET /api/races/sources` lit **uniquement** `https://racecontrol.gg/` et `https://lmu.tools/schedule` (constante `SOURCES`, aucune adresse venant d'une requête) : cache 10 / 60 min, relecture forcée ≤ 1/min, nouvelle tentative ≥ 60 s après un échec (la dernière copie reste servie), 20 s, 3 Mio, ≤ 3 redirections `https` sur le même site, en-têtes `User-Agent: Corde/<version> (+…)`, `Accept: text/html`, `Accept-Language: en-GB,en;q=0.8`, sans cookie ; la page est rendue **comme texte**. `POST /api/races/sources/{source}/unreadable` garde la copie détenue par le serveur dans `diagnostics/races/<source>.html`. Choix (`races/picks.json`, ≤ 50, validés, partagés PC / téléphone : `GET /api/races/picks`, `PUT` / `DELETE /api/races/picks/{id}`), réglages de la page (`races/settings.json` : délais de rappel 60…0 min, catégories et niveaux affichés, correction d'heure −2…+2 h qui déplace les choix racecontrol.gg, DR / SR, exigences d'accès ; `GET` / `PUT /api/races/settings`). Tâche de rappels toutes les 5 s (`reminders::due_reminders`, pure : échéance = départ − délai, rien au-delà de 60 s de retard, rappels envoyés notés dans `races/reminders.json` → pas de doublon après redémarrage ; événements spéciaux : veille 18:00 et jour J 10:00, heures calculées par l'appareil qui choisit) → message WebSocket **`race_reminder`** (nouveau variant de `ServerMessage`, `PROTOCOL_VERSION` inchangé : ajout ignoré par les anciens clients). **Interface** (`packages/ui/src/races/`) : `parse.ts` = **port fidèle** des fonctions d'analyse du script (`htmlLines`, `parseCards`, `parseRaceControl`, `detectOffset`, `explicitStamps`, `parseLmuTools`, `parseOnlineEntry`, `parseSpecialEntry`, `detectToolsOffset`, `resolveTimes`, `combine`, `sameRace`, `trackKey`, `classTags`, `view`), mêmes expressions régulières et heuristiques de fuseau ; vérifié contre le script d'origine par un banc Node hors dépôt (779 comparaisons × 5 fuseaux, sorties identiques, voir le compte rendu du lot). Page : catégories, filtres de niveau, badges SR / DR (cadenas si le rang saisi est en dessous), horaires à toucher, « Me le rappeler » pour les spéciaux, **Mes courses** (minuteur à la seconde, liste par jour), profil, rappels, affichage et heure, message clair + lien si une page ne contient aucune course. **Bandeau + son WebAudio** (motif doux, motif insistant ≤ 5 min) sur toutes les pages, PC et téléphone ; réglage « son des rappels » par appareil ; « Tester la sonnerie » débloque le son. Ligne « Prochaine course … dans 12 min » sur l'Accueil (choix dans les 3 h ; remplacée en 0.7.1 par le défilé des courses). Tests : Rust (unitaires `races::*`, `tests/races_api.rs` de bout en bout avec le WebSocket), Vitest (`parse.test.ts` sur des pages d'exemple : racecontrol.gg d'après la vraie page du 11 nov., lmu.tools **forme supposée** d'après le script ; `model.test.ts`), capture `scripts/screenshot-races.mjs` (serveur réel, réponses de `/api/races/sources` remplacées par des pages d'exemple calculées sur l'heure courante) → `docs/images/courses.png`. **Coquille de bureau inchangée** : avec Tauri 2.12.5 / tauri-runtime-wry 2.12.3 / wry 0.57.2, WebView2 reçoit déjà `--autoplay-policy=no-user-gesture-required` (attribut `autoplay` de wry vrai par défaut, jamais modifié par Tauri : `wry-0.57.2/src/lib.rs` l. 881, `src/webview2/mod.rs` l. 309-317) ; définir `additionalBrowserArgs` n'aurait rien ajouté. |
| Corde 0.5.0 — widgets dans OBS (fond transparent) | **Terminé** (branche du lot, non poussée) ; **vérifié dans Chromium seulement**, à essayer dans une vraie source OBS | **Mode overlay** (`packages/ui/src/overlay/`) : `#/overlay/widget/<id>` (un widget du registre remplit la source) et `#/overlay/layout/<id>` (une disposition, widgets à leur place, canevas ajusté à la source) ; l'app démarre « nue » (`overlay/boot.ts`, importé en premier : `html.is-overlay`, transparent dès la première image) : `html`, `body`, `#root` transparents, ni barre, ni bandeau de rappel, ni info-bulle (`widgets/shared/hint.ts`, `pointer-events: none`), ni contrôle, ni navigation automatique, ni curseur, ni barre de défilement ; un widget sans données n'affiche rien, pas même son panneau (`:has`, Chromium ≥ 105). Connexion « overlay » (`net/connection.ts`) : 30 Hz demandés au serveur (le protocole n'a pas d'abonnement par canal : seul `SetRate` existe), pas de démo automatique, pas de synchronisation des dispositions (lecture seule de `GET /api/layouts` toutes les 10 s et à chaque reconnexion), reconnexion silencieuse ≤ 3 s. **Options de l'adresse** (`overlay/model.ts`, testées) : `bg=none\|glass\|solid` (défaut `glass`), `opacity` 0,1–1, `scale` 0,5–3 (transformation CSS + rapport de pixels annoncé multiplié pour des canevas nets), `hide=offtrack` (fondu 0,7 s, 2 s après la sortie de piste), `lang=fr\|en` (non enregistrée), `title=0`, `w.<réglage>` (réglage d'un widget seul, parmi ses valeurs) ; valeurs invalides ignorées. `bg=none` : gris éclaircis + contour sombre (`filter: drop-shadow` ×2 sur la tête et le corps, canevas et SVG compris). **Dispositions overlay** : `device: "overlay"`, 48 × 27 cases de 40 px sur 1920 × 1080 ; disposition « OBS » par défaut (`default-overlay` : circuit, écarts, classement relatif, commandes, pneus), ajoutée aux listes enregistrées par une ancienne version et intégrée à la page overlay tant qu'elle n'est pas synchronisée ; éditées dans le tableau de bord (menu des dispositions → « Overlay (OBS) », « Nouvelle disposition overlay ») sur un damier 16:9 avec `maxRow` 27 et placement libre (`freeSpot`) ; enregistrées par les routes de dispositions existantes. **Page « OBS »** (`#/obs`, onglet Direct ; liens : menu des dispositions, carte « Dans OBS » de l'Accueil) : mode d'emploi en 3 étapes, « OBS tourne sur… » (`127.0.0.1` par défaut, adresse réseau lue et montrée seulement sur demande), options (fond, opacité, taille, hors piste, titres, langue), une carte par disposition overlay et par widget : aperçu en `iframe` sur damier (`?demo=1&preview=1` : course de démo figée après 6 s), taille conseillée (`recommendedWidgetSize` × `scale` ; 1920 × 1080 pour une disposition), adresse + « Copier ». Correctif : un badge (stand, drapeau bleu) ne coupe plus une ligne du classement en deux. **Sécurité** : aucune route ; test `access_policy.rs::an_obs_browser_source_loads_the_overlay_from_the_server` (127.0.0.1, localhost, adresse réseau). **Captures** : `scripts/screenshot-overlay.mjs` (serveur réel + simulateur, `omitBackground`, coins alpha 0, page transparente, sans curseur ni défilement, « Copier », options, `hide=offtrack` sans jeu, reconnexion après redémarrage du serveur, mesures) → `docs/images/obs-overlay.png`, `obs-page.png`, `screenshots/overlay-dark.png`, `overlay-light.png`. **Mesures** (Chromium sans GPU, disposition 1920 × 1080, 48 s) : 30,5 messages/s, ≈ 24 % d'un cœur (`glass`) / ≈ 27 % (`none`), tas JS après ramasse-miettes 3,2 → 3,7 Mio puis plat, nœuds DOM stables ; essai d'endurance de 15 min (hors dépôt) : tas 3,8 → 4,1 Mio dès la 3ᵉ minute puis plat (4,06 Mio à 15 min), ≈ 460 nœuds, 159 écouteurs constants, ≈ 20 % d'un cœur ; tampons de traces bornés (`RingBuffer`), tours ≤ 60, événements ≤ 30. **Non vérifié** : OBS lui-même (CEF), le rendu GPU, une session de plusieurs heures |
| Corde 0.6.0 — mises à jour depuis l'application | **Terminé** (branche du lot, non poussée) ; **jamais exécuté pour de vrai** : coquille compilée par la CI seulement, et la vérification échoue tant que le dépôt est privé (404). Premier essai réel : 0.6.0 installée à la main, puis 0.6.1 par le bouton | **Coquille** : `tauri-plugin-updater` 2.14.1 (Tauri reste 2.12.5) ; `tauri.conf.json` : `bundle.createUpdaterArtifacts`, `plugins.updater` (clé publique de `apps/desktop/updater-public-key.txt`, point d'entrée `https://github.com/dultra123/corde/releases/latest/download/latest.json`, `requireSignedVersion`, Windows `installMode: passive`). `src/updates.rs` (sans Tauri, banc hors dépôt) : machine d'états `Idle → Checking / Downloading → Installing`, refus si jeu détecté / enregistrement en cours / état inconnu, comparaison SemVer, calendrier (30 s puis 6 h, toute vérification repousse la suivante), une notification par version et jamais en jeu, masquage des chemins personnels dans le journal ; `settings.rs` : `desktop.json` → `update_auto_check` (vrai par défaut), `update_notified_version`, `update_pending` ; `src/updater.rs` : vérification (30 s de délai), téléchargement (progression → événement `update-status`, installeur gardé en mémoire si le jeu démarre entre-temps), nouveau contrôle du jeu, `Update::install` → notre `on_before_exit` arrête le veilleur et le serveur embarqué (le plugin termine le processus par `std::process::exit(0)`, sans `RunEvent::Exit`), puis NSIS `/P /UPDATE /R` relance Corde ; au lancement suivant `update_pending` journalise « X → Y installée » et ignore `--hidden`. Le veilleur garde le dernier `/api/status` (dont `recording`). Commandes : `update_status`, `check_update`, `install_update`, `open_releases_page`, `get/set_update_auto_check` (capacité `embedded-ui` + `core:event:allow-listen/unlisten`). **Vérifié ici** : banc (25 tests, dont 11 pour `updates` et 2 nouveaux pour `settings`), et `cargo check` / `clippy` du crate de la coquille **sous Linux** avec de faux fichiers pkg-config (vérification de types complète du code Tauri, sans édition de liens ; hors code `cfg(windows)`), `tauri.conf.json` validé contre le schéma de la CLI 2.12.4. **Interface** : section « Mises à jour » des réglages (`dashboard/UpdatesSection.tsx`, logique pure `lib/updates.ts` testée, `store/updates.ts`), pastille sur la roue dentée, ligne sur l'Accueil ; navigateur / téléphone : « Les mises à jour se font depuis l'application sur le PC ». **CI** : clé passée à la seule étape de construction (poussée du dépôt d'origine), sinon surcouche `--config` sans artefacts de mise à jour ; job `version` (release `v<version>` + `latest.json`, notes de `CHANGELOG.md`, brouillon puis « latest ») ; `release` (étiquette manuelle) jamais « latest » et sauté si la release existe ; `.github/scripts/updater_manifest.py` essayé hors dépôt contre une signature minisign faite comme la CLI et vérifiée comme le plugin. ADR 0009, `PRIVACY.md`, `SECURITY-MODEL.md` §5 bis, guide §9 |
| Corde 0.7.0 — « Corde serveur » (serveur domestique, Raspberry Pi 5) | **Terminé** (branche du lot, non poussée) ; **vérifié** : synchronisation entre deux serveurs réels (tests), binaires Linux x64 et arm64 construits ici (glibc 2.28 max), arm64 lancé sous qemu-user jusqu'au mode serveur, `install.sh` / `uninstall.sh` joués dans ce conteneur avec un `systemctl` simulé ; **jamais vu** : un vrai Pi, systemd réel, WireGuard, la CI | **Rôle hub** (`corde-server --role hub`, ADR 0010) : pas de source, d'enregistreur, d'import ni d'API du jeu ; écoute sur toutes les interfaces ; mêmes pages calculées sur place (analyse identique à celle du PC, testé). **Authentification** (`crates/corde-server/src/hub/`) : code à 8 chiffres (10 min, usage unique, 3 erreurs l'annulent, 5 essais/adresse et 30 au total par 10 min) obtenu seulement par `sudo corde-server pair` (route locale + clé de `hub/control.json` 0600) ; jeton 256 bits haché SHA-256 (`hub/devices.json` 0600), comparaison `subtle` ; cookie `HttpOnly; SameSite=Strict; Path=/` (pas `Secure`) ou `Bearer` ; toutes les routes `/api/*` et `/ws` fermées sauf `GET /api/hub/pairing` et `POST /api/hub/pair` ; révocation immédiate (WebSocket fermé, code 4401) ; administrateur = premier appareil ; actions « PC seulement » → administrateur (suppression avec pierre tombale, recalcul, dispositions, planning en ligne) ou refusées (`.svm`, réimport, enregistrement) ; commandes `pair [--admin]`, `devices`, `revoke`. **Synchronisation** (`hub_link.rs`, `sync_wire.rs`, `corde_store::sync`, schéma v7 : `uid` / `parent_uid` des ressentis et itérations, `sync_received`, `sync_files`, `sync_tombstones`) : manifeste → différences seulement ; paquets zstd bornés ; Parquet en morceaux de 512 Kio avec reprise et SHA-256 ; résultats avant sessions ; ressentis fusionnés dans les deux sens et renumérotés, itération parallèle signalée ; versions vérifiées (« mets à jour le serveur ») ; envoi au démarrage, à la fin de chaque enregistrement, toutes les 5 min (`--sync-interval-s`, caché) et sur demande. **Interface** : écran d'appairage, accueil du serveur, Appareils, onglet Direct du serveur (lien vers le direct du dernier PC), section « Serveur Corde » des réglages du PC, lien depuis Courses ; FR/EN. **Paquet** (`packaging/linux/`) : unité systemd durcie, `install.sh` / `uninstall.sh` (shellcheck), `make-archive.sh` ; job CI `server-linux` (zig, glibc 2.28, essai qemu, archives jointes à `continuous` et aux versions, sans bloquer la publication). **Docs** : `docs/SERVEUR.md`, `docs/ACCES-EXTERIEUR.md`, SECURITY-MODEL §7, PRIVACY, ADR 0010. Tests : `hub/auth.rs`, `guard.rs::hub_route_classes`, `corde_store::sync`, `tests/hub_access.rs`, `tests/hub_sync.rs` ; capture `scripts/screenshot-hub.mjs` → `docs/images/serveur.png`. **Limites** : choix de courses non synchronisés entre PC et serveur (lien seulement) ; suppression sur le PC non propagée ; HTTP en clair sur le réseau local ; un appareil appairé est appairé pour **une adresse** (cookie par hôte) |
| Corde 0.7.1 — défilé des courses en ligne sur l'Accueil | **Terminé** (branche du lot, non poussée) ; **à vérifier chez le pilote** : vraies images des sites, vrai téléphone (glissement), réglage « moins d'animations » de Windows | Carte **Courses en ligne** sous « Dernière session » (`home/RaceCarousel.tsx`), d'après le widget iPhone du script « LMU Courses ». Logique pure dans `races/slides.ts` (testée, `slides.test.ts`) : mes courses à venir par départ, puis le planning (`viewRaces` + filtres `shownRaces`) quotidiennes → hebdomadaires → spéciaux → championnats, chacune par prochain départ, fenêtres du widget (hebdo / championnats < 48 h, spéciaux < 7 j ou en cours), une diapositive par course, 8 au plus ; un départ passé sort à la seconde (`useNow(1000)`) ; libellé du compte à rebours (`dans 42 s` sous une minute, sinon `relLabel`) ; repli d'image (`https://` seulement, échec → dessin CSS aux couleurs de la catégorie) ; règle de pause (`autoplays` : survol souris, focus clavier, onglet caché, `prefers-reduced-motion`) ; suivi de la diapositive courante quand la liste change (`followIndex`) ; glissement (`swipeStep`). Défilement 8 s en fondu + glissement court (aucune transition si moins d'animations), flèches, points, ← →, glissement au doigt ; ARIA : région nommée, `aria-roledescription` carrousel / diapositive, « 2 sur 6 », annonce `aria-live="polite"` sur changement manuel seulement, diapositives cachées `inert`. Clic = page Courses (lien étiré), « Choisir ce départ » / « Retirer » = mêmes appels que la page Courses (`togglePick` / `removePick` déplacés dans `races/hooks.ts`). États : planning désactivé (phrase + lien, aucun site lu), chargement, aucune course, site illisible, serveur hors ligne (carte absente). **Données partagées** : `/api/races/sources` et `/api/races/settings` passent par `useRaceSources` / `useRaceSettings` (copie unique dans `store/races`, une requête à la fois, relue après 5 min) — aller de l'Accueil à Courses ne redemande rien (testé dans `hooks.test.ts` et par la capture). La ligne « Prochaine course » disparaît (absorbée). Badges SR / DR et catégorie déplacés dans `races/parts.tsx`. Captures : `screenshot-home.mjs` simule le planning (pages de `scripts/race-pages.mjs`, partagées avec `screenshot-races.mjs`, images servies par le script dont une illisible) → `docs/images/accueil.png`, `screenshots/home-live-<n>.png` ; premier écran du téléphone inchangé (`docs/images/mobile.png` non régénérée). |
| Corde 0.8.0 — application iPhone (Capacitor) | **Terminé** (branche du lot, non poussée) ; **jamais compilé par Xcode** (pas de Mac) : la première exécution du workflow `ios.yml` est le premier vrai essai ; **jamais vu sur un iPhone** | ADR 0011, guide `docs/IOS.md`. **Projet** (`apps/mobile/`) : Capacitor 8.6.0, projet Xcode généré par `cap add ios` (gabarit SPM, fonctionne sous Linux) puis complété : iOS 16 minimum (l'interface utilise `Array.prototype.at`, Safari 15.4+), iPhone seulement, version 0.8.0, schéma partagé `App`, `Info.plist` (réseau local, ATS `NSAllowsLocalNetworking` + exceptions CIDR 10/8, 172.16/12, 192.168/16, appareil photo pour le QR code, schéma `corde://`, `ITSAppUsesNonExemptEncryption` faux, orientation portrait + paysage), `InfoPlist.strings` fr / en, écran de lancement sombre, icône 1024 opaque (`scripts/make-assets.mjs`, Chromium), son des rappels. Modules officiels : app, preferences, local-notifications, keyboard, screen-orientation, barcode-scanner (appelé par le pont natif, sans son JavaScript web `html5-qrcode`) ; barre d'état par `SystemBars` du cœur. **Interface** (`packages/ui/src/mobile/`, chargé seulement par `vite build --mode mobile`) : source des courses abstraite (`races/backend.ts` : `server` / `phone`), planning lu par `CapacitorHttp` avec les règles du serveur (`schedule.ts` : liste fermée, 10 / 60 min, forcé ≥ 60 s, échec → 60 s, 20 s, 3 Mio, 3 redirections `https` même site gérées par l'application, cookies effacés, User-Agent `Corde/<version>`), choix et réglages dans Preferences (`race-book.ts`, port du `store.rs` du serveur : 50 choix → 409, élagage 3 h, correction d'heure), rappels en notifications locales (`reminders.ts` : mêmes échéances que le serveur, 64 plus proches, identifiants stables, synchronisation sans doublon, catégorie « Voir », jamais d'autorisation demandée hors premier choix), « Mes serveurs » (`servers.ts` : `http://` privé / local ou `https://`, test par `/api/health`, appairage `kind: app`, jeton à part, révocation à l'oubli), état et contrôleur (`app-state.ts`), écrans (`ui.tsx`, `ServersPage.tsx`), branchement (`boot.ts`, `slots.ts`). Pages partagées : barre d'onglets en bas, Accueil avec défilé du téléphone + carte serveur, pages Direct / Sessions / Ingénieur / Profil expliquent quoi faire sans serveur, zones sûres, pas de sélection ni de zoom, clavier sombre (barre masquée), portrait sauf Direct. **Serveur** : origine `capacitor://localhost` (Origin, CORS avec `Authorization`, WebSocket), jamais « ce PC » ; jeton du serveur Corde en sous-protocole WebSocket `corde.token.<jeton>` (réponse `corde.v1`). **CI** : `ios.yml` (simulateur sans signature + essai de fumée avec captures en base64 dans le journal ; TestFlight si les 4 secrets existent). **Tests** : Rust `guard.rs`, `hub/auth.rs`, `tests/mobile_app.rs` ; Vitest `mobile/*.test.ts` (34) ; capture `scripts/screenshot-app.mjs` (faux pont Capacitor + vrai serveur) → `docs/images/iphone.png`. **Non vérifié** : tout ce qui est iOS (voir « Points bloqués ») |
| Corde 0.9.0 — widgets iOS et activité en direct (iPhone seulement) | **Terminé**, fusionné dans `main` le 14 nov. ; **vérifié par la CI** (exécutions iOS n° 7 à 10, sur la branche `ios-widgets`) : compilation de l'application et de l'extension pour le simulateur, signature locale ad hoc avec les droits, bloc écrit par le JavaScript puis relu par le code de l'extension (OSStatus 0), lien `corde://races` → page Courses, planches des vues (fr / en, clair / sombre) regardées, activité d'exemple dessinée par la vraie extension dans la Dynamic Island du simulateur ; signé et envoyé à TestFlight (build 11, exécution n° 11) ; **jamais vu sur un iPhone** | ADR 0012, `docs/IOS.md` §2 et §7. **iOS 17 minimum** (application et extension). **Cible `CordeWidgets`** (`io.github.dultra123.corde.widgets`, app-extension WidgetKit, embarquée, mêmes version / build), projet édité à la main et contrôlé par `apps/mobile/scripts/xcodeproj.test.mjs`. **Données** : bloc JSON v1 (`mobile/widgets.ts` : `buildPayload`, quotidiennes prolongées sur 48 h marquées estimées, ≤ 48 Kio, aucun secret ; `widget-sync.ts` : écrit seulement si changé, dernier planning gardé 3 jours) dans un élément de trousseau partagé (`Shared/SharedStore.swift`, groupe `$(AppIdentifierPrefix)io.github.dultra123.corde.shared` lu dans l'`Info.plist`, `AfterFirstUnlock`, jamais iCloud ; repli sur le trousseau de l'application seulement sur un simulateur sans droits). **Widgets** : « Courses » (petit / moyen / grand), « Mes courses » (petit / moyen), « Prochain départ » (écran verrouillé : rectangulaire, en ligne, rond) ; chronologie = maintenant + chaque départ + 1 h avant chaque départ choisi ; `Text(timerInterval:)` et `.relative`. **Activité en direct** : `CordeRaceAttributes`, compacte / minimale / déployée / écran verrouillé, `staleDate` = départ (« Départ donné »), sans push ; règles `planActivity` (2 h auto, 8 h à la main, fin au retrait / réglage coupé / retour après départ + 2 min, jamais deux) ; réglage `corde.races.liveActivity` sur la page Courses, bouton « Compte à rebours » sur un départ, diagnostic des widgets. **Pont** : module local `CordeNative` (`CordeNativePlugin.swift`, enregistré par `CordeBridgeViewController`), port `NativePort` + double `FakeNative`. **Lien** : la page ne changeait pas parce que `simctl openurl` affiche « Ouvrir dans “Corde” ? » (capture de l'exécution n° 6) ; l'essai ouvre maintenant le lien depuis l'application (`-CordeOpenURL`, build Debug). **Signature** : `asc-api.mjs` (plusieurs identifiants, création de celui des widgets, un profil par identifiant), `xcode-signing.mjs` (deux cibles), `ios-signing.sh` (deux profils, contrôle de l'extension et des droits), `exportOptions` à deux profils ; essais `signing.test.mjs` (faux Apple) et `ios-signing.test.sh` (faux codesign). **Tests** : Vitest `mobile/widgets.test.ts`, `widget-sync.test.ts` ; aperçu Chromium (`screenshot-app.mjs`) avec un faux `CordeNative` |
| Corde 0.10.0 — widget « Courses en images » (iPhone seulement) | **Terminé**, fusionné dans `main` le 14 nov. ; **vérifié par la CI** (exécutions iOS n° 12 et 13, la 13 après correction du petit widget ; CI `ci.yml` verte sur chaque poussée de la branche ; aperçu Chromium `screenshot-app.mjs` : diagnostic des photos affiché, photos demandées toutes nommées par le bloc) : compilation Debug simulateur et Release iPhone de l'application et de l'extension, aller-retour du magasin des photos dans le vrai trousseau du simulateur (écrire 40 Kio, relire à l'identique, lister, supprimer : OSStatus 0, puis -25300), réduction d'une image fabriquée de 4000 × 3000 en JPEG de 38 Kio (540 × 405, < 0,2 s), photos d'exemple réduites à 18–27 Kio, planches `slides-fr-dark`, `slides-fr-light`, `slides-en-dark` regardées (petit / moyen / grand, photo claire et sombre, sans photo, verrouillé, « Ma course », événement spécial, planning éteint) ; **jamais vu sur un iPhone** | ADR 0012 (K à O), `docs/IOS.md` §2 et §7. **Widget** `CordeSlides` (petit, moyen, grand) : une course par page, photo en fond sous un voile (sans photo : fond dessiné aux couleurs de la catégorie, marque de la piste), badge catégorie / niveau, SR / DR requis avec cadenas, « Ma course », « 2/6 », nom, piste · durée (classes en grand), prochain départ + temps restant, départs suivants (choisis en ambre, « ≈ » estimés), dates d'un événement spécial ; pages = liste du widget « Courses » (`races(at:)`, 8 au plus), le prochain départ choisi d'abord en petit (`Shared/SlideViews.swift`, `slides(at:small:)` dans `WidgetData.swift`). **Défilement** (`CordeWidgets/SlidesWidget.swift`) : une entrée par minute pendant 1 h, puis toutes les 5 min pendant 3 h, plus chaque départ ; position continue d'une chronologie à l'autre (ancre dans les `UserDefaults.standard` de l'extension) ; ‹ › = `Button(intent:)` + `SlideStepIntent` (extension seulement) ; `.id` + `.push(from: .trailing)`, fond en fondu. **Bloc** : champs facultatifs `img` (`imageKey`, FNV-1a 64 bits) et `req` (`widgetReq` : SR / DR et `miss`, jamais le profil) sur courses et choix ; décodage Swift tolérant. **Photos** : `widgetImages` (prochain choix, pages, autres choix ; 8 au plus ; rien planning coupé) envoyées par `widget-sync.ts` après le bloc, seulement si la liste change (ou 15 min après un échec) → `setWidgetImages` (`App/WidgetImages.swift` : `URLSession` éphémère, https, pas d'IP / localhost / .local, redirections contrôlées, 15 s, 4 Mo, ImageIO ≤ 720 px, JPEG ≤ 48 Kio ; suppression des clés retirées ; `reloadTimelines(ofKind: "CordeSlides")`) ; trousseau partagé, un élément par photo (service `io.github.dultra123.corde.widgets.img`). **Diagnostic** : nombre de photos, poids, dernier code. **Tests** : Vitest (`imageKey` sur les valeurs de référence FNV-1a, `widgetReq`, `img` / `req` dans le bloc sans adresse ni profil, `widgetImages`, envoi seulement si changé, nouvel essai après 15 min, planning coupé, bloc refusé), `xcodeproj.test.mjs` (nouveaux fichiers dans les bonnes cibles, **aucun appel réseau dans le code de l'extension**) |
| Android 1.0.0 — application Android (Capacitor, lot 1 sans widgets) | **Terminé**, fusionné dans `main` le 14 nov. (branche `android-app` relue) ; **vérifié par la CI** (workflow `android.yml`, exécutions n° 3, 7, 8 et 9 vertes, la 9 sur le dernier état du code ; `ci.yml` et `ios.yml` verts sur la branche, relancés sur le dernier commit) : compilation Debug et Release, essais unitaires Gradle, lint, manifeste fusionné (autorisations exactes, sauvegardes coupées, composants exportés), aucune classe Google Play services / Firebase / ML Kit dans l'APK, chemin de signature avec une clé jetable (`apksigner` : schéma v2, empreinte du magasin) ; **émulateur Android 15 AOSP sans services Google**, en français : démarrage, `corde://races`, Direct en paysage, retour, appel `http://10.0.2.2:8471` depuis la page (200, origine `http://localhost` relevée par un faux serveur), lecteur de QR code ZXing ouvert sur la caméra émulée sans plantage, **rappel de test reçu application tuée et Doze profond forcé** (canal `corde-races`, son `raw/corde_reminder`, alarme exacte) ; captures `home`, `races`, `live`, `scan`, `notification` regardées. **Jamais vu sur un vrai téléphone** ; APK signé publié seulement quand les secrets `ANDROID_KEYSTORE_BASE64` / `ANDROID_KEYSTORE_PASSWORD` existent (pas encore) | ADR 0013, `docs/ANDROID.md`, SECURITY-MODEL §9, PRIVACY « Application Android ». **Projet** `apps/mobile/android/` (`cap add android`, Capacitor 8.6.0) : SDK min 26 (lecteur de QR code), cible 36, version de `apps/mobile/package.json`, `versionCode` = n° d'exécution ; ML Kit / Play services / Firebase / datatransport exclus (ZXing demandé), plugin Google Services retiré, `dependenciesInfo` coupé ; `allowBackup=false` + `data_extraction_rules.xml` (tout exclu) ; `network_security_config.xml` (clair permis partout faute de plages d'adresses, refusé vers les deux sites du planning, autorités du système seulement) ; `corde://` ; icône adaptative + monochrome, petite icône, icône de lancement en dessins vectoriels (`make-assets.mjs --android`, `android-assets.mjs` + essai) ; écran de lancement Android 12 ; bord à bord (`EdgeToEdge`, SystemBars de Capacitor) ; `DebugHooks` (Debug seulement : rappel de test, `fetch`, lecteur). **Interface** : `mobile/device.ts` (traits par plateforme : pas de `WidgetSync` ni d'appel à `CordeNative` sur Android), `mobile/android.ts` (canal « Rappels des courses » avec le son, `SCHEDULE_EXACT_ALARM` proposé après les notifications avec repli inexact, bouton retour → page précédente ou sortie, entrées de l'essai), `reminders.ts` (style Android : canal, icône, `allowWhileIdle`, `isExactNotification` seulement si autorisé, reprogrammation au changement), textes Android des phrases « Réglages de l'iPhone », nom d'appareil « Android » ; `server.androidScheme: "http"` (origine `http://localhost`, déjà acceptée par le serveur sans droit « ce PC »). **Serveur** : aucun changement ; essais Rust ajoutés (`guard.rs`, `tests/mobile_app.rs`). **CI** : `android.yml` (build, émulateur, signature-essai, release) ; `ci.yml` (`continuous` reprend l'APK). **Tests** : Vitest `mobile/android.test.tsx` (18), `node --test android-assets.test.mjs`, `android-signing.test.sh`, JUnit `DebugRequestTest` |
| Corde 1.1.0 — tableau de bord du téléphone (Direct plein écran, 4 pages, écran allumé, démonstration dans l'application) | **Terminé**, relu (captures locales et de la CI, entrées de démonstration réservées aux builds de débogage, aucune autorisation ajoutée) et fusionné dans `main` le 14 nov. avec le passage de tout le dépôt en **1.1.0** ([ADR 0014](adr/0014-tableau-de-bord-telephone.md)) ; **vérifié** : course de démonstration dans Chromium à 667×375, 852×393, 932×430, 393×852 et 1180×820 (quatre pages), grille de widgets du PC inchangée, essais Vitest ; captures du simulateur iOS et de l'émulateur Android par la CI ; **pas encore vu avec le jeu ni sur un vrai téléphone** | `packages/ui/src/dash/` (règles pures dans `model.ts`, valeurs rapides hors de React par `useFrameDraw`, le reste à 4 Hz), `styles/dash.css` (unités de conteneur), route `#/dash`, réglages « Affichage du Direct » et « Garder l'écran allumé », `setKeepAwake` du module natif (iOS `isIdleTimerDisabled`, Android `FLAG_KEEP_SCREEN_ON`), « Voir une démonstration » (locale, jamais retenue, la connexion reste fermée tant qu'elle tourne), demande de débogage `demo` (Android) et `-CordeDemoDash` (iPhone) pour les captures de la CI. Aucun numéro de version changé dans la branche. |
| Corde 1.2.0 — tableau de bord sur PC et Studio (tableaux de bord personnalisés) | **Terminé**, relu (captures du Studio et du Direct du PC ; routes `/api/dashes` aux mêmes droits que les dispositions, suppression depuis le PC seulement ; validation des deux côtés ; un identifiant qui serait un nom de périphérique de Windows est refusé, ajouté à la relecture) et fusionné dans `main` le 15 nov. avec le passage de tout le dépôt en **1.2.0** ; **vérifié** : essais Rust (stockage, validation de chaque borne, fichiers malformés, identifiant piégé, routes et droits PC / téléphone / serveur Corde), Vitest (validation, opérations de grille, annuler / rétablir, import / export, repli sur « Corde », rendu de chaque élément, éditeur), captures Chromium (bibliothèque, édition, aperçu en 1440×900 ; tableau de bord personnalisé en 852×393 et 1180×820 ; quatre pages « Corde » identiques à la 1.1.0 ; Direct du PC avec le menu, dans la page et en plein écran) ; **pas encore vu** sur un vrai PC Windows (application de bureau), ni sur un vrai téléphone | [ADR 0015](adr/0015-studio-tableaux-de-bord.md). Serveur : `corde-protocol::DashDefinition`, `corde-server/src/dashes.rs`, routes `/api/dashes` (droits des dispositions). Interface : `dash/blocks/` (pages découpées en blocs), `dashdef/` (définition, validation, catalogue d'éléments et de champs, rendu, copie bornée, import / export), `studio/` (bibliothèque, éditeur), `#/dash-studio`, groupe « Tableaux de bord » du menu des dispositions (tableau de bord dans la page sur PC, plein écran sur demande, ADR 0014 révisé). |
| Corde 1.3.0 — Studio : médias et personnalisation | **Terminé**, relu et fusionné dans `main` le 15 nov. avec le passage de tout le dépôt en **1.3.0**. **Ajouté à la relecture** : un MP4 / MOV ne garde que ses images — pistes son, données de caméra (trace GPS), texte et code temporel retirées avec leurs échantillons, fichiers classiques et fragmentés, boîtes de fabricant vidées ; un fichier sans piste d'images (M4A, HEIC) est refusé ; contrôlé sur douze vraies vidéos de ffmpeg (images décodées identiques, une seule piste restante, lecture en boucle dans Chromium sans son décodé). Limites connues : un WebM est gardé tel quel, son compris ; une ancienne disposition fragmentée (fragment d'images placé « après le précédent ») garde ses pistes ; Safari / iPhone non vérifiés. **Vérifié** : essais Rust (stockage des médias : signatures, limites par type, 200 fichiers / 300 Mio, empreinte, ménage avec délai ; routes : droits PC / téléphone / serveur Corde, `Range` 206 / 416, `nosniff`, `ETag`, refus d'une adresse ; validation des nouveaux champs, mêmes cas que l'interface), Vitest (modèle, seuils, conditions sur des trames, opérations, métadonnées d'un MP4 fabriqué, préparation des fichiers, archive aller-retour et archives piégées, chaque réglage de couleur ou de style de chaque élément visible sans trame, vidéo en pause hors page / en arrière-plan, éditeur : sélection multiple, copier / coller entre pages, recherche, abandon du brouillon), Chromium de bout en bout avec le vrai serveur (photo JPEG avec position GPS envoyée par l'éditeur → fichier stocké sans EXIF, 2560 px ; vidéo MP4 avec position → stockée à la même taille, sans position, décodable ; vidéo lue en boucle sur sa page, en pause sur l'autre page et onglet caché, première image fixe en mouvement réduit), captures `studio2-shots` regardées ; **pas encore vu** sur un vrai PC Windows, iPhone ni Android (lecture vidéo par plages sur iPhone en particulier) | [ADR 0016](adr/0016-studio-medias-et-personnalisation.md). Serveur : `dash_assets.rs`, routes `/api/dash-assets`, `dashes::validate` étendu, `DashStyle` / `DashCondition` / `DashThreshold` / `DashBackground` / `DashTheme.font` dans le protocole. Interface : `dashdef/media.ts` (signatures, réencodage, MP4), `archive.ts` (`.cordedash`), `rules.ts`, `visuals.tsx` (image, vidéo, jauge, forme, bandeau, rampe), `draw.ts` ; éditeur (`studio/`) : sections Média, Couleur selon la valeur, Afficher quand…, Style, Fond de cette page, police ; sélection multiple, repères, presse-papiers. ☰ des tableaux de bord du Studio : au survol sur PC, place réservée sur écran tactile. |
| Corde 1.4.0 — Corde serveur en conteneur (NAS Synology, Container Manager) | **Terminé**, relu et fusionné dans `main` le 15 nov. avec le passage de tout le dépôt en **1.4.0** (les libellés de DSM du guide ne sont pas tous vérifiés : les pages d'aide de Synology ne sont pas lisibles d'ici ; à corriger avec les captures du propriétaire quand il suivra le guide) ; **vérifié** : tests Rust (`hub/first.rs`, `tests/hub_first_pairing.rs` avec le vrai binaire : premier code affiché seulement sans appareil, utilisable une fois, écrit dans aucun fichier, rien sans l'option, `healthcheck`, arrêt propre sur SIGTERM) ; essai réel de l'image dans ce conteneur de travail (image de base de remplacement faite des binaires de l'hôte, Docker Hub inaccessible d'ici) puis par la CI avec la vraie `debian:bookworm-slim` (job `server-docker`, `smoke-test.sh`, exécution 43696917943 verte) : `compose.yaml` tel quel, dossier vide à un autre uid, état « healthy », processus 1 = `corde-server` en uid/gid 8471 sans aucune capacité et `NoNewPrivs`, lecture seule, `GET /api/hub/pairing`, code lu dans `docker logs` puis `POST /api/hub/pair` (201, administrateur, une fois), terminal (`corde-server devices`, `pair --admin`, `corde-sauvegarde`), arrêt en ≤ 1 s code 0, redémarrage sans code et jeton conservé, `Host` refusé puis accepté par `CORDE_ALLOW_HOST`, valeur invalide refusée, `CORDE_FIRST_PAIRING_CODE=0` ; dossier copié en 0700/0400 d'un autre uid repris (et refusé sans `DAC_READ_SEARCH`) ; ≈ 18 Mio de mémoire au repos. **Pas vérifié** : **jamais installé sur un vrai NAS** ; libellés de DSM 7.2 tirés de guides publiés, pas de la documentation de Synology (liste dans le rapport du lot) ; import d'un `.tar.gz` par Container Manager (repli `.tar` documenté) ; image arm64 construite, jamais lancée ; accès File Station aux fichiers du compte 8471 (ACL Synology) ; DSM 7.0/7.1 | ADR 0017, guide `docs/SYNOLOGY.md`, SECURITY-MODEL §7.6. **Image** (`packaging/docker/`) : `Dockerfile` (binaire et interface de l'archive Linux, rien de compilé, `debian:bookworm-slim` épinglé par empreinte, compte `corde` 8471 ajouté sur la plateforme de construction, licence et docs comme l'archive, étiquettes OCI, `HEALTHCHECK` par `corde-server healthcheck`), `entrypoint.sh` (POSIX sh : `CORDE_ALLOW_HOST` validé → `--allow-host`, `CORDE_FIRST_PAIRING_CODE` → `--first-pairing-code`, `chown` de ce qui n'est pas à `corde`, `setpriv` puis `exec` ; mêmes fichiers en `/usr/local/bin/corde-server` et `corde-sauvegarde`), `compose.yaml` (lecture seule, `cap_drop: ALL` + `CHOWN`, `DAC_READ_SEARCH`, `SETUID`, `SETGID`, `no-new-privileges`, 512 Mo), `make-image.sh`, `smoke-test.sh`, `check-guide.py`. **Serveur** : `--first-pairing-code` (`hub/first.rs`), `corde-server healthcheck`, bannière qui signale l'adresse interne d'un conteneur. **CI** : job `server-docker` après `server-linux` (images amd64 et arm64 depuis les archives, architecture, licence, étiquettes, essai réel amd64), fichiers `corde-server-<version>-docker-<x64|arm64>.tar.gz` ajoutés à `continuous`, `v<version>` et aux releases d'étiquette ; aucun registre. La ligne `image:` de `compose.yaml` suit la version (vérifiée par la CI). |
| 3 — Mobile | **iPhone : 0.10.0 (Capacitor, widgets, widget en images)** ; **Android : 1.0.0 (même application, sans widgets ; émulateur seulement)** | l'UI web tourne aussi dans le navigateur du téléphone via `http://<ip-du-pc>:8471` |
| 4 — Autres jeux | **En cours** | Détection automatique (1.7.0). Lus en version expérimentale, pas encore vérifiés face au jeu : Assetto Corsa Competizione (1.7.0), Assetto Corsa (1.8.0), iRacing (1.9.0). À faire : rFactor 2, Automobilista 2, RaceRoom, Assetto Corsa EVO, jeux à télémétrie UDP. Voir `docs/JEUX.md`, ADR 0020 |

## Points bloqués / dépendants du pilote

- **Corde serveur sur un NAS, première installation réelle** (15 nov., DS220+ du propriétaire, DSM 7.4.1,
  Container Manager 24.0.2, un disque de 4 To, 2 Go de mémoire ; faite à distance par le navigateur intégré
  de l'application Claude, le propriétaire ne saisissant que son mot de passe DSM et le fichier de l'image) :
  - **Vérifié sur le vrai NAS** : création du stockage (NAS réinstallé, sans volume), installation de
    Container Manager, import de l'image 1.4.0 (93 Mo), projet créé avec le fichier de projet durci,
    conteneur « Sain » (≈ 15 à 25 Mo de mémoire), premier code d'appairage dans le journal, nouveau code
    après redémarrage du conteneur, appairage du PC (Corde 1.2.0) accepté par le serveur 1.4.0.
  - **Relevé pour le guide** (fait) : libellés réels des §2 à 7 et 11 ; le noyau du NAS ne gère pas
    `pids_limit` (avertissement, limite ignorée, le reste est appliqué) ; le journal du conteneur affiche la
    ligne la plus récente en haut ; l'éditeur de texte du projet n'enregistre que ce qui a été saisi par une
    vraie frappe ou un vrai collage (sans importance pour un humain).
  - **Bug critique trouvé, corrigé en 1.4.1** : `run_round` (`hub_link.rs`) parcourait
    `for name in store.db().result_file_names()…` ; le verrou de la base, temporaire de la tête du `for`,
    vivait toute la boucle, et `store.db().export_result` le reprenait → **interblocage dès le premier
    résultat importé** : état « Envoi en cours… » sans fin, base du PC verrouillée (`/api/sessions`,
    `/api/results` muets, enregistreur bloqué) jusqu'au redémarrage de Corde, et de nouveau 15 s après chaque
    démarrage tant que le PC est appairé. Présent depuis la 1.0.0 ; aucun essai n'avait de résultat sur le PC
    au moment d'un envoi. Essai de non-régression : `a_pc_with_imported_results_sends_them_and_stays_alive`
    (il reste bloqué sans la correction). Audit des autres `store.db()` en tête de `for` / `if let` /
    `match` : aucun autre cas qui reprend le verrou.
  - **Vérifié le soir même avec la 1.4.1** : PC mis à jour puis appairé de nouveau (19 h 05) ; premier
    envoi complet en 8 s environ (`sync: sent 55 session(s), 112 file(s) (405071 KiB), 59 result(s)`),
    état « Connecté », rien en attente ; côté NAS ≈ 400 Mo reçus, conteneur « Sain », ≈ 137 Mo de mémoire
    après l'import. Code pour le téléphone obtenu par le terminal du conteneur (libellés relevés pour le
    guide §10 : Action → Ouvrir le terminal, Créer ▾ → Lancer avec une commande, « Veuillez saisir une
    commande : », OK, puis la ligne `corde-server` de la liste de gauche). Le serveur du NAS reste en
    1.4.0, compatible.
  - **Fausse alerte, vérifiée dans le journal du PC** : six envois complets des 55 sessions et des 59
    résultats (`sent 55 session(s), 0 file(s) (658 KiB), 59 result(s)`) entre 19 h 05 et 19 h 12, à des
    moments irréguliers. Ce sont des renvois forcés (bouton « Tout renvoyer », seule voie qui force
    l'envoi), pas des empreintes qui ne correspondraient pas : ensuite, plus aucun envoi pendant une heure,
    ni après le redémarrage du PC en 1.4.2 (20 h 09), alors que les tours périodiques ont lieu (le serveur
    journalise leurs « hello »). Un tour normal n'envoie donc rien. Au passage : la mise à jour 1.4.1 →
    1.4.2 par le bouton de l'application a fonctionné sur le PC du propriétaire.
  - **Accès extérieur, vérifié de bout en bout le 15 nov. au soir (1.4.2)** : VPN maillé, paquet Tailscale
    du Centre de paquets de DSM (1.58.2, que son éditeur dit ne plus maintenir) sur le NAS, application sur
    l'iPhone. iPhone en 5G, Wi-Fi coupé : la page « Serveur Corde » s'ouvre à `http://100.x.y.z:8471` dans
    le navigateur ; l'application Corde 1.4.2 (TestFlight, build 31) accepte l'adresse, s'appaire et montre
    les sessions (« ça fonctionne super »). **ATS laisse donc passer `http://100.x.y.z`** avec l'exception
    `100.64.0.0/10`. Aucun port ouvert sur la box, aucun réglage de DSM touché. Avant la 1.4.2,
    l'application refusait ces adresses (`addresses.ts`, exceptions ATS) alors que la voie C du guide les
    demande. Relevé pour le guide (SYNOLOGY §17.1, fait). Paquet mis à jour par le propriétaire avec la
    tâche planifiée de l'éditeur (`tailscale update --yes`, utilisateur `root` ; 1.58.2 → 1.104.7, vérifié
    sur la page du paquet). **Reste** : l'expiration de la clé du NAS (14 mai 2027) n'est pas désactivée,
    faute de réponse. Non vérifié : Android, règles d'accès du VPN.
  - **Corrigé en 1.4.3** : la page d'appairage servie par le serveur (`hub/PairingScreen.tsx`,
    `hub/HubPages.tsx`) affichait « sudo corde-server pair » même dans un conteneur ; `/api/hub/pairing`
    dit maintenant si le serveur est dans un conteneur. Visible chez le propriétaire après la mise à jour
    de l'image du NAS (encore en 1.4.0).
  - **1.4.3 (nuit du 15 au 16 nov.) — nouveau logo.** Le propriétaire a redessiné le logo dans une autre
    session (système de design « Corde », artefact de son compte : un compte-tours, anneau gris, zone
    rouge ambre, « C » ambre, aiguille blanche) et a demandé de l'appliquer. Repris tel quel
    (`apps/desktop/assets/corde-icon.svg`, `corde-mark.svg` sous 64 px), toutes les icônes régénérées
    (Windows, web, iPhone, Android, icône à thème et de notification en une couleur), marque dans la barre
    du haut et sur la porte du serveur. Les captures de `docs/images/` montrent encore l'ancien logo dans
    la barre : à refaire. Avant cela, une heure d'essais de logo à sa demande (C avec vibreur, épingle,
    six directions, page blanche) : tout abandonné au profit du sien, rien dans le dépôt.
  - **1.5.0 (16 nov.) — Studio : onglet, format libre, formes.** Demande du propriétaire (15 nov.,
    20 h 26) : un onglet Studio dans l'en-tête, et un tableau de bord de n'importe quelle taille et
    forme (écran rond de certains volants). Décision : ADR 0018. Fait : sixième onglet « Studio »
    (`TopBar.tsx`, `nav/routes.ts`), `format.shape` (`rect` / `rounded` / `round`) et `format.radius`
    facultatifs, validés des deux côtés (`dashdef/format.ts`, `crates/corde-server/src/dashes.rs`),
    rognage dans `Renderer.tsx`, préréglages `wheel-round`, `square`, `screen-5-3`, `screen-3-2`, panneau
    « Format » (`studio/Format.tsx`), dialogue « Nouveau tableau de bord » (modèle + format, dans
    `studio/Library.tsx`), format affiché sur chaque carte de la bibliothèque, grille adaptée seulement
    sur demande. Vérifié : 556 essais de l'interface, 138 du serveur, quatre captures
    (`docs/images/studio-{onglet,nouveau,format,rond}.png`, par `packages/ui/scripts/screenshot-studio.mjs`),
    un tableau de bord rond 480 × 480 qui remplit une fenêtre 480 × 480 et se centre dans 800 × 480.
    **Non vérifié** : un vrai écran rond ; le rognage d'une vidéo de fond dans Safari et sur iPhone.
    Histoire : deux agents lancés le 15 nov. ; tous deux arrêtés à 21 h 17 par une interruption de la
    conversation, ce qui n'a été vu qu'à 23 h 52. Le propriétaire n'ayant pas demandé de les relancer, le
    travail a été repris et fini sans agent (textes fr / en, tout le style du panneau, le dialogue).
  - **1.11.0 (21 nov.) — Assetto Corsa EVO, expérimental.** Deuxième partie de la demande du 21 nov.
    (« compatibilité des autres jeux », d'après sa bibliothèque Steam : EVO et Rally y sont installés).
    Dans `corde-acc` (pas de nouvelle crate) : module `evo` — `layout.rs` (pages graphique 4900 octets et
    statique 208 octets, écrites d'après la liste des champs de la documentation du studio, tailles et
    positions vérifiées contre un calcul fait à part ; la page physique a la disposition de celle de
    Competizione, relue telle quelle), `convert.rs` (`EvoConverter` : horloge de session, compte officiel
    des tours comme pour ACC, niveaux des aides avec leur maximum, trois températures par pneu, hauteur de
    caisse en m ou en mm, carrossage ramené à un seul sens, case du joueur trouvée par son identifiant),
    `fake.rs`, `source.rs` (`EvoSource`, `acevo-shm`) ; `reader.rs` généralisé (`PageSet`, `ACC_PAGES`,
    `EVO_PAGES` ; sous Windows toute la zone mappée est copiée, 64 Kio au plus) ; `acc-probe` reconnaît le
    jeu (`--evo`, `--dump` sans nom ni identifiants de voitures) ; exemple `fake-acevo` ; serveur
    `--source acevo`, auto = `[lmu, acc, ac, acevo, iracing]` ; interface : nom, « expérimental », profil
    (pas de Classement). `GameId::AcEvo` existait déjà dans le protocole (`ac_evo`).
    **Vérifié** : tests de disposition (tailles, 70 positions), de conversion (9), de bout en bout
    (`games_acevo.rs` : détecté, enregistré, chronos du jeu, quitté, retrouvé), à l'écran avec le faux jeu.
    **Non vérifié** : tout ce qui touche au vrai jeu — le code Windows de lecture n'a été compilé que par
    la CI ; l'ordre des accélérations ([latéral, longitudinal, vertical] d'après la documentation), les
    sens latéraux (pris comme ceux d'ACC : la carte peut être en miroir), l'embrayage, les deux champs
    « tour valide », le format si le jeu a été mis à jour depuis (accès anticipé).
    **À faire au premier essai du propriétaire** : lire sa session enregistrée comme le 21 nov. pour ACC
    (corrélation volant / accélération latérale, sens de la carte) et corriger.
    **Demande du 22 nov. 11 h : l'écran du volant MOZA KS Pro, avec MOZA Pit House ouvert, et « deux
    volants ».** Étude faite le jour même (rien d'écrit dans le code) :
    - le KS Pro a un écran en bandeau (2,99 pouces ; **780 × 248** dans les fichiers du logiciel du
      fabricant, « 268 × 800 » sur sa page produit). Ce n'est pas un moniteur : il affiche des
      tableaux de bord faits dans l'éditeur de Pit House, envoyés au volant, et alimentés par la
      télémétrie que **Pit House** lit lui-même dans le jeu. Un logiciel tiers ne peut parler au
      volant que Pit House fermé (un seul programme à la fois sur le port de la base) : exclu, le
      propriétaire règle sa base avec Pit House ;
    - ces tableaux de bord sont des fichiers `.mzdash` : du JSON lisible (fenêtre → pages → éléments
      Texte, Rectangle, Image, Jauge linéaire ; la doc du fabricant cite aussi Ellipse, Cadran, Carte),
      chaque propriété pouvant être liée à une expression JavaScript sur des données nommées
      (`v1/gameData/Rpm`, `Gear`, `SpeedKmh`, `Fuel`, `FuelLaps`, `GAP`, temps au tour, pneus intérieur /
      milieu / extérieur, pressions, usure, freins, niveaux TC / ABS, drapeaux, énergie virtuelle… une
      soixantaine relevées dans les tableaux de bord présents sur son PC, dans
      `%LOCALAPPDATA%\MOZA Pit House\_dashes\dashes\<nom>\<nom>.mzdash`, avec une image d'aperçu par
      page). Le fichier nomme les écrans visés (« W17 Display », « W18 Display » — le sien —, « W20
      Display ») : plusieurs volants possibles dans un même fichier ;
    - **voie retenue, à construire** : dans le Studio, un format « écran de volant MOZA (780 × 248) »
      et un export `.mzdash` d'un tableau de bord Corde (valeurs → textes liés, barres → jauges
      linéaires, formes, images, couleurs selon la valeur et « afficher quand… » → expressions), que le
      propriétaire importe dans Pit House. Limites à dire : ce sont les données de Pit House (ses jeux,
      ses champs), pas celles de Corde ; les widgets, la carte, la vidéo et les blocs Corde n'ont pas
      d'équivalent ; format non documenté, à essayer sur son volant (je ne peux pas l'essayer) ;
    - à lui demander : quel est le second volant ; comment il importe un fichier dans Pit House.
    Données lues sur son PC pour ce diagnostic seulement (aucun fichier du fabricant, identifiant
    d'appareil ou image copié dans le dépôt).
    **Écran du volant MOZA : export publié en 1.14.0 (26 nov.), expérimental, jamais vu sur un volant.**
    Publication : CI n° 45787074310 (26 nov.), release `v1.14.0` (installeur, archives du serveur,
    `latest.json`), images `1.14.0` et `latest` dans le registre ; tous les jobs verts sauf le
    contrôle informatif des dépendances (RUSTSEC-2026-0592, toujours sans correctif) ; `games_auto`
    est passé sous Windows cette fois. Un exemplaire du fichier du modèle (`Volant MOZA.mzdash`) a été
    remis au propriétaire pour un essai immédiat sur son KS Pro.
    Le 26 nov., le propriétaire précise : l'écran ne se pilote par autre chose que Pit House fermé,
    « c'est pas grave, fais en sorte qu'on puisse le faire quand même, on laisse la possibilité aux gens
    de le faire ou pas ». Décision (ADR 0021) : **pas de pilote série dans Corde** (base à retour de
    force, protocole non documenté et changeant, impossible à essayer d'ici) ; à la place, le Studio
    **exporte un `.mzdash`**, utilisable avec Pit House ouvert (voie normale) ou, Pit House fermé, avec
    un logiciel tiers qui pilote l'écran (SimHub et le greffon libre AZOM : nommés dans le guide
    seulement, ni livrés ni essayés).
    - **Fait** : `dashdef/mzdash.ts` (exporteur pur : valeurs, barres, textes, panneaux, formes, rampe
      de régime, alertes, temps restant, couleurs par règle et couleurs propres d'une donnée,
      « afficher quand… », style d'un élément ; cinq blocs de Corde sous forme simple ; 46 données
      traduites, 29 laissées de côté et signalées), préréglage `wheel-moza` 780 × 248 (TS et Rust),
      modèle « Écran de volant MOZA » (3 pages, tout s'exporte), bouton sur la carte d'un tableau de
      bord à ce format, dialogue de compte rendu, `docs/VOLANT-MOZA.md`.
    - **Vérifié ici** : forme du fichier contre les clés relevées (enveloppe par type, ombres,
      identifiants < 10 000, contour écrit deux fois, liaisons en deux étapes, clés triées, quatre
      espaces) ; **toutes les expressions exécutées** sur de fausses données et comparées au texte du
      Studio (`formatValue`) et à sa rampe (`rampLit`) ; rien de ce que tape le pilote n'entre dans une
      expression ; à l'écran : création depuis le modèle, export, dialogue (Chromium, simulateur) ; un
      dessin approximatif du fichier pour juger la mise en page.
    - **Non vérifié, à voir sur son volant** : que Pit House importe le fichier (ou le voit dans
      `_dashes\dashes\<Nom>\<Nom>.mzdash`) ; que le volant l'affiche ; la police (Roboto, graisses
      500 / 700) et les tailles de lettres (calculées pour 0,58 em par chiffre) ; la jauge verticale ;
      le clignotement ; les unités réelles de chaque donnée par jeu ; `VirtualEnergy` (part ou
      pourcentage : les deux sont lus) ; le repli du régime quand le jeu ne donne pas de maximum.
    - **À rouvrir après son essai** : usure des pneus (usure ou reste ?), heure en jeu et secteur
      (unité, origine), migration ; les images (dossier commun `images\MD5` de Pit House ou sous-dossier
      `Resource\MD5` d'un fichier exporté) ; un bouton « installer dans Pit House » depuis
      l'application PC (écriture dans son dossier : seulement sur action explicite, et après un essai
      réussi) ; la jauge circulaire et l'ellipse du format, dont les clés sont connues mais pas vues.
    - **Second volant** : toujours pas dit par le propriétaire ; l'export vaut pour tout écran
      780 × 248 (KS Pro, CS Pro), un volant sans écran n'est pas concerné.
    **Demande du 8 décembre (propriétaire, après « un moment » d'essais : « c'est bien »)** : (a) les
    autres jeux ; (b) vérifier que la mise à jour de Le Mans Ultimate (1.5, « mises à jour de leur
    API ») ne casse rien ; (c) revoir le calendrier des courses, le nouveau site donnant plus
    d'informations ; (d) s'inscrire à une course depuis Corde, puisque le nouveau site le permettra.
    - **Faits relevés le 8 déc. (recherche)** : la 1.5 sort le 8 décembre avec le nouveau
      RaceControl.gg (bâti sur RaceOS) ; le site est **en maintenance** ce matin-là (« new RaceControl
      experience will be live on 8th December »), toutes ses adresses rendent la même page d'attente ;
      annoncé : planning complet bien plus détaillé, **inscription aux courses depuis le site**,
      résultats et classements dans le profil. **Aucune API publique** n'est annoncée ; le studio
      demande aux joueurs et aux développeurs de **ne pas** construire ni utiliser d'outils qui se
      connectent à la place du joueur (identifiants Steam ou jeton du jeu) et a mis une limitation de
      débit automatique. Rien d'annoncé sur la mémoire partagée ni sur l'API locale du jeu.
      `lmu.tools/schedule` répond toujours (mis à jour le 8 déc.).
    - **(d) Décision** : Corde **ne s'inscrit pas à la place du pilote** (il faudrait se connecter en
      son nom à une interface non publique : ce que le studio demande d'arrêter, et ce que les règles
      du projet interdisent déjà). À la place : un bouton **S'inscrire** sur chaque course, qui ouvre
      cette course sur RaceControl.gg **dans le navigateur du pilote** (lui est connecté, Corde non) —
      à faire dès que les adresses par course du nouveau site sont connues.
    - **(c) À faire dès que le site est en ligne** : relever la vraie page (copie de diagnostic
      `diagnostics/races/racecontrol.html` chez lui, ou navigateur), réécrire
      `packages/ui/src/races/parse.ts` pour elle, montrer ce qu'elle donne en plus. Tant que la page
      d'attente est servie, la source `racecontrol` ne donne aucune course et Corde s'appuie sur
      `lmu.tools`.
    - **(b) À faire chez lui après la mise à jour** : il lance Corde puis le jeu, roule deux minutes,
      ouvre **Courses**, écrit « c'est fait » ; lire alors son journal, `api/status`, et comparer
      `diagnostics/lmu-api/swagger-schema.json` à la copie d'avant.
    **Demande du 9 décembre au soir** (propriétaire) : « le tableau de mes dernières courses est
    devenu fouillis maintenant qu'on a mis tous les autres jeux, il faut que ce soit plus clair ; je
    n'ai plus aucune image dans le calendrier ; fais une étude sur l'ergonomie pour que Corde soit
    plus intuitive ». PC non relié à ce moment-là : travail fait d'après la copie de son journal
    prise à 19 h 31.
    - **Ce que son journal montre** (17 nov. → 9 déc.) : 73 enregistrements — Assetto Corsa Rally
      29, EVO 22, Le Mans Ultimate 12, Assetto Corsa 5, iRacing 4, Competizione 1 — dont **35 sans
      tour**, et **13 sessions « unknown » de 0 s** d'Assetto Corsa Rally (une après chaque
      spéciale). Bonne nouvelle au passage : les passages de rallye sont bien comptés (sessions de
      5 et 7 « tours », 1.14.1) ; et chaque retour aux stands d'EVO coupe la session (« session
      quittée » puis reconnexion).
    - **Fait en 1.16.0** : `sessions/lib/list.ts` (sessions sans tour mises de côté, jeux comptés,
      groupes par jour, `lastMeaningful`), `SessionsPage.tsx` refaite (boutons par jeu, case
      « sans tour », colonnes réduites, cartes sur téléphone, suppression groupée après
      confirmation), `.gametag` (une teinte par jeu), `StatusPill` et voyant « Jeu » de l'accueil
      au nom du jeu, « Ta dernière session » = la dernière roulée, Courses : « Rappel » au lieu
      d'« Inscrit ». Source Assetto Corsa Rally : plus de connexion sans nom d'épreuve
      (`name_wait` supprimé) et page statique vidée ignorée une fois connecté.
    - **Images du calendrier** : elles ne venaient que des cartes quotidiennes de l'ancienne page
      RaceControl (`parse.ts`, `image`) ; lmu.tools n'en donne pas. Rien de fait en 1.16.0. Plan
      dans `docs/ERGONOMIE.md` : (1) lire chez lui ce que Corde ≥ 1.15.1 reçoit du nouveau site ;
      (2) sinon dessiner le tracé du circuit d'après ses propres tours (`fetchLapSamples`, canaux
      de position, mise en cache par circuit).
    - **Publication de la 1.16.0** : release `v1.16.0` le 9 déc. au soir, CI n° 48402104268, tous
      les jobs verts (576 essais Rust, 678 essais de l'interface). Étude, fiche de présentation et
      guide des jeux synchronisés dans le projet claude.ai. **Pas encore vu chez lui** : sa vraie
      liste dans la nouvelle page, et le correctif d'Assetto Corsa Rally en jeu.
    - **Application iPhone : 1.15.1 et 1.16.0 n'étaient pas parties sur TestFlight** (signalé par le
      propriétaire le 10 déc. : « je ne peux pas télécharger la mise à jour »). Deux pannes
      extérieures, avant toute signature : 1.15.1, l'API d'Apple a répondu 500 au premier appel
      (`GET /v1/bundleIds`) ; 1.16.0, aucune machine macOS de GitHub n'a pris le job (annulé après
      15 min d'attente). Relance unique des jobs en échec de l'exécution iOS de la 1.16.0 le 10 déc.
      à 05 h 40 : **Corde 1.16.0 (50) envoyée, « Upload succeeded »**. La 1.15.1 n'est pas renvoyée
      (la 1.16.0 la contient). **Leçon : une version n'est « publiée » qu'une fois l'exécution iOS
      relue jusqu'au bout** — les 8 et 9 déc. je m'étais arrêté à la CI principale.
    - **Reste de l'étude, dans l'ordre** : images ; regrouper les relances et unifier les noms de
      circuits ; onglets du téléphone avec libellés ; vocabulaire ; accueil par jeu ; réglages.

    **Demande du 15 décembre** (propriétaire) : « regarde pour régler courses en ligne ». PC non
    relié (deux essais) : rien n'a pu être lu chez lui, ni ce qu'il voit, ni ce que Corde reçoit.
    - **Ce qui a été lu d'ici** : la page `lmu.tools/schedule` du 15 déc. à 05 h 12 UTC, **en texte
      seulement** (l'outil de lecture ne rend pas le HTML ; le shell de la session n'a pas accès au
      site). Titres « Special Events », « Online Races », « Weekly Races » (4 cartes), « Daily
      Races » (10 cartes). Une carte : nom, circuit, classes collées (« HYPLMP2GT3 »), Practice /
      Qualifying / Race en minutes, « Split 45 · SR 1.5x / DR 2.0x · open setup · realistic
      damage », « Tue 05:50 in 38m », « then Tue 06:50 · Tue 07:50 », lien « Fuel calculator → ».
      Hebdo ce mardi matin : **« Ran every 180 min », aucun horaire** (semaine finie). Événement
      spécial : « 6 hrs », « Next up », circuit, dates, classes, liens `stint-planner` et
      `poll/new?title=…&from=…&to=…`. Heures en UTC.
    - **Défaut trouvé dans le lecteur (1.16.0)**, sans pouvoir dire s'il se produit chez lui : les
      horaires n'étaient reconnus que si le jour et l'heure tenaient dans un même élément. Si le
      site met le jour, l'heure et le décompte dans trois éléments, **aucune course en ligne n'est
      lue et rien ne le dit** (les événements spéciaux, lus par leur lien, suffisaient à déclarer la
      page « lue »). Tant que l'ancienne page de RaceControl donnait les quotidiennes, cela ne se
      voyait pas. Les balises exactes du site restent **inconnues**.
    - **1.16.1** : horaires cherchés dans le texte entier de la carte, quelles que soient les
      coupures ; classes reconnues collées ; lignes sans lettre ni chiffre ignorées (une flèche
      seule ne devient plus le nom de la carte suivante) ; un titre ferme la carte qui le précède ;
      « 5 min » n'est plus pris pour un décompte. Cartes « Ran every… » gardées sans départ et
      comptées (`over`) : la catégorie dit « terminées pour l'instant ». Cartes vues mais horaires
      non compris comptées (`missed`) : si aucune course en ligne n'a de départ, la source est
      déclarée illisible (encadré, copie `diagnostics/races/lmutools.html`, relecture toutes les
      6 h) **tout en gardant ce qui a été lu**. Encadré propre à RaceControl (nouveau site depuis
      la 1.5). Le sous-titre ne cite plus une page illisible. Essais : la même page reconstruite
      dans quatre balisages (`fixtures/lmutools-page.ts`), 27 essais de plus.
    - **Non vérifié** : le balisage réel de lmu.tools ; ce que répond le nouveau RaceControl à
      Corde (refus par robots.txt ou page non reconnue) ; la correspondance « multiplicateur SR →
      niveau » des quotidiennes de lmu.tools (≤ 1,05 débutant, ≤ 1,45 intermédiaire, au-delà
      avancé), qui devient l'affichage courant maintenant que RaceControl ne donne plus les
      niveaux. **À lire chez lui dès que le PC est relié** : `logs\corde-desktop.log` et
      `diagnostics\races\`.
    - **Publication de la 1.16.1 (`95d661f`), relue jusqu'au bout le 15 déc.** : CI principale
      verte, release `v1.16.1` (installeur Windows, archives et images du serveur, `latest.json`) ;
      Android vert ; iOS vert — « Corde 1.16.1 (51) pour TestFlight », « Upload succeeded ».
    - **15 déc. au soir, « j'ai pas la version pour téléphone »** (propriétaire). « Upload
      succeeded » ne dit que la réception du fichier : ajout d'un contrôle **en lecture seule** de
      l'état des builds chez Apple (`.github/workflows/ios-status.yml`,
      `packaging/ios/asc-builds.mjs`, hors de `apps/mobile/` pour ne pas relancer d'envoi ; ni nom
      ni e-mail demandés à Apple, le journal étant public). Résultat : **1.16.1 (51) traité
      (`VALID`) et proposé aux testeurs (`IN_BETA_TESTING`)** ; un groupe interne, un testeur
      (état `INSTALLED`), distribution automatique, le groupe a ce build. **1.16.0 (50) : 1
      installation, 22 ouvertures** — la relance du 10 déc. lui était donc bien arrivée. Usage du
      build 51 non lu (401 sur cette seule requête). Rien ne retient donc le build côté Apple ;
      reste à voir ce qu'affiche TestFlight sur son iPhone. PC toujours non relié.
    - **15 déc., 22 h 53 : 1.16.1 installée sur l'iPhone, « plus rien ne s'affiche »**. Cause lue
      sur lmu.tools à 21 h 48 UTC : « The published week ended 15 Dec, 09:55. New slots appear
      here once the next week is published. » — **les 4 cartes hebdo et les 10 quotidiennes
      disent « Ran every N min », aucun horaire**. Même chose le mardi 8 déc. : chaque mardi
      après 09 h 55 UTC, lmu.tools n'a plus de course à venir jusqu'à sa publication suivante
      (délai inconnu ; le 8 au soir ce n'était pas fait). RaceControl étant illisible, Corde n'a
      alors **aucune source** : la page ne peut que le dire (1.16.1 : « terminées pour
      l'instant » par catégorie ; pas encore vu sur son téléphone).
    - **Autres calendriers publics regardés le 15 déc. au soir** : `lmuportal.com` a la semaine du
      15 au 21 déc. mais sa page est vide sans JavaScript (données chargées derrière la page :
      hors règle) ; `bop-tourism.com/weekly-races` a la semaine en cours en texte (quotidiennes
      par niveau, « Every 48 min », départs du jour en UTC, spécial avec tous ses départs) mais
      ses conditions n'accueillent que les lectures page par page pour répondre à une question
      et interdisent l'extraction automatique : **pas sans l'accord de son auteur**. L'interface
      locale du jeu (184 adresses relevées le 9 déc.) n'a rien sur le planning en ligne.
      **Décision à prendre par le propriétaire** : demander cet accord, ou accepter le trou du
      mardi. Idée de repli sans source : un rappel saisi à la main.
    **Suivi du 8 décembre au soir (vérification programmée, propriétaire absent, PC non relié) →
    version 1.15.1.**
    - **Faits** : la 1.5 du jeu est sortie (notes officielles : « All new RaceControl.gg website
      including remote sign up for races », « New Daily Race Screen allowing for a wider range of
      events in each category », rien sur la mémoire partagée ni sur l'API locale). Le nouveau site
      est en ligne, mais **il refuse la lecture automatique depuis cette session** (`robots.txt` :
      accueil et `/events/…` fermés à l'outil de lecture utilisé ici ; le matin même, la page de
      maintenance se lisait). **Je n'ai donc vu ni sa page ni son `robots.txt`** : j'ignore si la
      fermeture vise tous les programmes (`*`) ou seulement certains, et si le planning est encore
      dans le HTML de l'accueil. `lmu.tools/schedule` répond et liste toujours hebdomadaire,
      quotidiennes et événement spécial, mais sa semaine publiée finissait le 8 déc. à 09:55 UTC
      (« new slots appear once the next week is published ») : la page Courses peut être sans
      départ à venir tant que la semaine suivante n'y est pas.
    - **Décision : Corde suit le `robots.txt` des sites qu'elle lit** (serveur :
      `races/robots.rs` + `races/sources.rs` ; téléphone : `races/robots.ts` +
      `mobile/schedule.ts` ; mêmes 36 exemples des deux côtés). Fermé → page non lue, état
      `refused`, dit dans la page Courses. Pas de fichier (4xx) → lue. Site incapable de répondre →
      non lue, question reposée 10 min plus tard. Demandé au plus une fois par jour et par site.
      Raison : le studio demande aux outils tiers d'arrêter de solliciter RaceControl ; Corde lisait
      son accueil toutes les 10 min.
    - **Aussi** : une page signalée sans course n'est relue que toutes les 6 h (ou sur
      « Actualiser ») ; lien **S'inscrire sur RaceControl.gg** dans « Mes courses »
      (`REGISTER_URL = https://www.racecontrol.gg/`, ouvert par le navigateur du pilote) ; textes
      « l'inscription se fait dans le jeu » corrigés ; les mises à jour de bibliothèques du matin
      sont publiées avec.
    - **Reste à faire pour (c) et pour un lien par course, et il faut le PC du propriétaire** :
      (1) lire son journal (`planning des courses : … robots.txt … ferme …` ou `aucune course
      reconnue`) et, s'il existe, `diagnostics/races/racecontrol.html` : c'est la vraie page du
      nouveau site telle que Corde la reçoit ; (2) avec son accord, ouvrir le site dans le
      navigateur intégré pour relever l'adresse d'une course et ce qu'elle montre ; (3) seulement
      si le site accepte d'être lu ET que le planning est dans la page : adapter
      `packages/ui/src/races/parse.ts` (nouvelle page, nouveaux champs) et pointer « S'inscrire »
      sur la course. Si le planning n'est servi que par une interface de données derrière la
      page, **ne pas l'appeler** (règle du projet, et demande du studio) : garder lmu.tools et le
      lien. Vérifier aussi que le lecteur de lmu.tools tient toujours (sa page de référence dans
      les essais s'appelle `lmutools-assumed.html` : jamais confrontée à la vraie page ici).
    - **(b) vu en partie le 9 déc.** (il écrit « c'est bon la mise à jour est sortie » ; PC relié ;
      journal, copie de l'API locale et fiche Steam du jeu lus par le pont) : le jeu a été mis à jour
      le 9 déc. à 19 h 20 (build Steam 27233001) et lancé à 19 h 27 avec **Corde encore en 1.14.1**.
      La mémoire partagée `LMU_Data` est trouvée, **même taille qu'avant** (324 824 octets, treize
      ouvertures depuis le 12 nov.) ; le jeu est détecté ; l'API locale répond (184 chemins) et
      **les 14 adresses que Corde lit y sont toujours, en `GET`**. **Pas vu en piste** : il est
      resté dans les menus (« TestDay, 0 voitures ») moins de deux minutes, aucune session
      enregistrée. Reste donc à voir une session roulée (chronos, pneus, classement).
      La page Courses n'a pas été ouverte depuis le 3 déc. : rien de neuf sur RaceControl de ce
      côté. Aucun dossier `diagnostics/dirt-rally-2` : DiRT pas encore essayé.
    - **Règle tenue le 9 déc.** : le nouveau RaceControl refuse la lecture automatique depuis cette
      session ; je ne le contourne pas avec le navigateur du propriétaire. Ce qui renseigne
      légitimement : le journal de Corde 1.15.1 chez lui (ce que le `robots.txt` du site dit à
      Corde, puis la copie de la page si elle est lue), et ce que lui-même voit en ouvrant le
      site (l'adresse d'une page de course).
    - **Publication de la 1.15.1** : release `v1.15.1` le 8 déc. à 18:12 UTC (8 fichiers), images
      `1.15.1` et `latest` ; tous les jobs verts, **y compris le contrôle des dépendances** (plus
      aucun avis ouvert) ; Android vert, iOS en cours à l'heure de cette note. 575 essais Rust,
      664 essais de l'interface. Fiche de présentation et guide des jeux synchronisés dans le
      projet claude.ai ; pas les autres documents (TESTING-ON-PC, SERVEUR, SYNOLOGY, ANDROID,
      IOS, ARCHITECTURE, sécurité).
    **DiRT Rally 2.0 : publié en 1.15.0 (8 déc.), expérimental, rien n'est vérifié face au jeu.**
    Crate `corde-dirt` (`packet.rs`, `convert.rs`, `source.rs`, `capture.rs`, `fake.rs`), outil
    `dirt-probe` (`--port`, `--seconds`, `--dump`, `--read FICHIER [--csv]`), exemple `fake-dirt`,
    `--source dirt`, `--dirt-udp-port` (20780), `--no-dirt-capture`, détection automatique
    `[lmu, rf2, acc, ac, acevo, acrally, iracing, dirt]`, `GameId::DirtRally2` (`dirt_rally2`), tests
    `dirt_frames.rs` (15) et `games_dirt.rs`, script `packaging/bump-version.py` (le numéro de
    version partout où il est écrit). Décisions : ADR 0020 § J ; sécurité : SECURITY-MODEL §5 bis-5.
    Publication : CI n° 47994371828 (8 déc.), release `v1.15.0` (installeur, archives du serveur,
    `latest.json`), images `1.15.0` et `latest` dans le registre ; tous les jobs verts sous Linux
    et Windows (les essais sur de vrais datagrammes passent sous Windows), iOS et Android aussi ;
    seul le contrôle informatif des dépendances est rouge.
    **Dépendances mises à jour le 8 déc., après la 1.15.0, PAS ENCORE PUBLIÉES** (ce contrôle
    signalait des correctifs désormais disponibles) : `serde_json` 1.0.157 (RUSTSEC-2026-0649 et
    -0650 : un JSON très imbriqué pouvait faire déborder la pile), `url` 2.5.9 avec
    `form_urlencoded` 1.2.3 (RUSTSEC-2026-0592, attendu depuis le 22 nov.), `cookie` 0.18.3
    (RUSTSEC-2026-0594), `parquet` et `arrow-*` 59.3.3 (RUSTSEC-2026-0595 ; Corde n'écrit pas de
    Parquet chiffré), dans les deux fichiers de verrouillage ; 568 essais Rust verts avec. **Publiées avec la 1.15.1** (8 déc. au soir).
    - **Ce que le pilote doit faire** : ajouter dans
      `Documents\My Games\DiRT Rally 2.0\hardwaresettings\hardware_settings_config.xml`, sous la ligne
      `<udp enabled=…`, la ligne `<udp enabled="true" extradata="3" ip="127.0.0.1" port="20780"
      delay="1" />` (jeu fermé). Vérifié par recoupement seulement : les jeux de cet éditeur acceptent
      plusieurs lignes `<udp>`.
    - **Non vérifié, tout est à voir en jeu** : que le jeu envoie bien vers les deux ports ; comment
      il dit l'arrivée (quatre façons guettées, voir `convert.rs`) ; si le chrono tourne pendant le
      compte à rebours ; où la distance lit zéro ; l'ordre des roues ; les champs « incertains » ; ce
      qu'il envoie dans ses menus, en pause, pendant un replay ; le rallycross.
    - **Comment le vérifier sans rien lui demander de technique** : la source garde une copie des
      paquets dans `%LOCALAPPDATA%\Corde\diagnostics\dirt-rally-2\packets-*.bin` ; la lire par le
      pont, puis `dirt-probe --read <fichier>` (ou `--csv`) ici. Lui demander deux passages complets
      de la même spéciale, Corde ouverte.
    - **Ensuite** : une table longueur → nom de spéciale et régime → voiture quand des relevés le
      permettent ; un bouton qui ajoute la ligne au fichier du jeu (action explicite, copie de
      sauvegarde) ; DiRT Rally et DiRT 4 (même famille de paquets) ; retirer la copie des paquets une
      fois le jeu vérifié.
    **Étude du 26 nov. (gardée pour mémoire ; le code a suivi le 8 déc.)** — Le propriétaire
    demande « les autres jeux », « le prochain ça serait ac rallye » : Assetto Corsa Rally est déjà là
    (1.12.0), lu donc comme « un jeu de rallye » → DiRT Rally 2.0, premier jeu à **télémétrie UDP**.
    - **Côté jeu** : rien n'est publié tant que le pilote n'a pas modifié
      `Documents\My Games\DiRT Rally 2.0\hardwaresettings\hardware_settings_config.xml`, ligne
      `<udp enabled="true" extradata="3" ip="127.0.0.1" port="20777" delay="1" />`. Corde ne modifie
      pas ce fichier d'elle-même (étape à la main dans le guide ; un bouton, plus tard, sur action
      explicite et avec copie de sauvegarde).
    - **Paquet (`extradata="3"`)** : 66 nombres `f32` petit-boutiste, 264 octets (64 = 256 octets
      pour le premier DiRT Rally ; `extradata` 0 → 17 nombres, 1 → 38). Trois sources concordent sur :
      0 temps de session, 1 temps de la spéciale (s), 2 distance dans la spéciale (m), 3 distance
      totale, 4–6 position, 7 vitesse (m/s), 8–10 vitesse, 11–13 vecteur de roulis, 14–16 vecteur de
      tangage, 17–20 débattements, 21–24 vitesses de débattement, 25–28 vitesses de roue (ordre
      **AR G, AR D, AV G, AV D**), 29 accélérateur, 30 direction, 31 frein, 32 embrayage, 33 rapport
      (0 = neutre ; marche arrière : négatif ou 10 selon les sources), 34–35 g latéral et longitudinal,
      36 tour, 37 régime (**÷ 10**), 39 position, 51–54 températures de frein (même ordre), 60 nombre
      de tours, 61 longueur (m), 62 dernier temps, 63 régime maximal (÷ 10). **Moins sûrs** (repris de
      l'ancien format commun de l'éditeur, à confirmer en jeu) : 43 antipatinage, 44 ABS, 45–46
      carburant et capacité, 47 dans les stands, 48 secteur, 49–50 temps de secteur, 55–58 pressions
      (psi), 59 tours faits, 64 régime de ralenti, 65 nombre de rapports.
    - **Ce que le jeu ne publie pas** : températures et usure des pneus, eau, classement, noms
      (voiture, spéciale, pilote), écarts.
    - **À décider avant d'écrire** : (1) **un port à l'écoute** — nouveauté pour le modèle de
      sécurité : `127.0.0.1` seulement, lecture seule, aucune réponse envoyée, taille des paquets
      bornée, valeurs non finies écartées ; (2) **conflit de port** : un seul programme écoute un port
      UDP, et Pit House ou un autre outil peut déjà tenir le 20777 → Corde prend un port à elle et le
      guide fait ajouter une **seconde** ligne `<udp …>` (à vérifier : le jeu en accepte plusieurs) ;
      (3) **détection** : pas de zone mémoire à chercher, le jeu « tourne » quand des paquets
      arrivent ; (4) **spéciale = tour**, comme Assetto Corsa Rally : départ quand le temps de la
      spéciale quitte 0, arrivée quand la distance atteint la longueur ou que le dernier temps
      change ; temps officiel = champ 62 s'il est donné, sinon le temps observé ; (5) nom de la
      spéciale absent : la désigner par sa longueur.
    - Sources lues (faits seulement, aucun code repris) : la documentation d'une bibliothèque Rust
      de lecture de ces paquets, un fil de discussion de la communauté du premier jeu, le guide d'un
      fabricant de bases pour l'activation.
    **rFactor 2 : publié en 1.13.0 (22 nov.), expérimental, rien n'est vérifié face au jeu.**
    Publication : CI n° 45012140529 (22 nov. midi), release `v1.13.0`, images `1.13.0` et `latest`
    dans le registre. Le code Windows de lecture compile et `games_rf2` passe sous Windows. **Deux
    points relevés par cette CI** : (1) le test `games_auto` a échoué une fois sous Windows
    (« timeout waiting for two laps of Assetto Corsa ») puis est passé au second essai, sans
    changement : test fragile sous Windows (sans doute une perte passagère de la source pendant
    qu'un fichier du faux jeu est remplacé, donc une nouvelle session) — à durcir ; (2) le contrôle
    informatif des dépendances signale RUSTSEC-2026-0592 (crate `url` 2.5.8, débordement de pile de
    `Url::origin()` sur des adresses `blob:` imbriquées) : pas de version corrigée disponible ce
    jour-là, le code de Corde n'appelle pas cette fonction (dépendance indirecte) — mettre à jour
    dès qu'un correctif existe.
    **Tutoriel de mise à jour du NAS** : `docs/MISE-A-JOUR-NAS.md` (demandé le 22 nov.) ; la première
    mise à jour réelle par ces étapes est celle de la 1.13.0, à faire par le propriétaire : noter ce
    que la fenêtre « Créer » affiche (téléchargement ou non) et corriger le guide au besoin.
    Demande du propriétaire (22 nov. 0 h 34, avec la liste de sa bibliothèque Steam, 495 jeux) : faire
    les autres jeux. Ordre retenu d'après la liste : rFactor 2, puis Automobilista 2 et Project CARS 2
    (une même mémoire partagée, `$pcars2$`, option à activer dans le jeu), RaceRoom (`$R3E`, rien à
    activer), puis les jeux UDP (F1 24 / 2021, DiRT Rally 2.0 / DiRT Rally / DiRT 4, Forza Motorsport et
    Horizon 4 / 5, BeamNG) — à étudier avec le modèle de sécurité (écouter un port UDP sur 127.0.0.1
    seulement). Sans interface connue : Automobilista 1, rFactor 1, RENNSPORT, WRC 6 / 7 / 10. Camions
    (ETS2 / ATS) : à part, seulement s'il le demande.
    `corde-lmu`, module `rf2` (`layout.rs`, `reader.rs`, `convert.rs`, `fake.rs`, `source.rs`), outil
    `rf2-probe`, exemple `fake-rf2`, `--source rf2`, `--rf2-shm DOSSIER`, détection automatique
    `[lmu, rf2, acc, ac, acevo, acrally, iracing]`, tests `rf2_frames.rs` (6) et `games_rf2.rs`,
    référence `reference/rf2-shared-memory-layout.txt`. Principe (ADR 0020 § I) : les deux zones du
    plugin sont remises dans la forme du bloc de Le Mans Ultimate, puis lues par son convertisseur ;
    comparaison champ par champ faite (188 champs : tous à la même place sauf six, décalés de 8 octets).
    Interface : nom, « expérimental », profil sans Électronique. **Non vérifié** : tout ce qui touche
    au vrai jeu (le code Windows de lecture n'est compilé que par la CI ; l'étape d'activation du
    plugin vient de la documentation d'outils tiers ; la cadence réelle des écritures). **À faire au
    premier essai du propriétaire** (le jeu n'est pas installé chez lui au 21 nov.) : lire sa session.
    **Suite** : Automobilista 2 / Project CARS 2.
    **Assetto Corsa Rally : ne marchait pas chez le propriétaire, corrigé en 1.14.1 (27 nov.).** Il
    essaie le jeu le 27 nov. : « j'ai aucune info ». Lu sur son PC (journal, `/api/status` par le
    navigateur de l'application, avec son accord à chaque chargement) : Corde 1.14.0 ouvrait bien les
    pages du jeu mais répondait « pas d'épreuve en cours » en boucle ; aucune session Assetto Corsa
    Rally n'avait jamais été enregistrée. Le journal montre aussi qu'**aucun autre jeu que Le Mans
    Ultimate et Assetto Corsa EVO n'a été détecté depuis le 22 nov.** : son « tout a l'air de
    fonctionner » du 26 nov. ne valait donc pas pour Rally, rFactor 2, ni un nouvel essai de
    Competizione, du premier Assetto Corsa ou d'iRacing — à lui redemander jeu par jeu.
    - **Relevé** : il a collé deux blocs PowerShell (lecture seule des trois pages, copie dans
      `diagnostics\acrally` et `acrally2` de Corde, noms effacés) : quatre copies en roulant, deux en
      pause, deux autres en roulant (il n'était pas encore revenu au menu). Détail : ADR 0020 § H,
      amendement. Les copies ne sont pas dans le dépôt.
    - **Corrigé** : `rally/convert.rs` (`normalised`, `clock_ms`), `rally/source.rs` (plus de statut ;
      `idle_timeout` ; pages qui doivent bouger), faux jeu fidèle au relevé, tests. Rejoué en local
      sur ses copies : tout le direct est juste.
    - **Reste à voir avec lui, en roulant** : que la session s'ouvre, que le départ et l'arrivée d'un
      passage sont comptés avec le chrono du jeu, ce qui se passe au retour au menu (la session doit
      se fermer en une minute au plus), la carte.
    - **À faire ensuite** : la même vérification par relevé pour rFactor 2 et le premier Assetto
      Corsa dès qu'il les lance ; un bouton « copie de diagnostic » dans Corde pour ne plus passer par
      PowerShell.
    Publication : CI n° 46032823852 (27 nov.), release `v1.14.1` à 17 h 37 (heure de Zurich), images
    `1.14.1` et `latest` ; 549 tests Rust (69 suites) en local et sur les deux systèmes ; seul le
    contrôle informatif des dépendances reste rouge (RUSTSEC-2026-0592).
    Historique : publié en 1.12.0 (22 nov.), expérimental, écrit sans le jeu.
    `corde-acc`, module `rally` (`convert.rs`, `source.rs`, `fake.rs`), `--source acrally`, détection
    automatique `[lmu, acc, ac, acevo, acrally, iracing]`, `acc-probe`, exemple `fake-acrally`, tests
    `rally_frames.rs` (10) et `games_acrally.rs` ; `GameId::AcRally` (`ac_rally`) ; interface : nom,
    « expérimental », profil sans Classement, Écarts ni Électronique, carte d'un tracé ouvert
    (`TrackLearner.open`). Le suivi des tours (`corde-core`) a quatre règles de plus, valables pour
    tous les jeux : un « tour » passé entièrement aux stands n'en est pas un ; un tour abandonné n'est
    rapporté qu'après 3 s en piste ; un compteur qui « rattrape » n'est le même tour que si la voiture
    n'est pas passée par les stands ; une source qui renseigne `count_lap_flag` compte elle-même ses
    tours (jamais chronométrés par Corde à sa place). Documenté pour le pilote (JEUX.md, PRESENTATION,
    TESTING-ON-PC, CHANGELOG, ADR 0020 § H). Les widgets Freins et Électronique affichent « — » quand
    le jeu ne donne pas la répartition de freinage (`frontBias` : 0 à l'arrière = inconnu).
    **À faire au premier essai du propriétaire** : lire sa session enregistrée (un tour par passage ?
    temps du jeu ? carte dans le bon sens ?) et corriger ; le départ et l'arrivée sont le premier point.
    **Serveur du NAS du propriétaire, 21 nov. au soir.** Sa mise à jour vers 1.11.0 avait échoué : image
    importée puis lancée par « Exécuter » (section Image), ce qui a créé un conteneur à part
    (`corde-server-1`, sans données, port 8471 du conteneur sur un port au hasard du NAS) pendant que
    le projet `corde` (1.4.0) restait arrêté. Réparé avec lui dans le navigateur (lui connecté au NAS,
    accord explicite pour chaque geste) : conteneur à part arrêté et supprimé, ligne `image:` du projet
    passée à `corde-server:1.11.0`, projet recréé ; vérifié par le journal du PC (8 sessions envoyées,
    appairage intact). Relevé à cette occasion (Container Manager 24.0.2) : menu **Action** du projet =
    Créer, Démarrer, Arrêt, Redémarrer, Nettoyer, Supprimer, Ouvrir le terminal ; l'onglet
    **Configurations YAML** est en lecture seule tant que le projet tourne ; **Sauvegarder** ne propose
    « Créer et démarrer le projet (reconstruire l'image) » que s'il voit un changement ; son Compose est
    la version 2.
    **Mise à jour simplifiée (1.12.0, ADR 0017 amendée).** Le job `version` de la CI pousse les deux
    images de la release dans `ghcr.io/dultra123/corde-server` (`:<version>` et `:latest`, x64 et
    arm64) ; `compose.yaml` et le guide prennent `:latest` avec `pull_policy: always` ; mettre à jour =
    projet → **Arrêt**, puis **Action → Créer**. Le fichier d'image reste dans les releases (NAS sans
    Internet, DSM 7.0 / 7.1). Écartés : un bouton de mise à jour dans le serveur lui-même et toute mise
    à jour automatique (voir l'ADR). **Publié le 22 nov.** (CI n° 44960036732) : release `v1.12.0`,
    images `1.12.0` et `latest` dans le registre (x64 et arm64 sous la même étiquette), paquet
    **public** d'emblée (vu sur sa page GitHub). La prise de l'image sans compte n'a pas pu être
    essayée d'ici (registre hors de portée de cet environnement). **Fait sur le NAS du propriétaire le
    22 nov. vers 0 h 45** (à sa demande, lui connecté au NAS, chaque geste approuvé par lui) : projet
    arrêté (bouton **Arrêt** du détail du projet), texte remplacé (ligne `image:` du registre et
    `pull_policy: always`), **Sauvegarder** → « Créer et démarrer le projet (reconstruire l'image) » →
    le NAS a **pris l'image dans le registre sans compte** (`corde Pulled`), `Container corde
    Started`, `Exit Code: 0`. Côté PC (passé en 1.12.0 par le bouton à 0 h 32) : plus aucune ligne
    « server unreachable » après le redémarrage. Relevé : l'éditeur du texte du projet est un
    éditeur Monaco dans un composant qui ne prend en compte une saisie qu'au relâchement d'une vraie
    touche (d'où les saisies « affichées mais pas enregistrées » de la réparation) ; le détail du
    projet a, en haut à droite, le bouton **Arrêt** / **Démarrer** et le menu **Action**.
    **Reste à vérifier** : la mise à jour en deux clics elle-même (Arrêt, puis Action → Créer) quand
    une image plus récente existe, à la prochaine version — le guide suppose que « Créer » la
    télécharge (`pull_policy: always`, Compose v2) ; corriger le §11 du guide si ce n'est pas le cas.
    Ce qui est établi pour Rally (lecture de deux lecteurs libres, rien n'est vérifié en jeu) :
    - mêmes noms de pages qu'ACC (`Local\acpmf_*`) et même disposition des pages physique et graphique ;
      la page statique est écrite tard (zéros au début) et sa version du jeu est vide : le jeu se
      reconnaît à ses **températures en kelvins** (air > 200) — les sources ACC et AC doivent alors
      refuser ces pages ;
    - menus : page graphique entièrement à zéro ; ligne de départ : chrono (`i_current_time`) à 0, qui
      part au franchissement ; arrivée : le chrono se fige alors que `distance_traveled` continue ;
      pause, zone d'arrêt et replay : page physique à zéro (sauf le compteur) ; relance : chrono à 0 ;
    - modèle retenu sans toucher au suivi des tours (`LapTracker`) : une spéciale = un tour.
      `lap_number` = départs − 1 (−1 avant le premier), frontière à chaque départ ; à l'arrivée
      `laps_completed` + 1 et `last_lap_s` = chrono figé (branche « compté sans compteur » du suivi) ;
      hors spéciale `in_pits` = vrai (rien n'est rapporté pour l'attente) ; une relance en cours de
      spéciale donne un tour « abandonné » ; longueur = `track_spline_length` si le jeu la donne, sinon
      0 (le suivi ne vérifie alors pas la fin de tour) ;
    - interface : carte d'un tracé ouvert (ne pas refermer la boucle), profil sans Classement ni Écarts.
  - **1.10.0 (21 nov.) — un profil par jeu, une interface de départ par jeu.** Demande du propriétaire
    (21 nov., 19 h 17) : « un système de profil en fonction du jeu […] Corde détecte le jeu et ouvre les
    profils en question », et des interfaces par jeu « iRacing ne transmet pas les températures des pneus,
    on ne les met pas, mais ça peut être rajouté après ». Tout est dans l'interface, rien dans le serveur
    ni dans le protocole :
    `store/game-profiles.ts` (un profil par jeu et par appareil, `localStorage` `corde.gameProfiles.v1` :
    disposition PC, disposition téléphone, tableau de bord, affichage du Direct ; `active` = dernier jeu
    vu, conservé ; `detect` remet le profil, `remember` garde ce qui est choisi, `choose` et `reset` pour
    les réglages ; la démonstration n'est pas un jeu, le simulateur compte pour Le Mans Ultimate) ;
    `lib/games.ts` (`GameTraits` : ce que chaque jeu publie en roulant ; `PROFILE_GAMES`) ;
    `dashboard/defaults.ts` (`gameLayouts` : « Course » sans les widgets sans données, les autres se
    partagent la ligne ; identifiants fixes `game-<jeu>-desktop|mobile`, date 0 pour qu'une version
    modifiée ailleurs gagne à la synchronisation) ; `dashdef/builtin.ts` (`cordePages` : le tableau de
    bord « Corde » sans « Pneus & freins » pour iRacing) ; `dash/blocks/course.tsx` (pas de case
    « Pneus ») ; `dashboard/GameProfilesSection.tsx` (Réglages → Profils par jeu).
    **Vérifié** : tests (profils : 10, section des réglages : 3, dispositions proposées : 4, tableau de
    bord par jeu : 3) ; à l'écran avec le faux flux iRacing (PC : disposition « iRacing » sans Pneus ni
    Freins ; tableau de bord à trois pages ; téléphone : pas de case Pneus ; aucune erreur de console).
    **Non vérifié** : face aux vrais jeux, et le passage d'un jeu à l'autre sur le PC du propriétaire.
    **Suite demandée** : Assetto Corsa EVO puis Assetto Corsa Rally (installés chez lui) ; camions
    (ETS2 / ATS) seulement s'il le demande ; rFactor 2, AMS2, RaceRoom, F1, Forza, EA WRC ensuite.
  - **1.9.1 (21 nov.) — premier essai en jeu d'ACC et d'iRacing par le propriétaire, corrections.** Le
    propriétaire a roulé avec la 1.9.0 : quatre sessions d'essai iRacing (Spa, Ferrari 488 GT3 et Audi R8
    LMS, 3 tours chronométrés) et une session ACC (Imola, Ferrari 296 GT3, 7 tours). Son retour : ACC
    « a l'air de fonctionner », iRacing « pas vraiment d'info ». Les sessions enregistrées et le journal ont
    été lus sur son PC, et comparés à une de ses sessions Le Mans Ultimate au même circuit (Spa).
    **Ce que les données montrent** — détection, enregistrement et chronos officiels justes dans les deux
    jeux (mise à jour 1.6.0 → 1.9.0 faite par le bouton). iRacing : aucune position publiée en roulant
    (`Lat` / `Lon` n'existent que dans ses fichiers de télémétrie) → carte vide ; températures, pressions et
    usure des pneus figées (le jeu ne les met à jour qu'aux stands) ; lacet de signe opposé à LMU ;
    accélération verticale avec la pesanteur ; `SteeringWheelAngleMax` = course totale du volant (514°).
    ACC : accélération latérale, lacet et cap de signe opposé, carte en miroir (Imola tourne à gauche, elle
    était dessinée tournant à droite), embrayage inversé, « track config » pris pour un tracé, « Gt3 ».
    **Corrigé** : `corde-iracing::odometer` (position par la vitesse et le cap, recalée à chaque passage de
    ligne, mémoire du tracé pour une voiture déplacée ; sur les données réelles : un tour se referme à
    5–7 m sur 6,9 km, et le tracé reconstruit de Spa se superpose à celui de LMU à 17 m près, même
    orientation), signes et amplitude du volant, secteurs regroupés en trois, catégorie déduite du nom de
    la voiture ; `corde-acc` : miroir de l'axe z, signes, embrayage, `tracks::layout`, `tracks::pretty`
    (mots à chiffre et sigles en capitales) ; carte de l'interface : une position nulle n'apprend rien, le
    pilote aussi est placé d'après son avancée quand sa position n'est pas connue. Vu en ouvrant le
    direct sur un faux iRacing (`cargo run -p corde-iracing --example fake-iracing`) : les réglages (TC,
    ABS, cartographie) n'étaient affichés que si le jeu donne leur maximum, ce que seul LMU fait →
    `setting()` accepte un niveau sans maximum ; freins à « 0° » → `brakeTemp()` ; la voiture était nommée
    par l'identifiant du jeu (`vehicle_model`) → nom lisible ; écarts entre places par meilleur tour hors
    course. 507 essais Rust, 595 de l'interface. **Non vérifié** : ces
    corrections n'ont pas encore été revues en jeu ; le premier Assetto Corsa reprend celles d'ACC sans
    essai ; répartition de freinage ACC (valeur brute, décalage par voiture non appliqué) ; carburant ACC
    resté constant à 62 L pendant la session (consommation désactivée dans le jeu, ou mesure à revoir) ;
    classement iRacing avec d'autres voitures. **Prochaine étape** : le propriétaire refait un essai avec
    la 1.9.1 (carte iRacing après un tour, carte ACC dans le bon sens) et dit ce que la voiture affichait
    comme répartition de freinage dans ACC.
  - **1.9.0 (17 nov.) — iRacing, expérimental.** Suite de la demande du 16 nov. (tous les jeux, détection
    automatique). Module `crates/corde-iracing` (ADR 0020, § D) : `layout` (en-tête de 112 octets, lignes de
    table de 144), `vars` (`VarTable`, `Row` : les mesures lues par nom, jamais crues sur parole), `yaml`
    (lecteur du texte de session qui ne refuse rien, `anonymise` par liste blanche), `session`
    (`SessionDesc`), `reader` (`RawMap` : `WindowsMap` en lecture seule, `FileMap`, `MemMap` ; `Image` pour
    les essais et la copie de diagnostic), `convert` (`Converter` : compteur de tours attendu avec son
    temps, temps périmé retiré, compteurs tenus hors de la piste, position GPS en mètres, classement,
    écarts), `source` (`IracingSource`), `fake`, outil `iracing-probe` (`--dump`, `--file`, `--vars`).
    Serveur : `--source iracing`, `--iracing-shm` (caché), détection `lmu`, `acc`, `ac`, `iracing`.
    Interface : nom du jeu, mention « expérimental » ; carte du circuit : `carPoint` place une voiture sans
    coordonnées d'après son avancée sur le tour. Vérifié : essais du module (15 + 7, dont les tours passés
    par le vrai `LapTracker` dans les deux façons possibles de compter du jeu, un tour refusé, un temps qui
    n'arrive pas, la sortie de la voiture), `games_iracing.rs` (détecté, enregistré sous `game: iracing`,
    tours aux temps du jeu, session quittée puis retrouvée), 594 essais de l'interface. Au passage,
    `corde-acc` reçoit la même règle : à l'échéance de l'attente, un temps resté inchangé n'est plus
    attribué au tour qui vient de finir (sauf s'il vaut exactement sa durée). **Non vérifié** :
    tout ce qui touche au vrai jeu — le code Windows (`WindowsMap`) n'est compilé que par la CI et n'a
    jamais lu la mémoire du jeu ; compte des tours à la sortie des stands, sens des accélérations et du
    volant, angle maximal du volant, orientation de la carte. **Prochaine étape** : le propriétaire lance
    `iracing-probe.exe --dump` dans une session d'essai, ou roule quelques tours avec Corde ouvert.
  - **1.8.1 (17 nov.) — revue de sécurité.** Demandée par le propriétaire (17 nov., 17 h 18 : « vérifier
    tout le code pour voir s'il y a des failles qu'un hacker puisse exploiter »). Tout relu sans agent :
    serveur, coquille, interface, applications, CI, image, dépendances. Compte rendu :
    `docs/SECURITY-MODEL.md` §10 (13 constats, aucun critique). Fait : en-têtes de protection du navigateur
    sur toutes les réponses (`guard::security_headers` : cadres, politique de contenu, `nosniff`, CORP) ;
    origines resserrées (`net::origin_kind` : la page d'un autre port de la boucle locale n'est plus de
    confiance, `--dev-origins` pour le développement ; l'origine de l'application Android refusée depuis
    la machine elle-même) ; routes fermées par défaut (`guard::route_access`) ; boucle d'acceptation
    propre (`serve.rs` : délai de 30 s sur l'en-tête, 512 connexions, 128 par adresse) ; noms de
    périphériques de Windows (`corde_core::fsname`, dispositions, fichier `base`) ; dispositions bornées ;
    serveur Corde (`hub/receive.rs` : noms validés avant le disque, position sans dépassement, salle
    d'attente bornée et nettoyée, décodage un par un ; dernier administrateur sous verrou ; WebSocket
    d'un appareil révoqué à l'instant) ; lien PC → serveur sans redirection ; analyse sérialisée et gardée
    15 s pour la session en cours, canaux dédoublonnés, 30 appels LLM par heure ; `?server=` limité au
    réseau de la maison ; `rusqlite` 0.41 (SQLite 3.54.1, RUSTSEC-2026-0459), version minimale de Rust
    1.89 ; actions GitHub épinglées sur un commit. Vérifié : 479 essais Rust, 592 de l'interface, les
    scripts de capture dans Chromium (aucune erreur de console sous la politique de contenu) pour
    l'accueil, la fenêtre de bureau simulée, OBS, le Studio, le serveur Corde, les sessions, l'ingénieur,
    les courses et l'aperçu de l'application. **Non vérifié** : la vraie fenêtre de bureau sous Windows
    avec la politique de contenu (son canal de commandes passe par `http://ipc.localhost`, autorisé, et
    se replie sinon sur un autre canal : lu dans le code de Tauri 2.12.5, pas essayé) ; un vrai iPhone et
    un vrai Android contre un PC en 1.8.1 (les essais du serveur jouent leurs origines). **À faire par le
    propriétaire** : réglages de sécurité du dépôt GitHub (§10).
  - **1.8.0 (17 nov.) — le premier Assetto Corsa.** Le propriétaire a dit (17 nov., 5 h 25) posséder tous
    les jeux de la liste « et d'autres » : chaque adaptateur pourra être vérifié chez lui. Fait dans le
    module `corde-acc` (ADR 0020, § C bis) : `GraphicsAc` (sa page de session, 296 octets, décrite d'après
    le `sim_info.py` fourni avec le jeu — le lecteur libre `simetry` la donne à tort identique à celle de
    Competizione), `GraphicsAc::upgrade`, `Game` (les deux jeux, reconnus au numéro d'interface),
    conversion commune avec ce que seul ce jeu publie (longueur et tracé du circuit, trois températures
    par pneu, usure, charge, carrossage, hauteurs de caisse, gomme), `AccSource::assetto_corsa`,
    `--source ac`, détection automatique `lmu`, `acc`, `ac`, `GameId::Ac` au protocole, `acc-probe` pour
    les deux jeux. Vérifié : essais du module (10 + 6), `games_auto.rs` (après Competizione, une session
    du premier Assetto Corsa est reconnue et enregistrée sous `game: ac`). **Non vérifié face au jeu.**
    **Prochaine étape convenue** : le propriétaire roule quelques tours dans Competizione et dans Assetto
    Corsa avec Corde ouvert ; on corrige d'après ce qu'il voit (ou d'après une copie `acc-probe --dump`),
    puis iRacing.
  - **1.7.0 (17 nov.) — plusieurs jeux, détection automatique.** Demande du propriétaire (16 nov.,
    23 h 58) : la télémétrie « sur tous les jeux de course de manière automatisée ». Décision : ADR 0020 ;
    guide `docs/JEUX.md` (état de chaque jeu, ce qui marche avec chacun, comment aider à vérifier). Fait :
    `corde_core::AutoSource` (un adaptateur par jeu, le premier dont le jeu est en piste devient actif ;
    perdu, on regarde de nouveau tous les jeux) ; `--source auto` cherche Le Mans Ultimate puis Assetto
    Corsa Competizione, `--source acc` l'impose ; nouveau module `corde-acc` (miroir exact des trois pages
    de mémoire partagée — 800, 1588 et 820 octets —, lecteur Windows en lecture seule, conversion vers la
    trame commune avec horloge de session, distance au tour et décompte officiel des tours reconstitués,
    table des longueurs de circuits, faux jeu, outil `acc-probe` avec copie de diagnostic sans le nom du
    joueur) ; l'interface nomme le jeu détecté, étiquette les sessions d'un autre jeu, et la page
    Ingénieur prévient que ses réglages sont ceux de Le Mans Ultimate. Vérifié : essais du module (trame,
    tours chronométrés par le vrai `LapTracker`, temps officiel en retard, pause, circuit inconnu, premier
    Assetto Corsa refusé), `AutoSource`, et `tests/games_auto.rs` (serveur en détection automatique :
    session ACC fabriquée détectée, enregistrée sous `game: acc`, tours chronométrés, quittée, retrouvée).
    **Non vérifié : face au jeu réel** — le propriétaire n'a pas dit posséder ACC ; le lecteur Windows de
    `corde-acc` n'est compilé que par l'intégration continue. Hypothèses à confirmer (marquées
    `TODO(verify-in-game)`) : carburant en litres, signes des accélérations, sens du vent, angle de dérive
    en radians, moment de publication du temps au tour. **Pas fait pour ACC** : temps par secteur,
    classement des autres voitures (interface de diffusion UDP du jeu, à brancher), décalage par voiture de
    la répartition de freinage, nombre maximal de crans d'antipatinage / ABS. **Jeux suivants** (ordre
    proposé dans l'ADR) : premier Assetto Corsa, iRacing, rFactor 2, Automobilista 2, RaceRoom, Assetto
    Corsa EVO, puis les jeux à télémétrie UDP. Des lecteurs libres de référence (MIT) ont servi au
    recoupement des formats : `simetry`, `acc_shared_memory_rs`, `kerb` (rien n'en est copié).
  - **1.6.0 (16 nov.) — « Mes courses » partagées.** Demande du propriétaire (15 nov., 21 h 07) : une
    course choisie sur le PC n'apparaît pas dans l'application du téléphone ; elle doit y être, aussi en
    5G. Cause : deux carnets qui ne se parlaient pas (le serveur, `races/picks.json` ; l'application,
    `mobile/race-book.ts`). Décision : ADR 0019. Fait : chaque choix porte l'instant de son dernier
    changement, un retrait est mémorisé jusqu'à 3 h après le départ (`races/picks-sync.json`, à côté de
    `picks.json` qui garde sa forme) ; une règle de fusion écrite en Rust (`races/merge.rs`) et en
    TypeScript (`races/picks-merge.ts`), vérifiée sur les mêmes 15 cas (`merge-vectors.json`) ; route
    `POST /api/races/picks/sync` (ouverte sur le PC, appareil appairé sur le serveur ; bornée, entrées
    validées une à une) ; le PC appairé échange avec le serveur à chaque changement et toutes les 30 s
    (`hub_link::run_picks_periodic`, à part des envois de sessions) ; l'application échange avec tous les
    serveurs de « Mes serveurs » au lancement, au retour au premier plan, après chaque choix et toutes
    les minutes à l'écran (`mobile/picks-sync.ts`), et dit sous « Mes courses » avec qui c'est partagé.
    Corrigé au passage : `RaceBook.load()` pouvait être lancé deux fois de front et écraser un
    changement. Vérifié : essais unitaires des deux côtés, `tests/races_sync.rs` (un PC, un serveur de
    la maison et un « téléphone » réels ; serveur plus ancien reconnu au 405), `tests/mobile_app.rs`
    (origine de l'application), et l'application simulée face à un vrai serveur
    (`packages/ui/scripts/screenshot-app.mjs` : choix du téléphone vu sur le PC, course choisie puis
    retirée sur le PC suivie par le téléphone avec ses rappels). **Non vérifié** : sur les appareils du
    propriétaire (PC, NAS, iPhone en 5G) ; Android. **À faire chez lui** : mettre Corde serveur du NAS
    en 1.6.0 (il est en 1.4.0, qui répond 405 : l'application affichera « Corde à mettre à jour »).
    Limite : l'application ne fait rien en arrière-plan (une course choisie sur le PC arrive à sa
    prochaine ouverture). Les réglages de la page Courses ne sont pas partagés.
  - **Captures refaites avec le nouveau logo (16 nov.)** : `accueil`, `courses`, `serveur`, `obs-page`,
    `obs-overlay`, `dashboard`, `dashboard-edition`, `mobile`, `iphone` (par les scripts de
    `packages/ui/scripts/`, qui rejouent aussi leurs vérifications de bout en bout : toutes passées en
    1.6.0). **Restent avec l'ancien logo** dans la barre du haut : `ingenieur-reglage-fichiers`,
    `tableau-de-bord-menu`, `tableau-de-bord-photo`, `tableau-de-bord-pc.jpg`, `studio-edition`,
    `studio-image`, `studio-couleurs` (ces trois-là montrent aussi l'éditeur d'avant l'onglet Studio).
  - **À examiner** : un VPN maillé en mode « réseau en espace utilisateur » (sans interface TUN) présente
    ses connexions entrantes depuis `127.0.0.1`. Dans un conteneur, sans effet (le serveur voit la
    passerelle du pont). Sur un serveur installé sans conteneur, un appareil du VPN serait vu comme
    « cette machine » : les routes réservées à la machine restent protégées par la clé de
    `hub/control.json`, mais le point mérite une ligne dans ACCES-EXTERIEUR.md et un essai.
  - **Aussi corrigé en 1.4.1** : l'application du téléphone affichait la section « Serveur Corde » du PC
    (`isLocalPage()` vrai sur `capacitor://localhost`) ; textes « Raspberry Pi ou NAS ».
  - Non expliqué : le NAS a redémarré une fois pendant l'import de l'image (interface DSM muette quelques
    minutes, puis temps d'activité remis à zéro) ; l'image était importée au retour.
- **1.3.0 (15 nov.)** — publiée après relecture (voir la ligne du tableau). Les trois valeurs GitHub
  (`ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`, `APPLE_DIST_KEY_BASE64`) n'étaient toujours pas
  collées à la 1.2.1 (CI 53, iOS 26 → TestFlight 1.2.1 (26), Android 15) : un mail de révocation d'Apple par
  build, pas d'APK signé.
- **1.2.1 (15 nov.)** — premier retour du propriétaire sur le Studio, dans l'application Windows 1.2.0 :
  changer la couleur d'une Valeur ne faisait rien avant d'enregistrer et de rouvrir. Cause : les éléments
  Valeur et Barre n'écrivaient leur couleur qu'à l'arrivée d'une trame de télémétrie (jeu fermé, démo
  arrêtée : jamais). Ils se redessinent maintenant après chaque changement de réglage ; essai de
  non-régression (échoue sans la correction). Confirme au passage que la 1.2.0 s'installe par le bouton.
  Second retour : changer de page par le menu ☰ n'est pas pratique sur PC → deux flèches sur les côtés
  (visibles au survol de la souris, jamais sur un écran tactile) et glisser à la souris ; vérifié dans
  Chromium avec la démonstration (flèches, glisser long et court, bouts de la bande).
- **Site officiel** (15 nov.) : <http://corderacing.com/>, fait par le propriétaire en dehors de ce dépôt ;
  lien ajouté en tête du README et dans `docs/PRESENTATION.md`. Le 15 nov., `https://corderacing.com/`
  renvoie vers `http://` (HTTPS pas encore actif) : passer les liens en `https://` dès qu'il le sera. Le
  champ « Website » du dépôt GitHub est à remplir par le propriétaire. `tauri.conf.json` garde l'adresse du
  dépôt comme page d'accueil de l'application tant que le site n'est pas en HTTPS.
- **Certificat de distribution stable** (iOS, 14 nov., branche `ios-cert-stable` relue et **fusionnée dans
  `main`** sans relancer de build ; la clé a été créée hors du dépôt et remise au propriétaire seul) : le
  propriétaire recevait un e-mail d'Apple « certificate revoked » à chaque build (quatre). Nouveau secret
  **facultatif** `APPLE_DIST_KEY_BASE64` (clé privée RSA 2048, PEM en base64) : avec lui, le certificat
  `DISTRIBUTION` qui porte cette clé est réutilisé tant qu'il expire dans plus de 30 jours, puis recréé
  avec la même clé ; le ménage ne révoque plus que les certificats d'une autre clé (ancien mode) ou
  bientôt expirés ; les profils « Corde CI… » restent refaits à chaque build. **Sans le secret, rien ne
  change** (mêmes requêtes, vérifié par un essai). ADR 0012 P, `docs/IOS.md` (« Le cinquième secret »),
  `docs/SECURITY-MODEL.md` §8.4. Pas de changement de version ni d'entrée au journal des versions.
  **Vérifié ici** : `node --test apps/mobile/scripts/*.test.mjs` (32 essais, dont 10 nouveaux avec un faux
  App Store Connect et des certificats auto-signés jetables : deux exécutions sans création ni
  révocation, passage de l'ancien mode, renouvellement à moins de 30 jours, certificat hors profils
  « Corde CI » réutilisé mais jamais révoqué, autre type jamais touché, listes sans contenu, filtre
  refusé, requêtes identiques sans le secret, clés invalides, ligne de commande) et
  `bash apps/mobile/scripts/ios-signing.test.sh` (clé du secret : 5 formes acceptées, 8 refusées, aucune
  fuite), sous Linux avec OpenSSL 3.
  **Corrigé à la relecture** : le nom d'un certificat *réutilisé* n'était pas masqué dans le journal (les
  listes étaient demandées sans `name`, et le faux serveur le rendait quand même, ce qui cachait le
  défaut : codesign ou xcodebuild auraient pu afficher le nom du titulaire dans un journal public). Le nom
  est maintenant demandé, et masqué aussi d'après le sujet du certificat lui-même ; sans aucun nom connu,
  le script s'arrête. Le faux serveur ne rend plus que les champs demandés ; deux essais de plus (34).
  **Ne peut l'être que sur `main`, avec le secret** : la forme réelle de `certificateContent` dans les
  listes d'Apple (`GET /v1/certificates`, `GET /v1/profiles/{id}/certificates` ; s'il manque, le script
  relit chaque certificat), l'effet de `filter[certificateType]=DISTRIBUTION` (refusé : liste entière ;
  le type est toujours revérifié), l'acceptation d'une CSR d'une clé déjà certifiée (au renouvellement
  annuel, ou après une révocation à la main) et la limite du nombre de certificats de distribution.
  **Reste au propriétaire, après la fusion** : coller le secret (clé fabriquée hors du dépôt, `docs/IOS.md`) ;
  le premier build révoque une dernière fois le certificat de l'ancien mode (dernier e-mail) et crée celui
  de la clé stable ; le suivant doit dire « Certificat de distribution réutilisé … aucun certificat créé ni
  révoqué ».
  **CI sur la branche** (commit `1eee6ba`) : `ci.yml` n° 42 vert ; `ios.yml` n° 20 (lancé à la main) vert —
  `cle-api` (mêmes essais sur le Mac de GitHub, avec le LibreSSL de macOS : 21 essais de signature,
  17 essais de la clé) et `simulator` ; `testflight` sauté hors de `main`, comme prévu.

- **Application Android (1.0.0, 14 nov.)** : branche `android-app` relue (manifeste, configuration
  réseau, workflows, script de signature, captures de l'émulateur) et fusionnée dans `main`. La clé de
  signature (PKCS12, clé `corde`, certificat `CN=Corde`, sans nom de personne) a été créée hors du dépôt
  et remise au propriétaire seul (empreinte SHA-256 du certificat, publique :
  `60ebca7c5c5788aef1d49f7b9ddea7ec60fd32f44ab5c7dd7c21f9f8c38e6dff` ; à comparer à celle qu'affiche le job
  « APK signé et publication », puis à écrire dans `docs/ANDROID.md` §2). **Reste au propriétaire** : coller les deux secrets
  `ANDROID_KEYSTORE_BASE64` / `ANDROID_KEYSTORE_PASSWORD` (`docs/ANDROID.md` §6) et garder la clé ; sans eux, aucun APK signé n'est publié (l'APK Debug
  de chaque exécution reste dans l'artefact `android-debug`). **Reste au pilote** : la liste du §4 de
  `docs/ANDROID.md` sur un vrai téléphone (marges sous la barre d'état et la barre de gestes, rappel à
  l'heure application fermée, après un redémarrage, QR code, clavier, économie de batterie du fabricant).
  **Lot suivant** : widgets Android et compte à rebours en notification ; Play Store ou vérification des
  nouvelles versions sur GitHub (ADR 0013, I).

- **Version 1.0.0 (14 nov.)** : décidée par le propriétaire (« on peut officiellement sortir l'app en
  version 1 et rajouter par la suite les nouvelles fonctions »). Aucun changement de code par rapport à la
  0.8.0 (PC, serveur) et à la 0.10.0 (iPhone) : numéros alignés, section `## [1.0.0]` du journal, README et
  guide PC pointant vers `releases/latest`. **Le passage 0.8.0 → 1.0.0 est le premier essai réel du bouton
  de mise à jour** chez le pilote. **Application iPhone** : toujours en TestFlight interne ; la publication
  sur l'App Store (ou un lien TestFlight public) est une décision du propriétaire, pas encore prise — elle
  demande une fiche (textes, captures), les déclarations d'Apple, un manifeste de confidentialité
  (`PrivacyInfo.xcprivacy`, absent aujourd'hui) et un moyen pour le relecteur d'Apple d'essayer
  l'application sans PC.
  **Publiée le 14 nov.** : release `v1.0.0` (CI n° 30 : installeur Windows, archive portable, Corde serveur
  arm64 et x64, `latest.json` 1.0.0 avec signature et notes), marquée « latest » ; application iPhone 1.0.0
  (build 16, iOS n° 16) dans TestFlight, avec le premier ménage réel à deux profils (« 2 profils supprimés,
  1 certificat révoqué »). **Lot suivant** : application Android (fait, voir plus haut).

- **Forme réelle de `getPlayerGarageData`** (et des 7 autres réponses du garage) : à lire dans `%LOCALAPPDATA%\Corde\diagnostics\lmu-api\garage\<voiture>\` après un passage au garage avec Corde ouverte. Tant qu'elle n'est pas confirmée, l'extracteur des bornes accepte des formes supposées et Corde limite toute hausse à +2 crans (« maximum inconnu »). À vérifier aussi chez le pilote : le chargement d'un `Corde_….svm` dans le garage (rafraîchir la liste), les libellés réécrits par le jeu, le choix automatique de la base sur ses sessions.

- **Validation de l'application de bureau** : le pilote installe `Corde_…_x64-setup.exe` depuis la pré-release `continuous` et rapporte ce qui cloche (journal : `%LOCALAPPDATA%\Corde\logs\corde-desktop.log`). Hypothèses LMU restantes : `TODO(verify-on-pc)` dans `crates/corde-lmu/src/*.rs`.
- **Base du pilote** : les sessions enregistrées par l'alpha 1 se corrigent avec `corde-store reconcile` (rapprochement avec les fichiers de résultats du jeu) — fait sur une copie, à appliquer chez lui.
- **Passage en open source** (décision du propriétaire, 11 nov.) : plan dans `docs/adr/0008-open-source-publication.md`. **Décidé** : licence GPL-3.0-or-later (fait : `LICENSE`, champs `license`, README), nom Corde, dépôt public `dultra123/corde`. **En attente du propriétaire** : créer le dépôt public neuf `dultra123/corde` (le dépôt actuel reste une archive privée) et y donner accès à l'agent. **Ne pas passer le dépôt actuel en public** : 16 des 26 commits portent une adresse e-mail privée et d'anciennes versions des échantillons, de tests et d'une capture contiennent les vrais noms des pilotes d'une course en ligne ; la référence de la PR n° 1 et les branches les garderaient visibles même après réécriture. L'arbre courant, lui, est propre (contrôle du 11 nov. : dépendances toutes permissives, aucun code tiers, aucun nom réel). Une fois public : demander la signature gratuite (SignPath Foundation, ADR 0007).
- **Sécurité avant publication** (lot du 11 nov.) : serveur local durci — contrôle des en-têtes `Host` (DNS rebinding) et `Origin` (`/api/*` et WebSocket, 403 même en lecture), CORS limité aux origines locales et à la même origine, suppressions / recalcul / réimport / fichiers de réglage / réglages réservés au PC, corps ≤ 1 Mio, détails des 5xx masqués au réseau (`crates/corde-server/src/guard.rs`, tests `tests/access_policy.rs`). Modèle et tableau des routes : `docs/SECURITY-MODEL.md`. Fichiers publics : `SECURITY.md`, `PRIVACY.md`, modèles de ticket et de PR, `deny.toml` + job CI `deny` (informatif). CI : publication limitée aux poussées de `dultra123/corde`, secrets de signature jamais donnés à une PR. Avis connu : RUSTSEC-2026-0459 (SQLite embarqué par rusqlite 0.40) ignoré avec justification dans `deny.toml` — passer à rusqlite 0.41 demande Rust 1.89 (workspace : 1.85).
- **Dépôt** : le développement se fait désormais dans **`dultra123/corde`** (créé vide par le propriétaire le 11 nov., **encore privé**). Son historique repart d'un commit unique (`198e4e5`, arbre sans donnée personnelle ; commits signés `Claude <noreply@anthropic.com>`). L'ancien dépôt (`muret`, compte renommé `dultra123`) est l'archive privée : ne plus y pousser. CI verte sur `corde` le 11 nov. à 22 h 43 (Linux, **Windows**, installeur) : la pré-release `continuous` contient `Corde_0.3.0_x64-setup.exe`. **Reste au propriétaire** : installer la 0.3.0 et vérifier la reprise de ses données et le fonctionnement de l'application sous Windows (la politique d'origine du serveur n'a jamais tourné dans WebView2), **puis** passer le dépôt en public, activer « Private vulnerability reporting » et coller la description « About ». Deux exécutions fantômes de la CI (n° 1 et n° 2, jamais démarrées) peuvent être annulées à la main.
- **Nom de l'application** : **décidé le 11 nov. : Corde** (le point de corde). Renommage fait en 0.3.0 ; à vérifier chez le pilote : la reprise de ses données au premier lancement (journal `%LOCALAPPDATA%\Corde\logs\corde-desktop.log`, lignes « data folder of the former name… »), puis la désinstallation de l'ancienne application.
- **Signature de code** (SmartScreen, **Smart App Control**) : décision du propriétaire, voir ADR 0007. Le pilote pense que c'est Smart App Control qui a bloqué l'alpha : s'il est sur « Activé », une application non signée est refusée **sans** bouton « Exécuter quand même » (FAQ Microsoft) — la signature (ou le Microsoft Store) devient alors nécessaire, sauf à désactiver SAC sur son PC.
- **Page « Courses »** (faite en 0.4.0, voir le tableau) : **à vérifier chez le pilote**, sur les vrais sites (la machine de développement ne peut pas les joindre) : (1) activer le planning et comparer les heures affichées avec le jeu (si décalage : « Affichage et heure » → correction, et nous le dire) ; (2) si une page n'est pas lue, envoyer `%LOCALAPPDATA%\Corde\diagnostics\races\<site>.html` — **la forme de lmu.tools n'a jamais été vue** d'ici, l'analyse suit le script du propriétaire ; (3) le son d'un rappel dans l'application Windows sans avoir touché la fenêtre, et sur le téléphone après « Tester la sonnerie » (page ouverte, écran allumé : un navigateur en veille ne reçoit rien) ; (4) l'affichage des images des sites (chargées par l'appareil, sans `Referer`).
- **Widgets dans OBS** (0.5.0) : **à essayer dans OBS chez le pilote** (rien n'a pu tourner dans OBS ici) : transparence réelle de la source (CSS personnalisé vide ou `body { background: rgba(0,0,0,0); }`), netteté avec `scale`, coût CPU de la source pendant une course, reconnexion après un redémarrage de Corde, `hide=offtrack` au garage, une source sur un second PC (accès réseau activé). Une version de CEF antérieure à Chromium 105 garderait un panneau vide pour un widget sans données.
- **Mises à jour depuis l'application** (demande du 11 nov.) : **faites en 0.6.0** (tableau). **Reste au propriétaire** : (1) vérifier que le secret `TAURI_SIGNING_PRIVATE_KEY` du dépôt existe et contient la clé privée qui correspond à `apps/desktop/updater-public-key.txt` (identifiant `5479C2279B83E480`) — sinon la CI construit l'installeur sans signature et ne crée pas de release numérotée (avertissement dans le job `version`) ; une mauvaise clé fait échouer le job `version` avec un message clair ; (2) passer le dépôt en public (tant qu'il est privé, l'application affiche « Impossible de vérifier pour l'instant ») ; (3) installer la 0.6.0 à la main ; le premier vrai essai du bouton sera la 0.6.1. **À vérifier à ce moment-là** : le journal (lignes « mises à jour : … »), la fenêtre de l'installeur en mode passif, la relance de Corde, la pastille et la notification, le refus pendant le jeu.
- **SignPath Foundation** (signature gratuite) : le propriétaire a préparé le formulaire mais attend d'avoir une réputation à montrer. Conditions relues le 11 nov. : projet public et déjà publié, politique de confidentialité, désinstallation documentée, options pour couper les connexions, double authentification, approbation manuelle de chaque version. Ne pas ajouter la mention « Code signing policy » avant la demande.
- **Releases numérotées** : créées par la CI elle-même (job `version`, 0.6.0) quand le numéro de `tauri.conf.json` change sur `main` — plus besoin de pousser une étiquette `v*` (impossible depuis la session d'agent). Publier une version : `apps/desktop/README.md` → « Publier une version ». La pré-release `continuous` reste, pour essayer le dernier état.
- **Corde serveur** (0.7.0, demande du propriétaire) : **à faire chez le pilote** : installer Raspberry Pi OS Lite 64 bits sur le Pi 5, copier l'archive `corde-server-0.7.0-linux-arm64.tar.gz` (dépôt privé : la télécharger sur le PC puis `scp`), `sudo ./install.sh`, appairer le PC puis le téléphone (`docs/SERVEUR.md`) ; puis, s'il veut l'accès dehors, WireGuard (`docs/ACCES-EXTERIEUR.md`). **À vérifier à ce moment-là** : démarrage réel sous systemd avec le durcissement (`SystemCallFilter`, `MemoryDenyWriteExecute`, `RestrictAddressFamilies` : rien de cela n'a tourné sous un vrai systemd ici, seulement `systemd-analyze verify`) ; la bannière et l'adresse affichées par `install.sh` ; la première synchronisation de ses vraies sessions (volume, durée sur son réseau) ; le montage WireGuard du guide (paquet `wireguard` de Raspberry Pi OS, téléphone limité à l'adresse du Pi dans le tunnel `10.8.0.1`, pas de routage ; PiVPN écarté : développement arrêté en 2024) et les menus des applications mobiles, jamais essayés sur un vrai Pi ; la règle `ufw route deny in on wg0`.
- **Application iPhone** (0.8.0) : **premier build dans TestFlight le 14 nov.** (0.8.0, build 6, exécution
  n° 6 de `ios.yml` : « Upload succeeded »). Côté Apple, le propriétaire a fait : compte développeur actif,
  identifiant `io.github.dultra123.corde`, fiche de l'application (nom **« Corde Racing »**, « Corde » étant
  pris ; le nom sous l'icône reste « Corde »), clé d'API **Admin** et les quatre secrets. **Ce qui a été
  appris en route** (exécutions n° 3 à 6) : (1) l'étape de la clé (« printf | grep -q » sous pipefail,
  formes de collage non prévues) a été remplacée par `apps/mobile/scripts/asc-key.sh` et un job `cle-api`
  qui contrôle les secrets en une minute ; (2) une clé « Gestionnaire d'apps » s'arrête sur `Cloud signing
  permission error` ; (3) avec une clé Admin, l'archive signée ad hoc puis re-signée « dans le cloud » part
  chez Apple, qui la refuse (`Invalid Signature`, 90035) ; (4) **méthode retenue** : certificat « Apple
  Distribution » et profil App Store créés par l'API pour chaque exécution (`asc-api.mjs`,
  `ios-signing.sh`, `xcode-signing.mjs`, essais `signing.test.mjs` et `asc-key.test.sh`), archive signée en
  manuel, signature contrôlée avant l'envoi. Le certificat d'une exécution est révoqué par la suivante
  (retrouvé par le profil « Corde CI … »). **Reste à faire par le propriétaire** : groupe de testeurs
  internes dans TestFlight, installation sur l'iPhone. **Reste connu** : un e-mail d'Apple
  « certificat révoqué » est possible à chaque envoi (pour l'éviter : le secret facultatif
  `APPLE_DIST_KEY_BASE64`, lot « certificat de distribution stable », plus haut). **À vérifier sur l'iPhone** : autorisation « Réseau local » et accès HTTP au PC par son
  adresse IP (ATS) et par le VPN (`10.8.0.1`) ; WebSocket du direct depuis WKWebView ; notifications
  application fermée, son `corde-reminder.wav`, catégorie « Voir » ; lecture des deux sites par le HTTP
  natif (forme réelle de lmu.tools jamais vue) ; QR code ; paysage sur le Direct ; clavier.
- **Widgets et activité en direct** (0.9.0, fusionné dans `main` le 14 nov.) : **à essayer sur l'iPhone, dans
  l'ordre** de `docs/IOS.md` §2 (« Ce qu'il faut essayer ») : diagnostic des widgets (données écrites,
  groupe trouvé), widget Courses et toucher (application ouverte puis fermée : lien à froid), compte à
  rebours automatique à moins de 2 h, écran verrouillé, retrait, « Départ donné », widgets le lendemain.
  **Premier envoi TestFlight avec l'extension : réussi** (0.9.0, build 11, exécution n° 11 de `ios.yml`,
  14 nov.) : identifiant « Corde Widgets » créé par l'API, profils « Corde CI 11.1 » et « Corde CI 11.1
  widgets », signature manuelle des deux cibles, `ios-signing.sh check` vert (application, trois
  frameworks, extension, droit `keychain-access-groups` dans les deux), « Upload succeeded ». **Vu sur
  l'iPhone du pilote (0.9.0, TestFlight)** : les widgets et la Dynamic Island fonctionnent, donc le trousseau
  partagé est bien lu par l'extension signée.
- **Signature, leçon de l'exécution n° 14** (14 nov.) : premier ménage après une exécution à deux profils. Les
  deux profils portent le même certificat ; révoqué pour le premier, Apple le listait encore sur le second
  et a refusé la seconde révocation (`409`, « not in an "issued" state »), ce qui arrêtait tout.
  `cleanPrevious` ne révoque plus un certificat qu'une fois et tient un `409` pour « déjà révoqué » ; le
  faux serveur des essais se comporte maintenant comme Apple (certificat révoqué toujours listé, `409`).
  **Exécution n° 15 : réussie** — Corde 0.10.0 (build 15) dans TestFlight, ménage « 1 profil supprimé,
  0 certificat révoqué » (le reste de l'exécution n° 14), contrôle de l'archive vert, « Upload succeeded ».
- **Widget « Courses en images »** (0.10.0, fusionné dans `main` le 14 nov.) :
  **à essayer sur l'iPhone** dans l'ordre de `docs/IOS.md` §2 (« Ce qu'il faut essayer… 0.10 ») : diagnostic
  (photos gardées, poids, code), widget moyen, changement de page à la minute, ‹ ›, petit widget sur
  « Ma course », lisibilité sur photo claire et sombre, planning coupé. **Jamais vérifié ici** : le
  téléchargement réel des photos des deux sites (formes d'adresses, types d'images, redirections), les
  éléments de 48 Kio dans le trousseau de l'iPhone (si refusés : le code dans le diagnostic ; repli prévu,
  un App Group), la mémoire de l'extension au dessin, le rythme réel du défilement (iOS peut regrouper ou
  retarder des entrées), les boutons ‹ › (intention exécutée par l'extension).
- **Décisions ouvertes** : signature de code (ADR 0007). Tranchées le 11 nov. : nom (Corde), licence (GPL-3.0-or-later), destination (open source, ADR 0008).

## Règles de travail (budget)

- Travail par petits lots séquentiels (un agent à la fois, périmètre fermé), `git push` après chaque lot.
- Ce fichier + `docs/SPEC.md` + `docs/ARCHITECTURE.md` suffisent pour reprendre après une pause.
- En cas de quota atteint : tout est sur GitHub ; reprise programmée ou à la demande du pilote.

## Commandes utiles

```bash
cargo test --workspace                      # tests Rust (layouts mémoire inclus)
cargo run -p corde-server -- --source sim    # serveur en mode démo sur :8471 (enregistre dans ~/.local/share/corde)
cargo run -p corde-server -- --role hub --port 8481 --data-dir /tmp/hub   # serveur Corde (hub) ; code : cargo run -p corde-server -- pair --data-dir /tmp/hub
node packages/ui/scripts/screenshot-hub.mjs   # serveur + PC simulé : appairage, accueil, appareils, réglages du PC → docs/images/serveur.png
pnpm --filter @corde/mobile build && (cd apps/mobile && pnpm exec cap sync ios)   # application iPhone : interface mobile + projet Xcode
node packages/ui/scripts/screenshot-app.mjs   # aperçu Chromium de l'application (faux pont Capacitor) → docs/images/iphone.png
packaging/linux/make-archive.sh 0.7.0 x64 target/x86_64-unknown-linux-gnu/release/corde-server packages/ui/dist /tmp/out   # archive Linux
cargo run -p corde-server -- --source sim --sim-track-length 1500 --sim-lap-time 30 --sim-speed 3 --record-rate 20   # tours de 10 s pour tester l'enregistrement
cargo run -p corde-store -- sessions list    # sessions enregistrées (show <id>, export-csv <id> <tour>, stats)
curl -s http://127.0.0.1:8471/api/sessions/<id>/analysis | jq .summary_fr   # rapport de l'ingénieur (cache ; POST …/analysis/recompute pour forcer)
cargo run -p corde-server -- --source sim --lmu-results-dir reference/samples   # profil alimenté par les deux fichiers XML réels (http://127.0.0.1:8471/#/profile)
pnpm --filter @corde/ui dev                  # UI en dev (proxy vers :8471, serveur lancé avec --dev-origins) — http://localhost:5173/#/sessions pour le navigateur de sessions
pnpm --filter @corde/ui build                # UI de prod dans packages/ui/dist
node packages/ui/scripts/screenshot-sessions.mjs --spawn   # captures des pages Sessions + Profil (lance le serveur sim lui-même, ~1 min)
node packages/ui/scripts/screenshot-sessions.mjs --spawn --profile-only   # seulement profile.png / result.png / profile-mobile.png (~10 s)
node packages/ui/scripts/screenshot-sessions.mjs --spawn --engineer-only  # engineer.png / engineer-full.png / engineer-mobile.png (~1 min : 3 tours propres)
node packages/ui/scripts/screenshot-overlay.mjs   # mode overlay OBS : transparence, page OBS, reconnexion, mesures (~4 min) → docs/images/obs-*.png
# overlay à la main : http://127.0.0.1:8471/#/overlay/widget/inputs?bg=none   ·   page OBS : http://127.0.0.1:8471/#/obs
curl -s -X POST -H 'Content-Type: application/json' -d '{"plan":"safe","text":"instable au freinage"}' http://127.0.0.1:8471/api/sessions/<id>/feedback   # ressenti → {feedback, interpretation, iteration} (GET pour la liste)
curl -s http://127.0.0.1:8471/api/sessions/<id>/iterations?plan=safe | jq '.[-1].delta'   # dernière itération du plan sûr
cargo run -p corde-server -- --source sim --game-user-data <dossier UserData>   # réglages .svm lus dans <dossier>/player/Settings (sans le jeu)
curl -s "http://127.0.0.1:8471/api/setups?session=<id>" | jq '.proposed'        # base proposée pour la session
curl -s "http://127.0.0.1:8471/api/sessions/<id>/setup-preview?plan=safe" | jq '.file_name, .changes[].resolved.values'   # plan résolu, rien d'écrit
```
