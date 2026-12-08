# Modèle de sécurité de Corde

> Ce document décrit ce que le serveur local de Corde expose, à qui, et ce contre quoi il protège.
> Code : `crates/corde-server/src/guard.rs` (politique), `crates/corde-server/src/net.rs`
> (origines locales, garde « depuis ce PC »), tests : `crates/corde-server/tests/access_policy.rs`.
> Signaler une faille : [SECURITY.md](../SECURITY.md). Vie privée : [PRIVACY.md](../PRIVACY.md).
> Le **serveur Corde de la maison** (`--role hub`, 0.7, appairage obligatoire) a ses propres règles :
> [§7](#7-le-serveur-corde-mode-hub). L'**application iPhone** (0.8) : [§8](#8-lapplication-iphone).
> L'**application Android** (1.0) : [§9](#9-lapplication-android). La **revue complète de novembre 2026**
> (1.8.1) — ce qui a été trouvé, ce qui a été corrigé, ce qui reste — : [§10](#10-revue-de-novembre-2026-181).

## 1. Ce qui tourne

Corde est un serveur HTTP + WebSocket (axum) qui écoute sur le **port 8471** (repli 8472…8480 dans
l'application de bureau) et sert à la fois l'interface web et l'API `/api/*`. Il n'y a **pas de compte ni de
mot de passe** : c'est voulu, Corde vise un PC de jeu et le réseau de la maison. L'exposition est donc bornée
autrement :

- **Par défaut, le serveur n'écoute que sur `127.0.0.1`** : seul le PC lui-même peut l'ouvrir.
- Depuis la 1.15, sur le PC de jeu, Corde écoute aussi le **port UDP 20780, sur `127.0.0.1` seulement et
  quel que soit le réglage ci-dessous** : c'est là que DiRT Rally 2.0 envoie sa télémétrie. Ce port ne sert
  aucune requête : il est seulement lu (§5 bis-5). Le serveur de la maison (mode hub) ne l'ouvre pas.
- L'accès depuis le réseau local (téléphone, tablette, OBS sur un autre PC) s'active par le bouton « Activer
  l'accès depuis mon téléphone » de l'écran d'accueil (réglage `lan_access` de `settings.json`, appliqué au
  redémarrage), ou par `--lan` / `--bind` en mode console. Le serveur écoute alors sur toutes les interfaces.
- L'interface est chargée de six façons, toutes prises en compte par la politique ci-dessous :

| Cas | Adresse de la page | Origine envoyée à l'API |
|---|---|---|
| Application de bureau (fenêtre Tauri) | `http://127.0.0.1:<port>/#/…` (la coquille fait naviguer sa webview vers le serveur embarqué : `apps/desktop/src-tauri/src/shell.rs`, `ui_url` → `server::local_url`) | `http://127.0.0.1:<port>` = même origine que l'hôte |
| Navigateur du PC | `http://127.0.0.1:8471` | même origine |
| Téléphone du réseau local | `http://<ip-du-pc>:8471` | même origine (`http://<ip-du-pc>:8471`) |
| OBS (source navigateur, mode overlay de 0.5) | `http://127.0.0.1:8471/#/overlay/…` ; second PC de stream : `http://<ip-du-pc>:8471/#/overlay/…` (accès réseau activé) | même origine |
| Développement, scripts de capture | `http://127.0.0.1:<autre port>/?server=127.0.0.1:8471`, `vite dev` sur `localhost:5173` | autre port de la boucle locale : **refusée**, sauf serveur lancé avec `--dev-origins` (§3, règle 2) |
| Application iPhone (0.8, `apps/mobile`, Capacitor) | `capacitor://localhost/index.html` (l'interface est **dans** l'application) ; elle appelle `http://<ip-du-pc>:8471` ou le serveur Corde | `capacitor://localhost` (§8) |
| Application Android (1.0, `apps/mobile/android`, Capacitor) | `http://localhost/index.html` (servie par l'application elle-même, pas par le réseau) ; elle appelle `http://<ip-du-pc>:8471` ou le serveur Corde | `http://localhost` : acceptée **depuis un téléphone**, jamais « ce PC » (§9) |

Les pages propres à la coquille (écran de démarrage, `apps/desktop/dist` : `tauri://localhost` sous
macOS/Linux, `http://tauri.localhost` sous Windows) n'appellent pas l'API HTTP — elles passent par l'IPC de
Tauri — mais leurs origines sont acceptées quand même. Le code Rust de la coquille interroge le serveur par
`ureq` sur `http://127.0.0.1:<port>` sans en-tête `Origin` : accepté. Les commandes IPC de la coquille
(démarrage avec Windows, redémarrage, version, mises à jour) et l'écoute des événements ne sont accordées
qu'aux pages `http://127.0.0.1:*` et `http://localhost:*`
(`apps/desktop/src-tauri/capabilities/embedded-ui.json`) ; aucune commande de plugin (ni celles de
`tauri-plugin-updater`) ne leur est ouverte. Un téléphone ou un navigateur n'a pas d'IPC : il ne peut ni
vérifier ni installer une mise à jour (§5 bis).

## 2. Modèle de menace

**Corde protège contre :**

1. **Un site web malveillant ouvert dans le navigateur du pilote** (même PC). Sans protection, une page
   quelconque pouvait lire l'API locale (sessions, tours, noms des autres pilotes dans les résultats) et
   appeler les routes d'écriture. Désormais toute requête vers `/api/*` ou `/ws` qui porte un en-tête
   `Origin` étranger reçoit **403, lecture comprise**, et les en-têtes CORS ne sont jamais accordés à une
   autre origine que celles du §3.
2. **Le « DNS rebinding »** : un site qui fait pointer son propre nom de domaine vers `127.0.0.1` pour que le
   navigateur le considère comme « même origine ». Le serveur refuse tout en-tête `Host` qui n'est pas une
   adresse attendue (§3) : le nom de domaine de l'attaquant ne passe pas.
3. **Les autres machines quand l'accès réseau est coupé** : le serveur n'écoute que sur la boucle locale, et
   refuse en plus les en-têtes `Host` qui ne sont pas locaux.
4. **Un appareil du réseau local, pour les actions lourdes de conséquences** : même accès réseau activé, les
   suppressions, les traitements lourds, l'écriture dans les dossiers du jeu et le changement des réglages ne
   sont possibles que depuis le PC lui-même (§4).
5. **La page d'un autre logiciel du PC** (1.8.1). Beaucoup de logiciels servent une page web sur la boucle
   locale (`http://127.0.0.1:<port>`) : outils de tableau de bord, greffons, serveurs de développement. Une
   telle page — et tout contenu qu'elle affiche, y compris par une faille de ce logiciel — était traitée
   comme une page de Corde, avec tous les droits de « ce PC ». Elle est maintenant refusée comme n'importe
   quel site (§3, règle 2).
6. **Le détournement de clic** (1.8.1) : un site ne peut plus afficher l'interface de Corde dans un cadre
   invisible pour faire cliquer le pilote sur « Activer l'accès réseau » ou « Supprimer » (§3, règle 7).
7. **L'épuisement des connexions** (1.8.1) : une machine qui ouvre des centaines de connexions sans rien
   envoyer n'empêche plus les autres d'entrer (§3, règle 8).

**Corde ne protège pas contre :**

1. **Une machine hostile sur le même réseau quand l'accès réseau est activé.** Tout appareil du Wi-Fi peut
   alors lire tout ce que l'interface montre (sessions, télémétrie en direct, résultats avec les noms des
   autres pilotes, chemins de dossiers du PC, adresses IP), modifier les dispositions, envoyer un ressenti
   (qui part vers l'API d'Anthropic si l'extracteur LLM optionnel est activé, donc à tes frais), démarrer
   ou arrêter l'enregistrement, choisir ou retirer des courses de « Mes courses » (≤ 50), changer les
   réglages de la page Courses et, si le planning est activé, faire relire les deux pages publiques du
   planning (au plus une fois par minute, cache compris). Un programme (pas un navigateur) peut aussi forger `Host` et `Origin` : ces
   contrôles visent les navigateurs. Le trafic est en HTTP simple, non chiffré. **N'active l'accès réseau
   que sur un réseau de confiance** (la maison, pas un Wi-Fi public), et coupe-le quand tu n'en as pas besoin.
2. **Un programme malveillant qui tourne déjà sur le PC** : il a les mêmes droits que l'utilisateur, il
   peut lire `%LOCALAPPDATA%\Corde` directement.
3. **Les extensions du navigateur** qui ont accès à toutes les pages.

## 3. Règles appliquées à chaque requête

Ordre d'application (`guard::guard`, après le routage) :

1. **En-tête `Host`** (toute requête, interface comprise) :
   - accès réseau coupé : `localhost` et les adresses de boucle locale (`127.0.0.1`, `[::1]`…), avec ou sans
     port ;
   - accès réseau activé : en plus, **toute adresse IP littérale**, le **nom de la machine** (variable
     `COMPUTERNAME` sous Windows, nom d'hôte du noyau sous Linux) et `<nom>.local` ;
   - sinon **403** « hôte non autorisé ». Une requête sans `Host` (HTTP/1.0, outil) est acceptée.
2. **En-tête `Origin`** (`/api/*` et ouverture du WebSocket `/ws` — les navigateurs n'appliquent pas CORS aux
   WebSockets) : une requête qui en porte un n'est acceptée que si l'origine est (`net::origin_kind`,
   `net::origin_may_call`)
   - la **même que l'hôte demandé** : schéma `http`, même hôte et même port que `Host` — la page que ce
     serveur a donnée (fenêtre de bureau, navigateur du PC, OBS, téléphone) ;
   - une **origine de la coquille Tauri** : `tauri://localhost`, `http://tauri.localhost`,
     `https://tauri.localhost` ;
   - l'**origine de l'application iPhone** : `capacitor://localhost` exactement (0.8, §8) ;
   - l'**origine de l'application Android** : `http://localhost` exactement, sans port (1.0, §9) —
     **seulement quand la connexion ne vient pas de ce PC** : depuis le PC lui-même, cette origine est celle
     d'un serveur web du PC sur le port 80, c'est-à-dire la page d'un autre logiciel ;
   - sinon **403** « origine non autorisée », **y compris pour un GET**. Une requête **sans `Origin`**
     (navigation directe, `curl`) est acceptée.

   **Changement de la 1.8.1** : `http://127.0.0.1:<autre port>`, `http://localhost:<autre port>` et
   `http://[::1]:<autre port>` — la page d'un **autre programme** du PC — ne sont plus acceptées (elles
   l'étaient, avec les droits de « ce PC »). L'option cachée `--dev-origins` les accepte de nouveau : elle
   sert au développement (`vite dev`) et à deux scripts de capture, jamais à utiliser Corde ; le serveur
   l'écrit dans son journal au démarrage.
3. **CORS** : `Access-Control-Allow-Origin` ne reflète que les origines acceptées ci-dessus, pré-requêtes
   `OPTIONS` comprises (méthodes GET, POST, PUT, PATCH, DELETE ; en-têtes `Content-Type`, `Accept` et,
   depuis 0.8, `Authorization` : le jeton d'appareil de l'application iPhone, §8). Une pré-requête d'une
   autre origine reçoit 403. Aucune réponse n'autorise les cookies d'une autre origine
   (`Access-Control-Allow-Credentials` absent).
4. **Routes réservées au PC** (tableau du §4) : 403 « cette action n'est possible que depuis le PC qui fait
   tourner Corde » si la connexion ne vient pas de la boucle locale, ou si la page qui l'envoie n'est ni
   celle de ce serveur (même hôte, même port), ni celle de la coquille (`net::may_change_settings`, la garde
   qui protégeait déjà les réglages). Un navigateur du PC qui ouvre Corde par l'adresse réseau du PC
   (`http://192.168.x.x:8471`) est vu comme un autre appareil : sur le PC, ouvrir `http://127.0.0.1:8471`.
   **Fermé par défaut** (1.8.1, `guard::route_access`) : toute route qui change quelque chose (`POST`,
   `PUT`, `PATCH`, `DELETE`) est réservée au PC **sauf** si elle figure dans la liste des écritures ouvertes
   (dispositions, tableau de bord du Studio, ressenti, enregistrement, courses). Une route ajoutée plus tard
   et oubliée dans cette liste est donc fermée, pas ouverte.
5. **Taille** : corps de requête limité à **1 Mio** (413 au-delà), message WebSocket du client à **16 Kio**.
6. **Erreurs** : une erreur 5xx renvoyée à un autre appareil du réseau perd son détail (qui peut nommer un
   dossier du PC) : « erreur interne du serveur (détails dans le journal du PC) ». Le détail reste dans le
   journal. Le PC lui-même voit le message complet.
7. **Protections du navigateur** (1.8.1, `guard::security_headers`), sur **toutes** les réponses, refus
   compris :

   | En-tête | Valeur | Ce qu'il empêche |
   |---|---|---|
   | `X-Frame-Options` | `SAMEORIGIN` | un autre site qui affiche l'interface dans un cadre (détournement de clic) |
   | `Content-Security-Policy` (interface) | `default-src 'self'; script-src 'self'; … object-src 'none'; base-uri 'self'; form-action 'self'; frame-ancestors 'self'` (`guard::UI_CSP`) | tout script autre que les fichiers de l'interface : ni script écrit dans la page, ni `eval`, ni script d'un autre site, ni greffon. Si un texte venu d'ailleurs (nom d'un pilote, titre d'une course) arrivait un jour dans la page comme du HTML, il ne pourrait rien exécuter |
   | `Content-Security-Policy` (API) | `default-src 'none'; frame-ancestors 'none'` | une réponse JSON affichée comme une page ne peut rien charger ni exécuter (un média garde sa propre règle, `sandbox`) |
   | `X-Content-Type-Options` | `nosniff` | une réponse interprétée comme un autre type que celui annoncé |
   | `Cross-Origin-Resource-Policy` | `same-origin` (sauf `GET /api/dash-assets/{id}`, que les applications affichent depuis leur origine) | un autre site qui inclut un fichier ou une réponse de Corde (`<script src>`, `<img>`), par exemple pour savoir si Corde tourne |
   | `Referrer-Policy` | `no-referrer` | un lien vers un autre site qui dit d'où il a été cliqué |
   | `Permissions-Policy` | caméra, micro, position, paiement, USB refusés | l'usage de fonctions dont aucune page de Corde ne se sert |
   | `Cache-Control` (API sans règle propre) | `no-store` | sessions et noms gardés dans le cache d'un navigateur |

   Ce que la règle de l'interface laisse ouvert, et pourquoi : `style-src 'unsafe-inline'` (styles posés par
   l'interface et ses bibliothèques ; un style n'exécute rien) ; images et vidéos en `data:`, `blob:`,
   `http(s):` (photos que le planning cite, médias lus avec le jeton, page pointée vers un autre Corde) ;
   connexions `http(s):` et `ws(s):` (réglage « adresse du serveur », échanges de la fenêtre de bureau avec
   sa coquille). La protection porte sur les **scripts**, pas sur les destinations.
8. **Connexions** (1.8.1, `serve.rs`, qui remplace `axum::serve`) : une connexion qui n'envoie pas l'en-tête
   complet d'une requête en **30 s** est fermée (la première requête et chacune des suivantes : une
   connexion gardée ouverte sans rien demander se ferme de même, le navigateur en rouvre une) ; au plus
   **512 connexions** à la fois, et **128 par adresse** du réseau (le PC lui-même n'est pas compté par
   adresse : fenêtre, navigateur, sources OBS ; la limite est large parce que, derrière la redirection de
   port d'un conteneur, tous les appareils de la maison peuvent se présenter sous la même adresse) ; au-delà, la connexion est fermée aussitôt. Un WebSocket
   compte tant qu'il est ouvert. À l'arrêt, les requêtes en cours ont 5 s pour finir.

Limites connues de ces règles : en `vite dev` ouvert depuis un téléphone (`http://<ip>:5173`), le proxy de
développement réécrit `Host` en `127.0.0.1:8471` mais garde l'`Origin` du téléphone : l'API répond 403. Ce cas
ne concerne que le développement ; ouvrir l'interface servie par Corde (`http://<ip>:8471`) fonctionne.

## 4. Les routes

Effet : **L** lecture · **D** écrit dans le dossier de données (`%LOCALAPPDATA%\Corde`) · **S** supprime ·
**H** écrit hors du dossier de données · **X** appelle l'extérieur. « Avant » = garde avant ce lot (CORS
permissif pour toutes). « Maintenant » : **ouverte** = tout appareil autorisé à joindre le serveur (le PC ;
le réseau local quand l'accès est activé), après les contrôles `Host` / `Origin` du §3 ; **PC** = depuis ce
PC seulement.

| Méthode | Chemin | Effet | Avant | Maintenant | Pourquoi |
|---|---|---|---|---|---|
| GET | `/api/health` | L | aucune | ouverte | version, état ; la coquille s'en sert pour reconnaître Corde |
| GET | `/api/status` | L | aucune | ouverte | état du jeu et de la source, tableau de bord |
| GET | `/api/frame` | L | aucune | ouverte | dernière image de télémétrie (classement en direct : noms des autres pilotes) |
| GET | `/api/laps` | L | aucune | ouverte | tours de la session en cours |
| GET | `/api/layouts` | L | aucune | ouverte | dispositions du tableau de bord ; une page overlay (OBS) relit la liste toutes les 10 s pour suivre la disposition qu'elle montre |
| PUT | `/api/layouts` | D | aucune | ouverte | le tableau de bord du téléphone y enregistre ses dispositions (remplacement complet par tableau) ; données petites et recréables |
| DELETE | `/api/layouts` | S | aucune | **PC** | supprime toutes les dispositions ; l'interface ne l'utilise pas |
| GET | `/api/layouts/{id}` | L | aucune | ouverte | |
| PUT | `/api/layouts/{id}` | D | aucune | ouverte | édition d'une disposition depuis le téléphone |
| DELETE | `/api/layouts/{id}` | S | aucune | **PC** | suppression ; l'interface ne l'utilise pas |
| GET | `/api/dashes` | L | — | ouverte | tableaux de bord du Studio (1.2.0) : chaque appareil lit la liste et en garde une copie bornée |
| GET | `/api/dashes/{id}` | L | — | ouverte | |
| PUT | `/api/dashes/{id}` | D | — | ouverte | enregistrement d'un tableau de bord, validé (§5 bis-2) ; même règle que `PUT /api/layouts/{id}` |
| DELETE | `/api/dashes/{id}` | S | — | **PC** | suppression depuis le Studio du PC ; même règle que `DELETE /api/layouts/{id}` |
| DELETE | `/api/dashes` | S | — | **PC** | supprime tous les tableaux de bord ; l'interface ne l'utilise pas |
| GET | `/api/dash-assets` | L | — | ouverte | médias des tableaux de bord (1.3.0) : liste (identifiant, type, taille) et place utilisée |
| GET | `/api/dash-assets/{id}` | L | — | ouverte | un média : son type, `nosniff`, plages d'octets ; même règle que `GET /api/dashes` (§5 bis-3) |
| POST | `/api/dash-assets` | D | — | **PC** | envoi (corps ≤ 30 Mio sur cette route seulement) d'une image ou d'une vidéo choisie dans le Studio du PC ; type lu dans les octets (§5 bis-3) |
| DELETE | `/api/dash-assets/{id}` | S | — | **PC** | suppression d'un média qu'aucun tableau de bord ne cite (409 sinon) |
| GET | `/api/sessions` | L | aucune | ouverte | liste des sessions |
| GET | `/api/sessions/{id}` | L | aucune | ouverte | détail d'une session |
| GET | `/api/sessions/{id}/laps/{lap}/samples` | L | aucune | ouverte | courbes d'un tour (Parquet) |
| DELETE | `/api/sessions/{id}` | S | aucune | **PC** | efface la session (base et fichiers Parquet), irréversible |
| GET | `/api/sessions/{id}/analysis` | L, D (cache), lit les `.svm` du jeu | aucune | ouverte | page Ingénieur, aussi sur le téléphone ; calculée une fois puis servie depuis le cache |
| POST | `/api/sessions/{id}/analysis/recompute` | D, traitement lourd | aucune | **PC** | relance l'analyse complète en ignorant le cache |
| GET | `/api/sessions/{id}/feedback` | L | aucune | ouverte | liste des ressentis |
| POST | `/api/sessions/{id}/feedback` | D ; X si l'extracteur LLM est activé | aucune | ouverte | saisie du ressenti, prévue au téléphone ; texte ≤ 2000 caractères |
| GET | `/api/sessions/{id}/iterations` | L (+ `.svm` du jeu) | aucune | ouverte | itérations de réglage |
| GET | `/api/setups?session=` | L hors dossier (dossier `Settings` du jeu) | aucune | ouverte | bibliothèque de réglages affichée par la page Ingénieur |
| GET | `/api/sessions/{id}/setup-preview` | L hors dossier | aucune | ouverte | aperçu d'un fichier, rien n'est écrit |
| POST | `/api/sessions/{id}/setup-files` | **H** (`UserData/player/Settings/<circuit>/Corde_*.svm`) | PC | **PC** | écrit dans les dossiers du jeu (jamais d'écrasement) |
| GET | `/api/recording` | L | aucune | ouverte | état de l'enregistreur |
| POST | `/api/recording/start`, `/stop` | D | aucune | ouverte | commande d'enregistrement, utile au volant depuis le téléphone ; ne supprime rien |
| GET | `/api/storage` | L | aucune | ouverte | tailles et chemin du dossier de données |
| GET | `/api/channels` | L | aucune | ouverte | liste des canaux |
| GET | `/api/profile` | L | aucune | ouverte | profil pilote, état de l'import (chemin du dossier de résultats) |
| POST | `/api/profile/import` | lit le dossier de résultats du jeu, D, traitement lourd | aucune | **PC** | relit tous les fichiers de résultats, y compris ceux ignorés |
| GET | `/api/results`, `/api/results/{id}` | L | aucune | ouverte | résultats importés (classement complet : noms des autres pilotes) |
| GET | `/api/settings` | L | aucune | ouverte | `{lan_access, online_schedule}` |
| PUT | `/api/settings` | D ; ouvre ou ferme le serveur au réseau ; autorise ou non la lecture du planning en ligne (`online_schedule`) | PC | **PC** | inchangé ; le réglage `online_schedule` (0.4) suit la même règle |
| GET | `/api/races/sources` | **X** si `online_schedule` : `GET` des deux pages de la liste fermée (`races::sources`), cache 10 / 60 min, relecture forcée ≤ 1/min | — (0.4) | ouverte | la page Courses, aussi sur le téléphone ; aucune adresse ne vient de la requête ; rien n'est lu si le réglage est faux |
| POST | `/api/races/sources/{source}/unreadable` | D (`diagnostics/races/<source>.html`, copie déjà détenue par le serveur, une par source) | — (0.4) | ouverte | l'interface signale une page sans course ; `source` ∈ {`racecontrol`, `lmutools`}, le contenu ne vient pas du client |
| GET | `/api/races/picks` | L | — (0.4) | ouverte | « Mes courses », partagées PC / téléphone |
| POST | `/api/races/picks/sync` | D (`races/picks.json`, `races/picks-sync.json`) | — (1.6) | ouverte | un autre appareil (application du téléphone, PC) envoie sa copie de « Mes courses » : choix et retraits, chacun avec l'instant de son changement ; le serveur la fusionne dans la sienne et répond le résultat (ADR 0019). Ne permet rien de plus que `PUT` et `DELETE` ci-dessous : mêmes choix validés un par un (une entrée refusée est laissée de côté), ≤ 50 choix, ≤ 200 retraits, ≤ 256 Kio |
| PUT | `/api/races/picks/{id}` | D (`races/picks.json`) | — (0.4) | ouverte | choix validé (identifiant `<course>@<départ>`, champs bornés, image `https://` seulement, champs inconnus refusés), ≤ 50 choix (409 au-delà) |
| DELETE | `/api/races/picks/{id}` | S (un choix, recréable) | — (0.4) | ouverte | retirer une course depuis le téléphone |
| GET | `/api/races/settings` | L | — (0.4) | ouverte | délais de rappel, affichage, correction d'heure, DR / SR, exigences |
| PUT | `/api/races/settings` | D (`races/settings.json`) | — (0.4) | ouverte | clés connues seulement, valeurs dans des listes fermées |
| GET | `/api/network` | L | aucune | ouverte | adresses à ouvrir sur le téléphone |
| GET | `/api/hub-link` | L | — (0.7) | ouverte | état du lien avec le serveur Corde (adresse, état, dernière synchronisation, en attente) ; **jamais le jeton** |
| PUT | `/api/hub-link` | D (`hub-link.json`) | — (0.7) | **PC** | adresse du serveur |
| POST | `/api/hub-link/pair` | D (jeton dans `hub-link.json`, 0600) ; **X** vers l'adresse donnée (le serveur de la maison) | — (0.7) | **PC** | appairage avec un code lu sur le serveur |
| POST | `/api/hub-link/sync`, `/resend` | **X** vers le serveur appairé | — (0.7) | **PC** | « Synchroniser maintenant », « Tout renvoyer » |
| DELETE | `/api/hub-link` | S (`hub-link.json`) ; **X** (demande au serveur de révoquer ce PC) | — (0.7) | **PC** | « Dissocier » |
| GET | `/ws` | L (télémétrie en direct ; le client n'envoie que `SetRate` et `Ping`) | aucune | ouverte, avec contrôle d'`Origin` | tableaux de bord, OBS |
| GET | `/*` | L (fichiers de l'interface, repli sur `index.html`) | aucune | ouverte, contrôle `Host` seulement | |

Tâches de fond (pas de route) : lecture de la mémoire partagée du jeu qui tourne — Le Mans Ultimate, ou
Assetto Corsa Competizione depuis la 1.7 (`corde-acc` : trois zones nommées ouvertes **en lecture seule**,
rien d'écrit, aucun réseau ; ADR 0020 ; les trois zones d'Assetto Corsa EVO depuis la 1.11, de la même
façon ; Assetto Corsa Rally, depuis la 1.12, publie les zones de Competizione : rien de nouveau n'est
ouvert ; rFactor 2, depuis la 1.13 : deux zones du plugin de mémoire partagée du jeu, `$rFactor2SMMP_Telemetry$`
et `$rFactor2SMMP_Scoring$`, ouvertes **en lecture seule**, tailles vérifiées avant toute lecture — les
zones d'entrée du même plugin, par lesquelles d'autres programmes commandent le jeu, ne sont **jamais
ouvertes** ; ADR 0020, § I), iRacing depuis la 1.9 (`corde-iracing` : une zone nommée ouverte
**en lecture seule** ; chaque position et chaque taille qu'elle annonce est comparée à sa taille réelle
avant toute lecture ; **aucune commande n'est envoyée au jeu**, bien qu'il en accepte ; ADR 0020, § D) ; écoute des paquets de
DiRT Rally 2.0 depuis la 1.15 (`corde-dirt` : une prise UDP sur `127.0.0.1`, **seulement lue**, §5 bis-5) ;
`GET` vers l'API locale du jeu
(`http://127.0.0.1:6397`, liste fermée de chemins en lecture seule, `lmu_api.rs`, `lmu_garage.rs`) avec
copie dans `diagnostics/lmu-api/` du dossier de données ; lecture des fichiers de résultats toutes les 60 s ;
rappels des courses choisies toutes les 5 s (`races/mod.rs` : message `race_reminder` diffusé sur `/ws`,
rappels envoyés notés dans `races/reminders.json`, aucun appel extérieur) ; **seulement si le PC est appairé
à un serveur Corde** (0.7) : envoi au serveur de la maison au démarrage, à la fin de chaque enregistrement
et toutes les 5 minutes (`hub_link.rs`, routes `/api/sync/*` du §7, en HTTP vers l'adresse enregistrée,
jamais par un proxy) ; et, depuis la 1.6, échange de « Mes courses » avec ce même serveur à chaque
changement et toutes les 30 s (`POST /api/races/picks/sync`, même adresse, même jeton, 10 s au plus ; rien
d'autre que les courses choisies et retirées n'y est envoyé).

**Appels vers Internet (planning des courses, 0.4)** : seulement `https://racecontrol.gg/` et
`https://lmu.tools/schedule` (constante `SOURCES` de `crates/corde-server/src/races/sources.rs`), seulement
quand `online_schedule` est vrai et qu'un client demande `/api/races/sources`. `GET`, délai 20 s, réponse
≤ 3 Mio, au plus 3 redirections et seulement en `https://` sur le même site, sans cookie (`ureq` sans la
fonctionnalité `cookies`), en-têtes `User-Agent: Corde/<version> (+https://github.com/dultra123/corde)`,
`Accept: text/html`, `Accept-Language: en-GB,en;q=0.8`. La page est rendue à l'interface **comme texte** ;
l'interface l'analyse (`packages/ui/src/races/parse.ts`) et ne la met jamais dans le DOM ; les images de
course ne sont affichées que pour des adresses `https://`, en `<img loading="lazy"
referrerpolicy="no-referrer">`, et le nom des courses n'est inséré que comme texte (React). Jamais d'appel
vers `raceos.gg` ni vers l'API du jeu pour l'inscription.

**Depuis la 1.15.1, la consigne de chaque site est demandée d'abord, et suivie** (`races::robots`, RFC
9309). Lire une page à intervalle régulier fait de Corde un robot, si petit soit-il ; un site qui ferme une
page aux robots est pris au mot. Avant de lire une page, Corde demande donc `https://<site>/robots.txt`
(les deux seules autres adresses lues, sur les deux mêmes sites, par le même client : mêmes en-têtes sauf
`Accept: text/plain`, mêmes redirections, ≤ 512 Kio), au plus **une fois par jour** par site. Les règles
du groupe `Corde` s'appliquent, à défaut celles du groupe `*` ; la règle la plus longue qui correspond au
chemin décide. Si la page est fermée : elle **n'est pas lue**, la copie déjà lue est abandonnée, et la page
Courses le dit (`state: "refused"`). Pas de fichier (réponse 4xx) : rien n'est demandé aux robots, la page
est lue. Site incapable de répondre (5xx, pas de réponse, redirection hors du site) : la page n'est pas lue
en attendant, et la question est reposée dix minutes plus tard. Le fichier n'est que du texte analysé
ligne à ligne : rien de ce qu'il contient ne devient une adresse. Les mêmes règles sont dans
l'application du téléphone (`packages/ui/src/races/robots.ts`) ; les deux sont essayées sur les mêmes
exemples.

**Une page que Corde ne sait pas lire n'est pas redemandée toutes les dix minutes** (1.15.1) : quand
l'interface signale qu'aucune course n'y a été reconnue, cette page n'est relue que toutes les 6 heures
(ou sur « Actualiser », au plus une fois par minute). Un site qui a changé n'est pas sollicité pour rien.

**L'inscription à une course** (1.15.1) : depuis la mise à jour 1.5 du jeu, elle se fait aussi sur le site
officiel. Corde y **renvoie** — un lien ordinaire vers `https://www.racecontrol.gg/`, ouvert par le
navigateur du pilote (`target="_blank" rel="noreferrer noopener"`). Corde ne se connecte à aucun compte,
n'envoie aucun formulaire et n'appelle aucune interface d'inscription : le studio demande aux outils
tiers de ne pas agir à la place du joueur, et c'était déjà la règle ici.

### Ce qui change pour l'utilisateur

Depuis un téléphone ou un autre appareil du réseau, ces actions **ne marchent plus** et affichent « cette
action n'est possible que depuis le PC qui fait tourner Corde » ; elles restent disponibles sur le PC :

- supprimer une session ;
- « Recalculer » l'analyse de l'ingénieur (l'analyse elle-même s'affiche toujours) ;
- « Réimporter » les résultats (l'import automatique toutes les 60 s continue) ;
- supprimer une disposition par l'API (l'interface ne le fait pas) ;
- supprimer un tableau de bord du Studio (le Studio du PC le fait ; ailleurs : « Supprimer un tableau de
  bord se fait depuis le PC de Corde »).

Créer les fichiers de réglage et changer l'accès réseau étaient déjà réservés au PC. Le tableau de bord, la
saisie du ressenti, la commande d'enregistrement et toutes les lectures restent disponibles au téléphone.

### Le mode overlay (OBS, 0.5)

Aucune route ajoutée : une page overlay (`#/overlay/widget/<id>`, `#/overlay/layout/<id>`) est l'interface
habituelle (`GET /*`, le fragment `#…` n'atteint jamais le serveur), qui lit `GET /api/layouts` et le
WebSocket `/ws` à 30 Hz, **sans jamais écrire** : pas de synchronisation des dispositions, pas de démo
automatique. Elle n'appelle ni `/api/network`, ni `/api/storage`, ni `/api/profile`, ni les réglages : elle
ne peut afficher ni adresse IP, ni chemin du PC, ni réglage de voiture. Les dispositions overlay
(`device: "overlay"`) s'enregistrent par les routes de dispositions existantes. La page « OBS » de Corde
(`#/obs`) propose `http://127.0.0.1:<port>` ; l'adresse réseau (`GET /api/network`) n'y est lue et montrée
que sur demande.

## 5. Autres vérifications (novembre 2026)

| Sujet | Constat |
|---|---|
| Traversée de chemin, fichiers statiques | `tower-http::ServeDir` refuse les composants `..` ; testé avec `/../`, `%2e%2e`, `..%2f`, `..\` (`static_files_stay_inside_the_ui_folder`). |
| Identifiants dans les chemins | sessions : `corde_store::valid_id` (lettres, chiffres, `-`, `_`, ≤ longueur max, pas de point initial) avant tout accès disque ou suppression ; dispositions : `layouts::valid_id` ; résultats : entier ; tour : entier ; canaux : liste fermée. |
| Paramètre `base` (`Dossier/Fichier.svm`) | `svm_library::resolve_relative` : exactement deux composants, ni `..`, ni `:`, ni caractère de contrôle, extension `.svm` ; reste dans `Settings`. Noms de fichiers écrits nettoyés (`file_name_for`), jamais d'écrasement. |
| Taille des corps | 1 Mio par requête (avant : 2 Mio, défaut d'axum) ; 16 Kio par message WebSocket (avant : 64 Mio). Texte du ressenti ≤ 2000 caractères, ≤ 8 plans par demande de fichiers. |
| Clé de l'extracteur LLM | lue dans la variable d'environnement `CORDE_ANTHROPIC_API_KEY`, envoyée seulement dans l'en-tête `x-api-key` vers `api.anthropic.com` ; jamais journalisée (le `Debug` de l'extracteur ne l'affiche pas, les erreurs ne citent que le statut HTTP) ; `/api/health` dit seulement `anthropic` ou `dictionary`. |
| Noms de périphériques de Windows (1.8.1) | Sous Windows, un fichier nommé `con`, `nul`, `com1`… — **avec n'importe quelle extension** — n'est pas un fichier mais le périphérique : y écrire part vers un port série, le lire peut attendre sans fin. Tout nom venu d'un autre appareil et qui finit dans un chemin est contrôlé (`corde_core::fsname`) : identifiant d'une disposition (`layouts::valid_id` ; les tableaux de bord l'étaient déjà), fichier `base` d'un réglage (`svm_library::resolve_relative`, refuse aussi un nom qui finit par un point). Avant : `PUT /api/layouts/com1` écrivait sur le port série, et `?base=Circuit/COM1.svm` pouvait bloquer un fil du serveur à chaque appel. |
| Dispositions bornées (1.8.1) | Tout appareil autorisé peut enregistrer une disposition : au plus 100 dispositions, 256 Kio chacune, 200 widgets, nom ≤ 120 caractères sans caractère de contrôle (`layouts::check`), à l'écriture et à la relecture du disque. Avant : nombre illimité, 1 Mio chacune (disque et mémoire du PC). |
| Traitements lourds (1.8.1) | Une analyse à la fois (`api::session_analysis`) ; celle de la session **en cours d'enregistrement**, qui ne peut pas être mise en cache dans la base, est gardée 15 s en mémoire : une page qui la redemande sans cesse ne fait plus analyser la session en boucle pendant que le pilote roule. Courbes d'un tour : chaque canal est lu une fois, même nommé mille fois. |
| Extracteur LLM (1.8.1) | Au plus 30 appels par heure au modèle (chaque appel est facturé au pilote, et tout appareil autorisé peut envoyer un ressenti) ; au-delà, le dictionnaire répond, avec une note. |
| Dépendances (1.8.1) | `cargo audit` et `pnpm audit` passés sur les deux verrous : SQLite embarqué mis à jour (3.54.1, `rusqlite` 0.41 ; avis RUSTSEC-2026-0459 : mémoire non initialisée lue à l'ouverture d'une base accompagnée d'un fichier `-wal` forgé — il fallait pouvoir écrire dans le dossier de données). Aucun avis sur les dépendances JavaScript. Restent des avertissements « non maintenu » sans faille connue : `chrono`, `serde_yaml` / `unsafe-libyaml` (ne lit que la base de connaissances compilée dans le programme), et des bibliothèques de Tauri pour Linux qui ne sont pas dans l'installeur Windows. **Depuis (17 nov. au soir, 1.9.0)** : un avis est paru sur `picomatch` (GHSA-fc5q-39xc-vjpf, blocage par un motif de recherche de fichiers), utilisé par l'outil qui construit l'interface (`vite`) ; aucun correctif n'est encore publié. Il ne sert qu'à la fabrication, avec les motifs du projet, et n'est pas dans ce qui s'installe chez le pilote : à mettre à jour dès qu'un correctif existe. |
| Chemins dans les erreurs | 5xx : détail masqué aux autres appareils (§3). 4xx : messages sans chemin absolu (noms relatifs `Dossier/Fichier.svm`, identifiants). **Reste visible au réseau quand l'accès est activé** : le chemin du dossier de données (`/api/storage`), du dossier de résultats (`/api/profile`) et du dossier `Settings` du jeu (`/api/setups`), affichés par l'interface ; ils peuvent contenir le nom du compte Windows. Accepté : réseau de confiance (§2). |

## 5 bis-2. Tableaux de bord du Studio (1.2.0, ADR 0015)

- **Stockage** : un fichier JSON par définition dans `<données>/dashes/<id>.json`, écrit dans un fichier
  temporaire puis renommé (`corde-server/src/dashes.rs`, calqué sur `layouts.rs`). L'identifiant sert de
  nom de fichier : `[a-z0-9-]{1,40}` seulement (`dashes::valid_id`), vérifié avant tout accès disque ; un
  fichier dont l'identifiant ne correspond pas à son nom, invalide, illisible ou au-delà de 50 est ignoré à
  l'ouverture (avec un avertissement dans le journal). `corde` est réservé au tableau de bord fourni.
- **Routes** : celles du tableau du §4 ; pas de `PUT /api/dashes` en bloc (un remplacement complet
  supprimerait depuis n'importe quel appareil). **Droits : exactement ceux des dispositions de widgets** —
  lire et enregistrer : tout appareil autorisé (ce PC ; le réseau local quand il est ouvert ; un appareil
  appairé du serveur Corde) ; supprimer : ce PC seulement (`guard::route_access`, administrateur sur le
  serveur Corde, `guard::hub_route_access`). Rien ne change à l'appairage, aux origines ni aux rôles.
- **Validation** (`dashes::validate`, avant d'écrire et à la relecture du disque ; la même dans
  l'interface, `dashdef/model.ts`) : ≤ 256 Kio, ≤ 50 définitions (au-delà : 409), ≤ 12 pages, ≤ 80 éléments
  par page, identifiants et types en jeux de caractères fermés, noms bornés, réglages plats et bornés,
  nombres finis, couleurs `#rrggbb` ; aucune chaîne avec `<`, `>`, caractère de contrôle, `://`, `www.`,
  `javascript:` / `data:` / `vbscript:` / `file:`. Le corps est refusé avec la raison (400). Un élément ou un
  réglage inconnu est gardé tel quel (version future) mais jamais interprété. La **forme de la page**
  (ADR 0018) est un mot d'une liste fermée (`rect`, `rounded`, `round`) et un rayon entier borné par la
  moitié du petit côté : ni tracé, ni chaîne CSS, ni image de masque ; l'interface n'en tire qu'un
  pourcentage calculé à partir de ces nombres.
- **Interface** : rien d'une définition n'est exécuté ni injecté comme HTML (React insère les textes comme
  textes ; une couleur passe par `validColor` avant d'aller dans un `style` ; les types inconnus s'affichent
  « élément inconnu »). Pas d'adresse, pas de police externe ; une image ou une vidéo seulement par
  l'identifiant d'un fichier du PC (§5 bis-3).
- **Import d'un fichier** (`.cordedash.json`) : lu dans le navigateur (≤ 1 Mio), même validation, message
  clair en cas de refus, nouvel identifiant si le sien est pris ; puis enregistré par `PUT
  /api/dashes/{id}` (validé une seconde fois par le serveur). Aucun format d'un autre logiciel n'est lu.
- **Copie sur l'appareil** : 20 définitions et 2 Mio au plus dans le stockage du navigateur ou de
  l'application, revalidées à la lecture ; le brouillon de l'éditeur (`corde.studio.draft.<id>`) aussi.

## 5 bis-3. Images et vidéos des tableaux de bord (1.3.0, ADR 0016)

- **Origine** : uniquement des fichiers que le pilote choisit sur le PC (sélecteur de fichier du Studio) ou
  qui arrivent dans un fichier `.cordedash` qu'il importe. Jamais d'adresse web, jamais de lien sortant :
  aucune requête nouvelle hors du serveur Corde. Pas de SVG (il peut contenir un script), pas de son.
- **Préparation dans le navigateur** (`dashdef/media.ts`), avant l'envoi : type lu dans les **octets de
  signature** ; une photo (PNG, JPEG, WebP) est **redessinée dans un canvas et encodée à nouveau** (plus
  aucune métadonnée : EXIF, position GPS, appareil, date ; orientation appliquée aux pixels ; 2560 px au
  plus) ; un GIF est gardé tel quel (animation) ; un MP4 / MOV ne garde que
  ses **images** : ses boîtes de métadonnées (`udta`, `meta`, `uuid`, boîtes de fabricant) et ses autres
  pistes (**son**, données en continu d'une caméra — trace GPS —, texte) sont **renommées `free` et remplies
  de zéros**, leurs échantillons aussi, sans changer la taille du fichier ni la place des images ; un fichier
  sans piste d'images (son, HEIC) est refusé ; un WebM est gardé tel quel, son compris.
- **Stockage** (`corde-server/src/dash_assets.rs`) : `<données>/dash-assets/<sha256>.<ext>`, nom = empreinte
  SHA-256 du contenu + extension du type reconnu (jamais un nom choisi par l'appareil, donc jamais un nom de
  périphérique de Windows ni un chemin) ; écriture dans un fichier temporaire puis renommage. À
  l'ouverture, un fichier dont le nom n'est pas un identifiant, dont la signature ne correspond pas à
  l'extension ou trop gros est ignoré.
- **Contrôles du serveur** à l'envoi : type par les octets de signature (PNG, JPEG, WebP, GIF, MP4/MOV,
  WebM), **jamais** par l'extension ni par le `Content-Type` annoncé (415 sinon) ; image ≤ 4 Mio, vidéo
  ≤ 30 Mio (413) ; 200 fichiers et 300 Mio au plus (409, message clair). Corps accepté jusqu'à 30 Mio sur
  cette route seulement (1 Mio ailleurs). Le serveur ne décode jamais un média.
- **Droits** : lecture comme `GET /api/dashes` (tout appareil autorisé ; appareil appairé sur le serveur
  Corde) ; **envoi et suppression depuis ce PC seulement** (administrateur sur le serveur Corde), comme la
  suppression d'un tableau de bord. Rien d'autre ne change au modèle d'accès.
- **Réponse** : le `Content-Type` du type reconnu, `X-Content-Type-Options: nosniff`,
  `Content-Security-Policy: default-src 'none'; sandbox` (un média ouvert seul ne peut rien exécuter),
  `Cache-Control: private, max-age=31536000, immutable` (l'identifiant est le contenu), `ETag`, et les
  **requêtes par plage d'octets** (`Range: bytes=…` → 206, hors limites → 416) dont la lecture vidéo d'un
  iPhone a besoin.
- **Ménage** : un média qu'aucune définition ne cite plus est supprimé au démarrage et après chaque
  enregistrement ou suppression d'un tableau de bord, une fois vieux d'**un jour** (le temps d'enregistrer la
  définition pour laquelle il vient d'être envoyé ; un brouillon qui le cite le garde vivant tant qu'il est
  renvoyé). `DELETE /api/dash-assets/{id}` refuse (409) un média encore cité.
- **Validation des définitions** (des deux côtés) : un réglage `asset` / `…Asset` et le fond d'une page ne
  contiennent qu'un identifiant `[0-9a-f]{64}.(png|jpg|webp|gif|mp4|webm)` ; seuils (≤ 4), conditions
  « afficher quand » (liste fermée, champ `[a-z0-9_]{1,40}`, opérateurs `lt` / `le` / `ge` / `gt`, nombres
  finis bornés), style (couleurs `#rrggbb`, opacité 0–1, rayon ≤ 40, contour ≤ 8), police (liste fermée de
  polices livrées). Aucune formule, aucun script.
- **Affichage** : `<img>` / `<video muted loop playsinline>` sans commandes, sur l'adresse du serveur ; quand
  un jeton est nécessaire (application et serveur Corde), le média est lu par `fetch` avec le jeton et
  affiché depuis un objet local. Un média absent laisse une place vide, sans erreur.
- **Partage** (`dashdef/archive.ts`) : `.cordedash` = zip fait et lu dans le navigateur (fflate, MIT) avec
  `dashboard.json` et `media/<id>`. Lecture stricte : fichier ≤ 128 Mio, ≤ 64 entrées, chaque entrée bornée
  une fois décompressée (définition 512 Kio, image 4 Mio, vidéo 30 Mio), total ≤ 128 Mio, décompression par
  pas de 16 Kio arrêtée dès qu'une borne est franchie (la taille annoncée par l'archive n'est pas crue) ;
  tout autre nom (chemins, `../`, majuscules, types non acceptés) est ignoré sans être décompressé ;
  signature de chaque média vérifiée contre l'extension de son nom ; chaque média passe ensuite par la même
  préparation et le même envoi qu'un fichier choisi. L'ancien `.cordedash.json` reste lu.

## 5 bis-4. Export pour l'écran d'un volant MOZA (1.14.0, ADR 0021)

- **Aucune surface nouvelle.** « Exporter pour le volant MOZA » (`dashdef/mzdash.ts`,
  `studio/MozaExport.tsx`) fabrique un fichier `.mzdash` **dans la page** et le remet au navigateur comme
  un téléchargement. Aucune route, aucune requête, aucune permission ; Corde n'ouvre pas de port série, ne
  parle pas au volant et n'écrit dans aucun dossier d'un autre logiciel. Le fichier n'est jamais relu par
  Corde.
- **Ce que le fichier contient** : la disposition (positions, tailles, couleurs), les textes tapés par le
  pilote, un identifiant aléatoire tiré à chaque export, et des expressions sur des données nommées du
  jeu — c'est le format. Ni nom de PC, ni chemin, ni adresse, ni identifiant de matériel (les écrans
  visés y sont décrits par modèle, les mêmes valeurs pour tous).
- **Les expressions sont toutes écrites par Corde**, à partir d'une liste fermée de données et de formes.
  De la définition n'y entrent que des valeurs vérifiées : un nombre fini (seuil), une couleur `#rrggbb`,
  un identifiant de donnée présent dans la table (lue par ses clés propres : `constructor`, `__proto__`
  ne sont pas des données). Les textes du pilote vont dans des champs de texte du fichier, jamais dans
  une expression. Tests : `dashdef/mzdash.test.ts` (« what a definition says »).
- **Hors de Corde** : ce que le logiciel du fabricant, ou un logiciel tiers choisi par le pilote, fait
  du fichier et de la base. Le guide (`docs/VOLANT-MOZA.md`) le dit, et dit que la voie du logiciel tiers
  n'est ni livrée ni vérifiée par Corde.

## 5 bis-5. Écoute de DiRT Rally 2.0 (1.15.0, ADR 0020 § J)

C'est le premier jeu que Corde ne lit pas dans la mémoire du PC : il **envoie** des paquets UDP. Corde
ouvre donc un port de plus. Ce qui le borne (`crates/corde-dirt/src/source.rs`) :

- **`127.0.0.1` seulement.** L'adresse est écrite en dur ; ni `--lan`, ni `--bind`, ni le réglage « accès
  depuis mon téléphone » ne la changent. Un appareil du réseau ne peut pas atteindre ce port ; seul un
  programme de ce PC le peut. Seul le numéro du port se règle (`--dirt-udp-port`, 20780 par défaut).
- **Lecture seule.** La prise n'est jamais utilisée pour envoyer : ni réponse au jeu, ni accusé à
  l'expéditeur, ni rediffusion. Test : `the_source_hears_the_game_on_this_machine_and_never_answers`.
- **Ce qui est accepté.** Un datagramme de **264 octets exactement**, fait de 66 nombres finis dont les
  principaux sont dans des bornes larges (vitesse, régime, pédales, rapport, longueur). Tout le reste est
  ignoré. Aucun texte, aucun chemin, aucune longueur annoncée n'est lu dans un paquet : il n'y a que des
  nombres à des places fixes, convertis en mesures affichées. Rien de ce qu'un paquet contient ne devient
  un nom de fichier, une adresse ou une commande.
- **Bornes.** 4096 datagrammes lus par regard au plus, 100 trames par seconde au plus ; le tampon de
  lecture fait 2 Kio. Un programme local qui inonde le port ne ralentit que cette lecture-là.
- **Ce qu'un programme local peut en faire** : envoyer de faux paquets, donc faire afficher et enregistrer
  de fausses mesures sous le nom de ce jeu. C'est le même pouvoir qu'il a déjà sur n'importe quel jeu lu
  par la mémoire partagée (créer des zones au nom du jeu), et il suppose du code qui tourne déjà sous le
  compte du pilote : hors du modèle de menace (§2).
- **Port déjà pris** : Corde ne force rien (pas de partage de port) ; elle le dit dans l'état de la source
  et réessaie au regard suivant.
- **La copie de diagnostic.** Tant que ce jeu est expérimental, un paquet accepté toutes les 50 ms est
  copié dans `<data-dir>/diagnostics/dirt-rally-2/packets-<date>.bin` : trois fichiers de 16 Mio au plus,
  les plus anciens effacés (seuls les fichiers `packets-*.bin` de ce dossier le sont). Seuls des paquets
  **acceptés** y vont — jamais ce qu'un autre programme aurait envoyé d'autre sur ce port. Un paquet ne
  contient ni nom ni identifiant. Rien n'est envoyé nulle part ; `--no-dirt-capture` l'empêche.
- **Le fichier de réglages du jeu** n'est ni lu ni écrit par Corde : c'est le pilote qui y ajoute la ligne
  (`docs/JEUX.md`).

## 5 bis. Mises à jour de l'application de bureau (0.6)

Décision : [ADR 0009](adr/0009-mises-a-jour-releases-github-signees.md). Code : `apps/desktop/src-tauri/src/updater.rs`
(liaison avec `tauri-plugin-updater` 2.14), `updates.rs` (règles, testées), `.github/scripts/updater_manifest.py` (CI).

**Chaîne de confiance**

1. La CI construit l'installeur `Corde_<version>_x64-setup.exe` (job `desktop`, windows-latest) et la CLI
   Tauri le **signe avec la clé privée de mise à jour** (minisign, Ed25519), secret
   `TAURI_SIGNING_PRIVATE_KEY` du dépôt, donné à la seule étape de construction, jamais sur une PR ni un
   fork. La signature (`.sig`) couvre l'installeur final et un commentaire signé
   `timestamp:…\tfile:Corde_<version>_x64-setup.exe\tversion:<version>`.
2. Le job `version` vérifie que la signature vient bien de la clé dont la **clé publique** est dans
   `tauri.conf.json` (identifiant de clé), qu'elle est faite pour cette version et ce fichier, puis publie
   la release `v<version>` avec `latest.json` (version, notes, date, adresse de l'installeur, signature).
3. L'application lit `latest.json` en **HTTPS** sur une adresse fixe compilée dans l'exécutable
   (`plugins.updater.endpoints`, http refusé en build de production), télécharge l'installeur, puis
   **vérifie la signature avec la clé publique embarquée** (`plugins.updater.pubkey`, dans l'exécutable,
   copie de `apps/desktop/updater-public-key.txt`). Signature absente ou invalide : rien n'est installé.
4. `requireSignedVersion` est activé : la version **signée** doit être celle qu'annonce `latest.json`. Un
   `latest.json` falsifié ne peut donc pas présenter un ancien installeur (authentique, bien signé) comme
   une nouvelle version ; et l'application n'installe qu'une version **strictement plus récente**
   (`updates::is_newer`) : pas de retour en arrière.
5. L'installation ne part que sur un **clic** du pilote, jamais pendant que le jeu est détecté ou qu'un
   enregistrement est en cours ; l'installeur NSIS (mode passif, par utilisateur, sans droits
   administrateur) remplace les fichiers du programme, pas les données (`%LOCALAPPDATA%\Corde`).

**Ce que la signature de mise à jour garantit** : l'installeur téléchargé est, octet pour octet, celui
qu'a signé le détenteur de la clé privée de Corde, pour la version annoncée. Ni GitHub, ni un proxy, ni un
réseau compromis, ni un `latest.json` modifié ne peuvent faire installer autre chose.

**Ce qu'elle ne garantit pas** :

- **Ce n'est pas une signature de code Windows (Authenticode)**. Windows ne la connaît pas : SmartScreen
  et Smart App Control voient un installeur non signé, comme avant (ADR 0007). Elle ne protège que le
  chemin « mise à jour depuis l'application » ; un installeur téléchargé à la main n'est vérifié par
  personne (comparer avec la release).
- Elle ne dit rien de la qualité du code : elle prouve **qui** a publié, pas **ce que** fait la version.
  Tout ce qui est poussé sur `main` du dépôt d'origine avec un nouveau numéro est signé et publié
  automatiquement : la protection de la branche `main` et du compte GitHub (double authentification) fait
  partie de la chaîne.
- **Perte ou fuite de la clé privée** : fuite → quelqu'un qui contrôle aussi la page des versions (compte
  GitHub) peut pousser une mise à jour ; perte → les versions installées ne peuvent plus être mises à jour
  depuis l'application (il faut réinstaller à la main une version embarquant une nouvelle clé publique).
  La clé est hors du dépôt, chez le propriétaire, et dans les secrets du dépôt.
- `latest.json` n'est pas signé lui-même : il peut être bloqué ou retardé (on reste alors sur la version
  installée, « Impossible de vérifier pour l'instant »), ses notes peuvent être modifiées, mais pas
  l'installeur ni la version installée.
- La première version dotée du bouton (0.6.0) s'installe encore à la main : c'est elle qui apporte la clé
  publique.

**Réseau** : seule l'application de bureau contacte GitHub (`github.com`, puis le stockage de fichiers,
un domaine en `*.githubusercontent.com`), en `GET`, sans cookie ni identifiant ; le serveur local de Corde n'a
aucune route de mise à jour. Vie privée : [PRIVACY.md](../PRIVACY.md#mises-à-jour-de-lapplication-de-bureau-activé-par-défaut-désactivable).

## 6. Tests

- Revue de la 1.8.1 : `net.rs` (genres d'origine, page d'un autre programme du PC refusée, application
  Android refusée depuis la machine elle-même), `guard.rs` (routes fermées par défaut, mode
  développement), `serve.rs` (connexion muette ou à l'en-tête interminable fermée, connexion gardée ouverte
  sans rien demander fermée, limite du nombre de connexions, place rendue), `layouts.rs` (noms de
  périphériques de Windows, bornes), `corde-core/fsname.rs`, `corde-lmu/svm_library.rs` (fichier `base`),
  `hub/auth.rs` (dernier administrateur), `corde-engineer/feedback.rs` (appels au modèle bornés),
  `tests/access_policy.rs` → `every_answer_carries_the_browser_protections` (interface, API, refus) et
  `development_accepts_the_pages_of_other_local_ports`, `tests/hub_hardening.rs` (plus de question « ce
  fichier existe-t-il ? », position qui déborde, salle d'attente bornée et vidée, protections sur un 401),
  `tests/hub_sync.rs` (canal nommé deux mille fois), `packages/ui/src/net/url.test.ts` (`?server=` limité
  au réseau de la maison). Dans un vrai navigateur (Chromium, scripts de capture, qui échouent sur toute
  erreur de console, donc sur tout blocage par la politique de contenu) : accueil, fenêtre de bureau
  simulée, pages OBS et leur aperçu en cadre, Studio, serveur Corde, sessions, ingénieur, courses, aperçu
  de l'application.
- `crates/corde-server/src/guard.rs` (unitaires) : `Host` réseau coupé / activé, origines acceptées et
  refusées, classes des routes, intergiciel sur un petit routeur (403 GET compris, pré-requêtes, WebSocket,
  routes PC depuis un « téléphone » simulé, masquage des 5xx).
- `crates/corde-server/tests/access_policy.rs` (serveur réel, requêtes HTTP brutes et WebSocket) : `Host`,
  `Origin`, CORS, 413, traversée de chemin, et — si la machine a une adresse réseau — les routes réservées au
  PC appelées depuis cette adresse.
- `crates/corde-server/tests/settings_api.rs`, `setups_api.rs` : gardes existantes ; `online_schedule`
  refusé depuis un autre appareil.
- `crates/corde-server/src/races/` (unitaires) et `tests/races_api.rs` : liste fermée et `https`, règles de
  cache, aucune lecture tant que le réglage est faux, redirections limitées au site, en-têtes réels envoyés
  (serveur HTTP local), pas de cookie, limite de taille, validation des choix et des réglages, copie de
  diagnostic, rappel reçu sur le WebSocket.
- `races/merge.rs`, `tests/races_sync.rs` (1.6, ADR 0019) : la copie d'un autre appareil est bornée et
  validée entrée par entrée ; sur le serveur de la maison la route exige un appareil appairé (401 sans
  jeton) ; un PC, un serveur de la maison et un « téléphone » réels s'échangent choix et retraits.
- `tests/access_policy.rs` → `an_obs_browser_source_loads_the_overlay_from_the_server` (0.5) : la page
  overlay, ses fichiers, `GET /api/layouts` et le WebSocket chargés comme le fait une source OBS, depuis
  `127.0.0.1`, `localhost` et, si la machine a une adresse réseau, depuis cette adresse avec l'accès réseau
  activé.
- Mises à jour (0.6) : `apps/desktop/src-tauri/src/updates.rs` et `settings.rs` (banc des modules sans
  Tauri, hors dépôt) — refus pendant le jeu / un enregistrement / état inconnu, comparaison de versions,
  calendrier, une notification par version, chemins personnels masqués dans le journal, réglage
  `update_auto_check` vrai par défaut ; `packages/ui/src/lib/updates.test.ts`, `desktop.test.ts` (contrat
  des commandes) ; `.github/scripts/updater_manifest.py` essayé hors dépôt contre une signature produite
  comme la CLI Tauri et vérifiée comme le plugin (mauvaise clé, mauvaise version, signature absente,
  section du CHANGELOG absente : refus).
- Serveur Corde (0.7) : `crates/corde-server/src/hub/auth.rs` (unitaires : code à usage unique, trois
  erreurs, expiration, limite par adresse et totale, jeton haché, fichier 0600, révocation, cookie),
  `guard.rs::hub_route_classes`, `tests/hub_access.rs` (serveur réel : routes fermées sans jeton, cookie
  `HttpOnly; SameSite=Strict; Path=/` sans `Secure`, jeton faux / révoqué sur HTTP et WebSocket, WebSocket
  fermé à la révocation, administrateur, routes refusées, routes locales et commandes `pair | devices |
  revoke`, garde `Host` / `Origin` toujours devant), `tests/hub_sync.rs` (deux serveurs réels : coupure,
  reprise, aucun doublon, analyse identique, ressentis dans les deux sens, version incompatible refusée,
  envoi au démarrage et à la fin d'un enregistrement), `hub_link.rs` (jeton jamais montré, fichier 0600).
- Image de conteneur et premier code (§7.6) : `hub/first.rs` (unitaires), `tests/hub_first_pairing.rs`
  (vrai binaire : code affiché seulement sans appareil, utilisable une fois, écrit dans aucun fichier, rien
  sans l'option, `healthcheck`, arrêt propre sur SIGTERM) ; `packaging/docker/smoke-test.sh` (CI, conteneur
  réel avec `compose.yaml` : uid, capacités, lecture seule, appairage par l'API, terminal, redémarrage,
  `Host` et `CORDE_ALLOW_HOST`, arrêt).
- Les scripts de capture (`packages/ui/scripts/screenshot-home.mjs`, `screenshot-sessions.mjs --spawn`)
  échouent sur toute erreur de console : ils vérifient que l'interface fonctionne depuis une autre origine
  locale.
- Application Android (1.0) : `guard.rs` (`http://localhost` accepté sur toute adresse, jamais « ce PC »
  depuis une adresse du réseau), `tests/mobile_app.rs` (appairage et jeton sur un vrai serveur Corde avec
  cette origine), `packages/ui/src/mobile/android.test.tsx` (rien de `CordeNative` sur Android, rappels sur
  le canal, alarmes exactes seulement autorisées), et la CI (`android.yml` : autorisations exactes,
  composants exportés, sauvegardes coupées, aucune bibliothèque Google, essai sur un émulateur sans
  services Google).
- Application iPhone (0.8) : `guard.rs` (unitaires : `capacitor://localhost` accepté sur toute adresse,
  imitations refusées, jamais « ce PC », pré-requête avec `Authorization`), `hub/auth.rs` (jeton dans le
  sous-protocole, seulement sur une demande de WebSocket), `tests/mobile_app.rs` (serveurs réels : PC avec
  l'accès réseau ouvert — API, CORS, WebSocket avec et sans `corde.v1`, routes du PC refusées même depuis la
  boucle locale ; accès réseau fermé → 403 ; serveur Corde — appairage `kind: app` sans cookie, `Bearer`,
  jeton en sous-protocole accepté et jamais renvoyé, faux jeton et jeton dans l'adresse refusés, révocation),
  `packages/ui/src/mobile/*.test.ts` (adresses acceptées, jeton jamais dans une entrée de la liste, un
  journal ni un message d'erreur, rappels, planning), `scripts/screenshot-app.mjs` (aperçu avec un faux
  pont : rien ne sort de la boucle locale sauf par le HTTP natif, vers les deux adresses du planning).

## 7. Le serveur Corde (mode hub)

Décision : [ADR 0010](adr/0010-serveur-domestique.md). Guide : [SERVEUR.md](SERVEUR.md), accès extérieur :
[ACCES-EXTERIEUR.md](ACCES-EXTERIEUR.md). Code : `crates/corde-server/src/hub/` (`auth.rs`, `routes.rs`,
`receive.rs`, `cli.rs`), `guard.rs` (`hub_route_access`), `hub_link.rs` (côté PC), `sync_wire.rs`.

`corde-server --role hub` tourne sur une machine toujours allumée de la maison (Raspberry Pi 5). Il ne lit
aucun jeu, n'enregistre rien, n'écrit que dans son dossier de données (`/var/lib/corde`), et écoute sur
toutes les interfaces. Contrairement au PC, **il exige un appareil appairé pour tout** : il est fait pour
rester allumé sans surveillance, et pour être joint à travers un VPN.

### 7.1 Modèle de menace

**Ce qui protège :**

1. **Le VPN** (choisi et monté par le pilote, [ACCES-EXTERIEUR.md](ACCES-EXTERIEUR.md)) : le serveur n'est
   jamais exposé à Internet ; dehors, seul un appareil qui a une clé VPN entre dans la maison, et le trafic
   est chiffré. Le pare-feu du Pi empêche le tunnel d'atteindre le reste du réseau.
2. **L'appairage** : même sur le réseau de la maison ou dans le VPN, un appareil ne voit rien sans un jeton
   d'appareil, obtenu seulement avec un code lu **sur le serveur** (`sudo corde-server pair`).
3. **La garde du §3** (`Host`, `Origin`, tailles) reste devant tout : une page web malveillante ouverte sur
   un appareil appairé ne peut ni lire l'API (origine refusée, cookie `SameSite=Strict` non envoyé), ni
   s'en servir par un nom de domaine piégé (DNS rebinding).
4. **Le service systemd durci** (`packaging/linux/corde.service`) : compte `corde` sans droits ni
   connexion, `NoNewPrivileges`, `ProtectSystem=strict`, `ProtectHome`, `PrivateTmp`, `PrivateDevices`,
   `ReadWritePaths=/var/lib/corde`, aucune capacité, appels système filtrés.
   Dans l'image de conteneur (NAS, §7.6) : compte `corde` (8471), système de fichiers en lecture seule,
   aucune capacité une fois démarré, `no-new-privileges`, mémoire limitée.

**Ce qui ne protège pas :**

1. **HTTP en clair sur le réseau local.** À la maison (sans VPN), le trafic entre le téléphone et le Pi
   n'est pas chiffré : une machine hostile sur le même réseau, ou quelqu'un qui contrôle le Wi-Fi, peut lire
   ce qui passe **et voler le cookie** d'un appareil, donc agir en son nom jusqu'à sa révocation. Le cookie
   n'a pas l'attribut `Secure` (il ne serait pas envoyé en HTTP). Protège ton Wi-Fi (WPA2/WPA3, mot de passe
   solide, pas d'invités sur le même réseau que le Pi).
2. **Un appareil appairé volé** garde l'accès **tant qu'il n'est pas révoqué** (page Appareils ou
   `sudo corde-server revoke`), et un téléphone volé avec son profil VPN entre dans la maison tant que sa clé
   VPN n'est pas révoquée : il faut faire les deux.
3. **Qui a un accès administrateur au Pi** (compte `sudo`, carte SD en main) a tout : les données sont en
   clair sur le disque, et il peut fabriquer des codes d'appairage.
4. **Un appareil appairé** voit tout ce que montre l'interface (sessions, résultats avec les noms des autres
   pilotes) et peut écrire des ressentis, choisir des courses, envoyer des sessions (y compris de fausses :
   tout appareil appairé peut parler le protocole du PC). Les actions destructrices demandent un appareil
   administrateur.
5. **Un PC compromis** qui est appairé peut envoyer n'importe quoi au serveur (dans les limites de taille et
   de forme du §7.4).

### 7.2 Appairage et jetons

| Élément | Règle |
|---|---|
| Code d'appairage | 8 chiffres tirés du générateur aléatoire du système (sans biais), **un seul à la fois**, usage unique, **10 minutes** ; **3 erreurs l'annulent** ; jamais écrit dans le journal ni dans une réponse d'erreur |
| Obtenir un code | uniquement sur le serveur : `sudo corde-server pair` appelle `POST /api/hub/local/pairing-code` sur `127.0.0.1`, **sans** en-tête `Origin`, avec la clé de `hub/control.json` (nouvelle à chaque démarrage, fichier 0600 du compte `corde`, lisible par root). Seule autre voie : `--first-pairing-code` (§7.6), qui écrit un code dans le journal du serveur tant qu'aucun appareil n'est appairé |
| Limite d'essais | 5 par adresse et 30 au total par tranche de 10 minutes (429 + `Retry-After`), comptés avant de regarder le code ; une adresse IPv4 vue en IPv6 (`::ffff:`) compte pour la même |
| Jeton d'appareil | 256 bits aléatoires (64 caractères hexadécimaux), remis **une fois** : cookie `corde_device` (`HttpOnly; SameSite=Strict; Path=/; Max-Age` ≈ 400 jours, pas `Secure`) pour un navigateur, corps de la réponse pour le PC et l'application iPhone (`"kind": "app"`). Le PC le garde dans `hub-link.json` (0600 sous Unix ; `%LOCALAPPDATA%` est propre à l'utilisateur sous Windows), l'application iPhone dans son stockage (§8) ; les deux l'envoient en `Authorization: Bearer`, et l'application, sur le WebSocket, en entrée `corde.token.<jeton>` de l'en-tête `Sec-WebSocket-Protocol` (lue seulement sur une demande de passage en WebSocket ; le serveur répond `corde.v1`, jamais cette entrée) |
| Stockage côté serveur | `hub/devices.json` (0600, dossier `hub/` en 0700) : identifiant, nom, **SHA-256 du jeton**, dates, administrateur ; le jeton lui-même n'est jamais écrit. Un fichier illisible est mis de côté et le serveur démarre **sans aucun appareil** (fermé, jamais ouvert) |
| Vérification | SHA-256 du jeton présenté comparé à **chaque** empreinte en temps constant (`subtle`), sans sortie anticipée |
| Révocation | immédiate : l'appareil disparaît de la liste, ses requêtes suivantes reçoivent 401, ses WebSockets ouverts sont fermés (code 4401) |
| Administrateur | le premier appareil appairé ; ensuite, un administrateur en désigne d'autres ; le dernier administrateur ne peut pas retirer ses droits (409 ; vérifié là où le changement est fait, sous le même verrou : deux demandes simultanées ne peuvent plus retirer les deux derniers) ; s'il n'en reste aucun, le prochain appairé l'est (`sudo corde-server pair --admin` force ce rôle) |
| Journal | appairages (adresse, identifiant, nom), refus (adresse, motif), révocations ; jamais un jeton ni une empreinte ; jamais un code, **sauf** le premier code de `--first-pairing-code` (§7.6), sur la sortie standard |

### 7.3 Routes du serveur

Toutes les règles du §3 s'appliquent d'abord (`Host` : adresses IP, nom de la machine, `<nom>.local`, et les
noms donnés par `--allow-host` ; `Origin` ; tailles ; 5xx sans détail). Puis :

| Accès | Routes |
|---|---|
| **Public** (sans jeton) | `GET /api/hub/pairing` (rôle, version, cet appareil est-il appairé), `POST /api/hub/pair` (`{code, name?, kind?}`) ; et les fichiers de l'interface (`GET /*`), qui affichent l'écran de code |
| **Commandes locales** (boucle locale + pas d'`Origin` + clé de contrôle) | `POST /api/hub/local/pairing-code`, `GET /api/hub/local/devices`, `DELETE /api/hub/local/devices/{id}` |
| **Appareil appairé** | toutes les autres routes `/api/*` du §4 (lectures, ressentis, dispositions, courses…) et `/ws` ; `GET /api/hub/status` ; `GET /api/hub/devices` ; `PATCH` / `DELETE /api/hub/devices/{id}` (soi-même ; un autre : administrateur ; changer `admin` : administrateur) ; `/api/sync/*` (§7.4) ; **toute route inconnue** (401 sans jeton, puis 404) |
| **Administrateur** | `DELETE /api/sessions/{id}` (+ pierre tombale : le PC ne la renvoie plus), `POST /api/sessions/{id}/analysis/recompute`, `DELETE /api/layouts`, `DELETE /api/layouts/{id}`, `DELETE /api/dashes`, `DELETE /api/dashes/{id}`, `POST /api/dash-assets`, `DELETE /api/dash-assets/{id}`, `PUT /api/settings` (seulement `online_schedule` ; `lan_access` → 400) |
| **Refusées** (403 `not_on_server`) | `POST /api/sessions/{id}/setup-files` (écrirait hors du dossier de données ; le jeu est sur le PC), `POST /api/profile/import` (pas de fichiers du jeu), `POST /api/recording/start`, `/stop` (pas d'enregistreur) |

Sur le PC, aucune de ces routes n'existe (404) : c'est ainsi que l'interface reconnaît un PC.

### 7.4 Réception des données d'un PC (`/api/sync/*`)

| Méthode | Chemin | Effet | Bornes |
|---|---|---|---|
| POST | `/api/sync/hello` | L ; note le dernier PC (nom, version, adresses de son direct) | adresses `http://hôte[:port]` seulement, ≤ 8, ≤ 100 caractères |
| POST | `/api/sync/results` | D (`results`, `result_laps`) | corps zstd ≤ 16 Mio, ≤ 256 Mio décompressé ; nom de fichier sans `/`, `\`, NUL ni point initial |
| PUT | `/api/sync/files/{id}/{name}` | D (`sync-incoming/<id>/<name>.part`) | morceau ≤ 1 Mio, fichier ≤ 2 Gio ; `id` validé (`valid_id`), `name` = `[A-Za-z0-9._-]+.parquet` sans `..` ; écrit seulement à la position attendue (sinon 409 + position) |
| POST | `/api/sync/files/{id}/{name}/commit` | D (déplace dans `sessions/<id>/`) | taille et SHA-256 vérifiés, sinon fichier partiel supprimé (422) |
| PUT | `/api/sync/sessions/{id}` | D (remplace les lignes de la session ; garde ses ressentis) | corps zstd borné comme plus haut ; session fermée ; tous ses fichiers présents (sinon 409) ; pierre tombale → 410 |
| GET / POST | `/api/sync/sessions/{id}/feedback` | L / D (ajoute les ressentis et itérations manquants, ne supprime rien) | identifiants hexadécimaux, texte ≤ 4000 caractères |

Durcissements de la 1.8.1 (`hub/receive.rs`, `tests/hub_hardening.rs`) :

- les **noms des fichiers d'échantillons** d'un paquet de session sont validés **avant** tout regard sur le
  disque. Avant, le serveur répondait différemment selon que le chemin nommé existait ou non : un appareil
  appairé pouvait demander si n'importe quel fichier du serveur existait ;
- la position d'un morceau ne peut plus **déborder** (`offset + taille` vérifié sans dépassement) ;
- la **salle d'attente** des fichiers incomplets est bornée : 64 fichiers et 8 Gio au plus (507 au-delà) ;
  un fichier que personne ne termine est supprimé après 7 jours (au démarrage, puis chaque heure) ;
- les paquets sont **décodés un par un** (chacun peut prendre 256 Mio une fois décompressé) ;
- le texte de version annoncé par le PC est borné et sans caractère de contrôle avant d'aller au journal.

Chaque requête porte `corde-sync-version` et `corde-schema-version` : un PC plus récent que le serveur est
refusé (409 `server_outdated`, « mets à jour le serveur »), et le PC refuse de même un serveur plus ancien.

### 7.5 Côté PC

- `hub-link.json` (dossier de données du PC) garde l'adresse et le jeton ; `GET /api/hub-link` ne renvoie
  jamais le jeton ; aucune ligne du journal ne le contient.
- Le PC ne parle qu'à l'adresse enregistrée, en HTTP, **sans proxy** et **sans suivre de redirection**
  (1.8.1 : un serveur Corde ne redirige jamais ; ce qui est envoyé — sessions, code d'appairage — ne part
  qu'à l'adresse tapée), avec des délais (5 s pour se connecter, 120 s par requête) ; il n'envoie que des
  sessions **fermées**.
- Toutes les routes `/api/hub-link` qui changent quelque chose sont réservées au PC (§4).

### 7.6 Corde serveur en conteneur (NAS) et premier code dans le journal

Décision : [ADR 0017](adr/0017-corde-serveur-en-conteneur.md). Guide : [SYNOLOGY.md](SYNOLOGY.md). Code :
`packaging/docker/` (`Dockerfile`, `entrypoint.sh`, `compose.yaml`), `crates/corde-server/src/hub/first.rs`.

**L'image.** Même binaire que l'archive Linux, sur `debian:bookworm-slim` épinglé par empreinte, sans paquet
ajouté. Le point d'entrée démarre en root le temps de donner au compte `corde` (uid / gid 8471) ce qui, dans
`/var/lib/corde`, ne lui appartient pas encore (un dossier partagé de NAS appartient à un utilisateur du NAS ;
`find … -exec chown -h`, liens non suivis, un seul système de fichiers), puis quitte root **pour de bon** :
`setpriv --reuid --regid --init-groups --inh-caps=-all --no-new-privs`, et `exec` du serveur (processus 1,
reçoit SIGTERM ; vérifié : arrêt en moins d'une seconde, code 0). Le passage d'uid 0 à 8471 vide les capacités
effectives, permises et ambiantes ; `no_new_privs` empêche d'en regagner par un `exec`. L'ensemble limite
(bounding set) n'est pas vidé (il faudrait `CAP_SETPCAP`) : sans moyen de regagner une capacité, il ne sert
plus. Les fichiers créés par le serveur le sont avec `umask 077`.

**D'où vient l'image (depuis la 1.12.0).** Le projet du guide la prend dans le registre de GitHub,
`ghcr.io/dultra123/corde-server:latest`, avec `pull_policy: always` : à chaque création du projet, Docker
regarde s'il existe une image plus récente et la prend ; un redémarrage du conteneur ou du NAS ne télécharge
rien. Ce que ça change :

- **Qui peut y écrire** : seulement le job `version` de la CI (`packages: write`, accordé à ce seul job),
  sur une poussée dans `main`, aux mêmes conditions que la release. Il pousse **les deux fichiers d'image
  de la release publiée**, retéléchargés d'elle (`docker load`, puis `docker push`), sans rien
  reconstruire : l'image du registre est celle que `smoke-test.sh` a essayée. Une image déjà dans le
  registre n'est jamais remplacée ; `latest` ne désigne que la dernière release.
- **À quoi le NAS se fie** : au compte GitHub du projet et à TLS vers `ghcr.io`. Il n'y a **pas de
  signature** de l'image vérifiée par le NAS (Docker n'en vérifie pas par défaut) : qui prendrait le
  contrôle du dépôt ou du compte pourrait publier une image `latest` que le NAS prendrait à la prochaine
  création du projet. C'est le même niveau de confiance que le fichier téléchargé à la main sur la page des
  versions (lui non plus n'était pas vérifié par le NAS), mais sans le regard du propriétaire sur la page ;
  d'où l'importance de la double authentification du compte et de la protection de `main`. L'application
  Windows, elle, vérifie une signature avant d'installer une mise à jour (§ mises à jour).
- **Rien d'automatique** : l'image ne change que quand le propriétaire arrête puis recrée le projet. Pour
  figer une version : `image: ghcr.io/dultra123/corde-server:<version>`, ou l'image importée depuis le
  fichier (`corde-server:<version>`, sans `pull_policy`), qui ne contacte aucun registre.
- **Ce que le registre voit** : l'adresse du NAS sur Internet et l'image demandée ; aucun identifiant
  (image publique), aucune donnée de Corde.

**Le projet compose** (`compose.yaml`, celui du guide) : système de fichiers en lecture seule (seuls
`/var/lib/corde` et un `/tmp` en mémoire de 16 Mo s'écrivent), `cap_drop: [ALL]` plus `CHOWN`,
`DAC_READ_SEARCH` (parcourir un dossier copié qui n'est pas encore à `corde`), `SETUID`, `SETGID` — utiles au
seul point d'entrée —, `no-new-privileges:true`, 512 Mo, 256 processus. Vérifié par la CI à chaque poussée
(`smoke-test.sh`) : processus 1 = `corde-server`, uid et gid 8471, `CapInh/CapPrm/CapEff/CapAmb` à zéro,
`NoNewPrivs: 1`, écriture hors des données refusée.

**Ce qui change par rapport au Pi :**

- **`Host`** : le nom de la machine que voit le serveur est celui du conteneur, pas celui du NAS. Les
  adresses IP restent acceptées ; un nom (celui du NAS, d'un VPN) s'ajoute par `CORDE_ALLOW_HOST`, noms
  séparés par des virgules, validés par le point d'entrée (lettres, chiffres, points, tirets ; jamais
  évalués) et passés un par un en `--allow-host`. Une valeur invalide empêche le démarrage.
- **Le terminal du conteneur** (`docker exec`, ou l'onglet terminal de Container Manager) entre en root,
  avec les seules capacités du conteneur. `/usr/local/bin/corde-server` y est le point d'entrée, qui repasse
  sous le compte `corde` avant de lancer le binaire : `corde-server pair | devices | revoke` lisent
  `hub/control.json` comme le service lui-même. Qui peut ouvrir ce terminal (un administrateur du NAS) a
  donc le pouvoir de `sudo corde-server pair` sur un Pi.
- **`corde-sauvegarde`** (même point d'entrée) écrit une archive du dossier de données **dans** ce dossier,
  en 0644 pour que l'administrateur du NAS la récupère : elle contient tout (comme la sauvegarde du Pi), le
  guide dit de l'effacer après.
- **La ressource partagée** : Corde n'est qu'un conteneur parmi d'autres ; un autre conteneur qui monterait
  le même dossier, ou un administrateur du NAS, lit tout. Rien de nouveau par rapport au point 3 du §7.1.

**Le premier code dans le journal (`--first-pairing-code`).** Sur un NAS, le propriétaire n'a pas de
terminal commode : sans autre voie, le premier appairage demanderait une commande. Avec l'option (activée
par défaut **dans l'image seulement**, par `CORDE_FIRST_PAIRING_CODE=1` ; absente partout ailleurs, et
`--role desktop` l'ignore), au démarrage et **seulement si aucun appareil n'est appairé**, le serveur émet un
code administrateur par le mécanisme du §7.2 (usage unique, 10 minutes, 3 erreurs, limites d'essais) et
l'écrit dans un cadre sur sa **sortie standard**, donc dans le journal du conteneur. Il n'est écrit nulle part
ailleurs (ni fichier, ni API : vérifié par test sur tout le dossier de données). Un appareil appairé, plus
rien ne s'affiche (vérifié par test et dans la CI) ; un redémarrage sans appareil donne un nouveau code,
l'ancien meurt avec le processus.

- **Qui peut le lire** : ceux qui lisent le journal du conteneur, c'est-à-dire, sur un NAS Synology, les
  **comptes administrateurs de DSM** (Container Manager est une application d'administration ; nous n'avons
  pas trouvé de réglage qui l'ouvre à un compte ordinaire, sans pouvoir le vérifier sur un NAS), plus
  quiconque a reçu l'accès au démon Docker en ligne de commande ; sur un autre système, ceux qui ont accès
  au démon Docker (`docker logs`). Tous ont déjà bien plus : ils peuvent ouvrir
  un terminal dans le conteneur et lancer `corde-server pair`, ou lire les données sur le disque. Le code
  dans le journal ne leur donne **rien de plus** que la commande ; c'est l'équivalent de `sudo corde-server
  pair` lancé par root sur un Pi.
- **Ce qui reste un risque** : le journal survit au code. Il est inoffensif une fois le code utilisé,
  expiré (10 minutes) ou le processus redémarré, mais une copie du journal envoyée à quelqu'un (pour un
  dépannage) **pendant ces 10 minutes** et avant tout appairage lui permettrait d'appairer un appareil
  administrateur. Une fois un appareil appairé, le journal ne contient plus de code utilisable. Les
  appareils inconnus se voient (et se révoquent) dans la page **Appareils**.
- **Un journal envoyé ailleurs** (syslog distant, outil de supervision) emporte le code : sur une telle
  installation, mettre `CORDE_FIRST_PAIRING_CODE=0` et passer par le terminal.
- Avec `CORDE_FIRST_PAIRING_CODE=0`, l'image se comporte comme le Pi : aucun code sans terminal.

## 8. L'application iPhone

Décision : [ADR 0011](adr/0011-application-mobile-capacitor.md). Guide : [IOS.md](IOS.md). Code :
`packages/ui/src/mobile/` (application), `crates/corde-server/src/net.rs` (`MOBILE_APP_ORIGIN`),
`guard.rs` (`origin_allowed`, CORS), `hub/auth.rs` (`token_of`, `WS_PROTOCOL`), `ws.rs`.

### 8.1 Ce que le serveur accepte

| Élément | Règle |
|---|---|
| Origine | `capacitor://localhost` exactement (schéma `capacitor`, hôte `localhost`, sans port) : l'origine par défaut de Capacitor sur iOS (`server.iosScheme` = `capacitor`, `server.hostname` = `localhost` ; vérifié dans `@capacitor/ios` 8.6.0, `CAPInstanceDescriptor.swift` / `.m`, et `@capacitor/cli`, `declarations.d.ts`), laissée telle quelle dans `apps/mobile/capacitor.config.json`. `capacitor://autre-chose`, `ionic://localhost`, un port ou des identifiants : refusés |
| « Ce PC » | jamais : `may_change_settings` ne reconnaît comme page de ce PC que celle du serveur lui-même et celles de la coquille. Les routes réservées au PC (§4) répondent 403 à l'application, même si la connexion venait de la boucle locale |
| `Host` | inchangé : l'application tape l'adresse IP du PC (ou son nom `.local`), qui n'est acceptée que si l'accès réseau est activé (§3, règle 1). Accès réseau coupé : 403 |
| CORS | l'origine est reflétée, `Authorization` est un en-tête autorisé ; pas de cookie entre origines |
| WebSocket | origine acceptée ; si l'application demande le sous-protocole `corde.v1`, le serveur le choisit (`WebSocketUpgrade::protocols`), sinon il n'en choisit aucun (navigateur : inchangé) |
| Serveur Corde | appairage `kind: "app"` : le jeton arrive dans la réponse, aucun cookie. Ensuite `Authorization: Bearer` sur HTTP ; sur le WebSocket, l'entrée `corde.token.<jeton>` de `Sec-WebSocket-Protocol`, lue **seulement** sur une demande de passage en WebSocket (`Upgrade: websocket`), jamais renvoyée. Un jeton en paramètre d'adresse (`?token=`) n'est **pas** lu : l'adresse complète finit dans le journal des requêtes (`TraceLayer`), les en-têtes non |

**Pourquoi accepter cette origine ne retire rien** : le contrôle `Origin` protège contre une **page web**
ouverte dans un navigateur (§2). Une page web ne peut pas avoir l'origine `capacitor://localhost` : elle
n'existe que dans une application qui embarque Capacitor et sert ses propres fichiers. Une application, elle,
n'est pas un navigateur : elle peut déjà envoyer n'importe quel `Origin`, ou aucun (accepté, comme `curl`).
L'accès réseau reste désactivé par défaut, et le serveur Corde exige toujours un appareil appairé.

### 8.2 Ce que fait l'application

- **Serveurs** : n'accepte une adresse en `http://` que vers une adresse qui n'est pas routée sur Internet
  (IPv4 10/8, 172.16/12, 192.168/16, 127/8, 169.254/16, 100.64/10 ; IPv6 de boucle locale, fc00::/7,
  fe80::/10 ; `localhost`, `.local`, nom sans point) ; ailleurs `https://` est exigé (`mobile/addresses.ts`).
  Au plus 10 serveurs. **100.64/10** (RFC 6598) est accepté depuis la 1.4.2 : c'est la plage où les VPN
  maillés numérotent leurs appareils (voie C d'[ACCES-EXTERIEUR.md](ACCES-EXTERIEUR.md)), et aucun serveur
  public ne peut porter une telle adresse. Limite, la même que pour les autres plages : VPN coupé, une
  requête vers cette adresse part sur le réseau où se trouve le téléphone (celui de l'opérateur pour
  100.64/10, le Wi-Fi d'un tiers pour 192.168/16), avec le jeton de l'appareil, en clair ; une machine qui
  y tiendrait cette adresse et ce port le recevrait. D'où la révocation côté serveur (§7).
- **Jeton** : gardé sous sa propre clé dans le stockage de l'application (Capacitor Preferences =
  `UserDefaults`, bac à sable de l'application), jamais dans la liste des serveurs, jamais affiché, jamais
  dans un journal ni un message d'erreur (testé). Envoyé seulement au serveur auquel il appartient. Un 401
  du serveur (révoqué) l'efface ; « Oublier l'appairage » demande d'abord au serveur de révoquer cet
  appareil. Il n'est pas dans le trousseau iOS (pas de module officiel) : il est inclus dans les sauvegardes
  de l'iPhone.
- **Requêtes vers un serveur Corde** : `fetch` et WebSocket depuis la webview, `credentials: "omit"`.
- **Planning des courses** : HTTP natif (`CapacitorHttp`, `URLSession`), deux adresses en dur
  (`mobile/schedule.ts`) et le `robots.txt` de leurs deux sites, demandé d'abord et suivi comme sur le
  serveur (§4), redirections suivies par l'application (au plus 3, `https://` sur le même site),
  20 s, 3 Mio, en-têtes du serveur (§4). `URLSession` garde les cookies qu'un site envoie : l'application
  les efface après chaque page (`CapacitorCookies.clearCookies`).
- **App Transport Security** (`Info.plist`) : `NSAllowsLocalNetworking` (noms sans point et `.local` en
  HTTP) et des exceptions `NSExceptionAllowsInsecureHTTPLoads` pour 10.0.0.0/8, 100.64.0.0/10 (1.4.2),
  172.16.0.0/12 et 192.168.0.0/16. D'après Apple (Quinn, DTS, forum « ATS and local IP addresses ») les adresses IP littérales
  échappent à ATS depuis iOS 10 ; la documentation d'iOS 17 parle d'exceptions en notation CIDR : les
  exceptions sont là pour le cas où ATS s'appliquerait aux adresses IP. Une adresse publique en HTTP reste
  bloquée par ATS (et refusée par l'application avant).
- **« Mes courses » partagées** (1.6, ADR 0019, `mobile/picks-sync.ts`) : l'application envoie sa copie des
  courses choisies et retirées à **chaque serveur de « Mes serveurs »** (`POST /api/races/picks/sync`,
  5 s au plus) et fusionne la réponse, validée entrée par entrée comme un choix fait sur le téléphone. Rien
  d'autre n'est envoyé (ni réglages, ni identité). Un serveur de la maison reçoit le jeton de l'appareil,
  lu par le seul module des serveurs ; un serveur de la maison non appairé n'est pas contacté. Le journal
  ne reçoit que des décomptes. Même limite que ci-dessus : hors du réseau de la maison et VPN coupé, la
  requête vers une adresse privée part sur le réseau où se trouve le téléphone.
- **Liens `corde://`** : ouvrent une page d'une liste fermée, sans paramètre ; ne déclenchent aucune action.
  Les widgets et l'activité en direct ouvrent `corde://races`.

### 8.2 bis Widgets et activité en direct (0.9, photos des courses en 0.10)

Décision : [ADR 0012](adr/0012-widgets-activite-en-direct.md). Code : `packages/ui/src/mobile/widgets.ts`,
`widget-sync.ts` (ce qui est écrit), `apps/mobile/ios/App/Shared/SharedStore.swift` (où),
`CordeWidgets/` (l'extension), `App/CordeNativePlugin.swift` (le pont), `App/WidgetImages.swift` (les
photos du widget « Courses en images », 0.10).

| Question | Réponse |
|---|---|
| **Ce qui est partagé avec l'extension** | un bloc JSON (format v1, ≤ 48 Kio) : le planning public déjà lu par le téléphone (noms des courses, circuits, classes, durées, heures de départ, à travers les filtres du pilote), ses départs choisis, la langue de l'interface. Depuis la 0.10, pour chaque course et chaque choix : **l'exigence SR / DR** de sa catégorie (réglages de la page Courses) et **ce qui manque au pilote** pour elle (`miss` : « sr », « dr » — qu'il est en dessous, pas ses notes), et la **clé de sa photo** (condensé FNV-1a de l'adresse, pas l'adresse). À part, dans le même groupe : au plus **8 photos réduites** des courses (JPEG ≤ 48 Kio chacune, sans métadonnées), une par élément. Les mêmes informations que la page Courses et que les notifications de rappel |
| **Ce qui ne l'est jamais** | adresse d'un PC ou d'un serveur Corde, jeton d'appairage, liste des serveurs, données de télémétrie, sessions, **notes SR / DR du profil** (seulement « en dessous de l'exigence » ou non), adresses des photos. Le bloc est construit champ par champ (`buildPayload`), pas copié du stockage (essais : aucune adresse ni le profil dans le bloc) |
| **Où** | des éléments du trousseau iOS (`kSecClassGenericPassword`) : le bloc (service `io.github.dultra123.corde.widgets`) et, depuis la 0.10, les photos (service `io.github.dultra123.corde.widgets.img`, compte = la clé, au plus 8), dans le groupe partagé `<équipe>.io.github.dultra123.corde.shared`, déclaré par le droit `keychain-access-groups` des deux cibles (dans l'application, en second, après son propre groupe : iOS range dans le premier groupe tout élément écrit sans groupe nommé, donc rien d'autre que ce bloc et ces photos n'arrive par défaut dans le groupe que lit l'extension) et par la clé `CordeKeychainGroup` de leur `Info.plist`. Accessible après le premier déverrouillage (`kSecAttrAccessibleAfterFirstUnlock`, pour qu'un widget se redessine téléphone verrouillé), jamais synchronisé avec iCloud (`kSecAttrSynchronizable` faux), pas dans les sauvegardes d'un autre appareil (règle du trousseau pour cette classe d'accès : migré seulement par une sauvegarde chiffrée). Les éléments du trousseau **survivent à la suppression de l'application** : rien de secret, et ils sont remplacés ou effacés à la réinstallation |
| **Qui le lit** | l'application et son extension seulement : le groupe commence par l'identifiant d'équipe, iOS refuse tout autre application. Le diagnostic de la page Courses dit seulement si le groupe est trouvé, jamais son nom (il contient l'identifiant d'équipe) |
| **Réseau** | l'extension : **aucune requête** (contrôlé par `xcodeproj.test.mjs` : aucun appel réseau dans le code qu'elle compile). L'application : le planning de la page Courses (mêmes deux pages, mêmes règles §8.2) et, depuis la 0.10, les **photos des courses que ces pages citent** (au plus 8, seulement planning activé et application ouverte) : adresse passée par `safeImage` côté TypeScript, puis `https` seulement, aucun hôte en adresse IP littérale, ni `localhost` ni `.local` (redirections comprises), `URLSession` éphémère sans cookies, cache ni `Referer`, 15 s, 4 Mo au plus, décodage par ImageIO réduit (≤ 60 mégapixels annoncés, vignette ≤ 720 px), réencodage en JPEG. L'hébergeur d'une photo voit l'adresse IP du téléphone (comme quand l'interface l'affiche) |
| **Activité en direct** | démarrée et terminée par l'application, au premier plan seulement (règle d'iOS) ; contenu : nom, circuit, classes, catégorie, heure de départ. **Aucune notification push** (pas d'APNs, `pushType: nil`) : aucun jeton d'activité n'est créé ni envoyé où que ce soit ; le décompte tourne seul et iOS la marque périmée à l'heure du départ |
| **Pourquoi pas un App Group** | il faudrait le créer à la main sur le portail d'Apple (l'API ne le fait pas) ; le trousseau partagé ne demande rien. Effet pour la sécurité : équivalent (stockage dans le bac à sable de l'équipe, illisible par une autre application). Pour les photos, le trousseau n'est pas l'endroit naturel (pas de taille maximale documentée ; 8 × 48 Kio au plus) : repli possible vers un App Group, qui ne toucherait que `SharedStore.swift` |
| **Boutons du widget en images** | ‹ › sont des intentions (`AppIntent`, iOS 17) exécutées **par l'extension** : elles changent un décalage de page dans ses propres `UserDefaults`, rien d'autre (pas d'ouverture de l'application, pas de réseau) |

Ce qui reste visible : un widget ou l'activité affichent le nom des courses choisies et leur heure **sur
l'écran verrouillé** (comme les notifications de rappel). Le pilote les retire comme tout widget, coupe
l'activité dans les réglages de la page Courses, ou dans Réglages de l'iPhone → Corde → Activités en direct.

### 8.3 Ce qui ne protège pas

- Le trafic vers le PC ou le serveur Corde reste en **HTTP non chiffré** sur le réseau de la maison (§2,
  §7.1) : quelqu'un qui contrôle le Wi-Fi peut lire les données et voler le jeton d'appairage de
  l'application. Dehors : le VPN.
- Un **iPhone volé et déverrouillé** ouvre l'application et donc le serveur Corde jusqu'à la révocation de
  cet appareil (page Appareils, `sudo corde-server revoke`).

### 8.4 Signature et envoi vers TestFlight (CI)

Workflow `.github/workflows/ios.yml`, scripts `apps/mobile/scripts/` (`asc-key.sh`, `asc-api.mjs`,
`ios-signing.sh`, `xcode-signing.mjs`).

- **Secrets** : `APPSTORE_API_KEY` (clé d'API App Store Connect, accès Admin), son ID, l'ID d'émetteur et
  le Team ID. Ils ne sont lus que par les jobs `cle-api` et `testflight`, qui ne tournent que sur
  `dultra123/corde`, sur une poussée vers `main` ou un lancement manuel — jamais sur une demande de fusion
  ni sur un fork. La clé n'est écrite que dans un dossier temporaire du runner (0600), effacée à la fin.
- **Rien n'est affiché** : un secret mal collé n'est décrit que par sa longueur et sa forme ; le nom du
  certificat, qui contient le nom du titulaire du compte, est masqué dans le journal.
- **Certificat de distribution**, deux modes :
  - **sans** le secret facultatif `APPLE_DIST_KEY_BASE64` : sa clé privée est créée sur le runner, rangée
    dans un trousseau temporaire ouvert au seul outil de signature, et disparaît avec la machine. Elle n'est
    ni dans le dépôt, ni dans les secrets, ni dans un cache. Un certificat ne sert donc qu'à une exécution
    (et Apple envoie un e-mail de révocation à chaque build) ;
  - **avec** ce secret (clé privée RSA 2048, PEM en base64) : la clé est donnée à la seule étape
    « Certificat et profils… » du job `testflight`, vérifiée (base64, clé privée lisible sans mot de
    passe, RSA, 2048 bits, cohérente) sans jamais être affichée — un secret mal collé n'est décrit que par
    sa longueur et sa forme —, écrite en 0600 dans le dossier temporaire, puis dans le trousseau
    temporaire, effacés à la fin. Le certificat du compte qui porte la même clé publique (comparée en
    SPKI) et expire dans plus de 30 jours est réutilisé ; sinon un certificat est créé avec cette clé.
    **Conséquence assumée** : la clé privée vit maintenant aussi dans les secrets du dépôt (et chez le
    propriétaire) ; qui a la main sur ces secrets peut signer une application au nom du compte pendant la
    validité du certificat — c'était déjà vrai avec la clé d'API Admin, qui peut créer des certificats. En
    cas de doute : changer de clé (un nouveau secret ; le certificat de l'ancienne est révoqué au build
    suivant) ou supprimer le secret.
  - Le journal ne montre ni le contenu ni le sujet d'un certificat (son nom contient le nom du titulaire du
    compte, masqué s'il revient dans une réponse) : seulement l'empreinte SHA-256 (16 premiers caractères)
    de la clé publique stable et des dates d'expiration.
- **Ce que le script peut révoquer** : uniquement un certificat de type « Distribution » attaché à un profil
  dont le nom commence par « Corde CI » — c'est-à-dire ceux qu'il a créés. Jamais un certificat géré par
  Apple, de développement, ou attaché à un autre profil. Avec la clé stable, il ne révoque pas non plus le
  certificat de cette clé tant qu'il reste plus de 30 jours avant son expiration ; il peut le réutiliser
  même s'il n'est attaché à aucun profil « Corde CI », sans jamais le révoquer dans ce cas.
- **Ce que le script peut créer** (0.9) : un certificat par exécution (sans la clé stable ; avec, un par
  an), un profil App Store par identifiant
  (« Corde CI <n> » pour l'application, « Corde CI <n> widgets » pour l'extension), et l'identifiant de
  l'extension `io.github.dultra123.corde.widgets` s'il manque (nom « Corde Widgets », aucune capacité).
  Jamais l'identifiant de l'application : s'il manque, arrêt avant tout ménage.
- **Contrôle avant l'envoi** : l'application, ses frameworks et l'extension doivent porter une signature
  « Apple Distribution », un profil embarqué, et le droit `keychain-access-groups` avec le groupe partagé ;
  seul « oui / non » est affiché (la valeur commence par l'identifiant d'équipe).
- **Le jeton de l'API** (ES256, 10 minutes) n'est envoyé qu'à `api.appstoreconnect.apple.com` ; une adresse
  de « page suivante » qui pointerait ailleurs est refusée.
- **Limite assumée** : une clé Admin peut tout faire dans App Store Connect, sauf ce qui est réservé au
  titulaire du compte. C'est l'accès avec lequel l'envoi a été vérifié ; qui a la main sur les secrets du
  dépôt a donc la main sur le compte App Store Connect.

## 9. L'application Android

Décision : [ADR 0013](adr/0013-application-android.md). Guide : [ANDROID.md](ANDROID.md). Code : le même
que l'iPhone (`packages/ui/src/mobile/`, choix par plateforme dans `device.ts`, `android.ts`), projet
`apps/mobile/android/` (manifeste, `res/xml/network_security_config.xml`,
`res/xml/data_extraction_rules.xml`, `app/build.gradle`), CI `.github/workflows/android.yml`.

### 9.1 Origine et serveur

| Élément | Règle |
|---|---|
| Origine des pages | `http://localhost` (sans port) : `server.androidScheme` = `http` dans `apps/mobile/capacitor.config.json` ; la webview sert l'interface embarquée à cette adresse, sans passer par le réseau. Choisie parce que la valeur par défaut de Capacitor (`https://localhost`) ferait de chaque appel au PC (`http://192.168.…`) du « contenu mixte », bloqué par la webview sauf à l'autoriser pour tout (`allowMixedContent`, laissé à `false`) |
| Côté serveur | `http://localhost` exactement (sans port) est l'origine de l'application (`net::origin_is_android_app`, §3 règle 2) : acceptée pour l'`Origin`, CORS (avec `Authorization`) et le WebSocket, sur le PC comme sur le serveur Corde, **quand la connexion vient d'un autre appareil**. Fonctionne avec un Corde 0.8 ou plus |
| « Ce PC » | jamais : les routes réservées (§4) exigent que la connexion TCP vienne de la boucle locale **et** que la page soit celle du serveur ou de la coquille (`may_change_settings`). Un téléphone se connecte depuis son adresse du Wi-Fi ou du VPN, jamais `127.0.0.1` (essai `guard.rs`, `the_android_application_is_allowed_but_never_counts_as_this_pc`) |
| Serveur Corde | comme l'iPhone (§8.1) : appairage `kind: "app"`, `Authorization: Bearer`, jeton en sous-protocole WebSocket ; sans jeton, 401 (essai `tests/mobile_app.rs`, `the_android_application_pairs_with_the_home_server_from_its_origin`) |

**Pourquoi c'est sans risque nouveau** : une page web ouverte dans un navigateur n'a l'origine
`http://localhost` que si elle est servie **par la machine même du navigateur**, sur le port 80. Sur un
téléphone, seule l'application Corde sert des pages à cette adresse dans sa webview. Sur le PC (ou sur la
machine du serveur Corde), ce serait la page d'un serveur web local — un autre logiciel : depuis la 1.8.1,
cette origine y est **refusée** quand la connexion vient de la machine elle-même (un téléphone ne se
connecte jamais depuis la boucle locale). Différence avec l'iPhone : `capacitor://localhost` ne peut être
l'origine d'aucune page web, où que ce soit. Limite à connaître : un serveur Corde lancé dans un conteneur
dont la redirection de ports présente **toutes** les connexions comme locales (`127.0.0.1` ; certains
modes « sans privilèges ») refuserait donc l'application Android ; l'image du guide Synology et un Pi ne
sont pas dans ce cas (les appareils y arrivent avec leur adresse, ou celle du pont du conteneur).

### 9.2 Ce que fait l'application

- **Serveurs, jeton, requêtes, planning, liens** : les mêmes règles que sur iPhone (§8.2) — `http://`
  seulement vers le réseau privé ou local (`mobile/addresses.ts`), jeton à part dans les préférences de
  l'application (Capacitor Preferences = `SharedPreferences`, dans son bac à sable), planning par le HTTP
  natif (`CapacitorHttp` = `HttpURLConnection`) avec les mêmes limites, cookies effacés après chaque page,
  liens `corde://` limités à une liste de pages.
- **Trafic en clair** (`network_security_config.xml`) : **autorisé pour toutes les adresses**. Android ne
  sait pas le limiter à des plages d'adresses privées (un `domain-config` prend des **noms** d'hôtes, pas
  des plages comme `192.168.0.0/16`). La limite est donc dans le code de l'application, pas dans le système :
  `addresses.ts` refuse un serveur `http://` dont l'adresse est publique. Le fichier refuse en plus le clair
  vers `racecontrol.gg` et `lmu.tools` (que le code lit déjà en `https` seulement). Seules les autorités de
  certification du système sont acceptées (aucune ajoutée par l'utilisateur). À retenir : une faille qui
  ferait appeler une adresse publique en `http://` par l'application ne serait pas arrêtée par Android.
- **Sauvegardes** : `android:allowBackup="false"` et `data_extraction_rules.xml` excluent **tout** (tous
  les domaines, sauvegarde dans le nuage et transfert d'appareil à appareil). Le jeton d'appairage, les
  adresses des serveurs et les choix de courses ne partent ni chez Google ni sur un autre téléphone.
  Différence avec l'iPhone, où ces données suivent les sauvegardes de l'appareil (§8.2).
- **Autorisations** (liste exacte vérifiée par la CI sur le manifeste fusionné) : `INTERNET` ;
  `POST_NOTIFICATIONS`, `SCHEDULE_EXACT_ALARM`, `RECEIVE_BOOT_COMPLETED`, `WAKE_LOCK` (rappels) ; `CAMERA`
  (demandée au toucher de « Scanner le QR code ») ; la permission « signature »
  `io.github.dultra123.corde.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION` d'androidx.core (protège ses propres
  récepteurs, accordée à Corde seule). Aucune localisation, aucun accès aux fichiers.
- **Aucune bibliothèque Google** : ML Kit (que le module du lecteur de QR code tire, et qui envoie des
  rapports d'usage à Google), Play services, Firebase et `datatransport` sont exclus de l'APK ; la CI vérifie
  les dépendances et les classes définies dans l'APK. L'application fonctionne sur un téléphone sans
  services Google (essayée sur une image AOSP).
- **Composants exportés** : l'activité principale seulement (lanceur et liens `corde://`), plus ceux des
  bibliothèques qu'une autorisation du système réserve au système ou à l'outil de débogage (liste affichée et
  vérifiée par la CI sur le manifeste fusionné). Les récepteurs du module de notifications ne sont pas
  exportés.
- **Débogage** : la webview n'est inspectable que dans le build Debug ; les **entrées de l'essai de fumée**
  (`DebugHooks.java` : programmer un rappel de test, appeler une adresse `http://`, ouvrir le lecteur) n'existent
  que dans le build Debug (`src/debug`) ; le build Release en a une version vide. Aucune ne lit ni ne change
  les données du pilote.

### 9.3 Ce qui ne protège pas

- Comme sur iPhone (§8.3) : le trafic vers le PC ou le serveur Corde reste en **HTTP non chiffré** sur le
  réseau de la maison ; un **téléphone volé et déverrouillé** ouvre le serveur Corde jusqu'à la révocation.
- L'APK s'installe hors du Play Store : le pilote doit autoriser « Installer des applis inconnues » pour son
  navigateur le temps de l'installation (il peut la retirer ensuite, [ANDROID.md §2](ANDROID.md#2-installer-lapplication-pour-le-pilote)).
  Une mise à jour n'est acceptée par Android que signée par **la même clé** que l'application installée.

### 9.4 Signature et publication (CI)

Workflow `.github/workflows/android.yml`, script `apps/mobile/scripts/android-signing.sh` (essais :
`android-signing.test.sh`).

- **Secrets** : `ANDROID_KEYSTORE_BASE64` (magasin PKCS12 encodé en base64, clé `corde`) et
  `ANDROID_KEYSTORE_PASSWORD` (le même pour le magasin et la clé). Lus seulement par le job `release`, qui
  ne tourne que sur `dultra123/corde`, sur `main`, jamais sur une demande de fusion ni un fork. Sans eux, le
  job le dit et réussit.
- **Le magasin** n'est écrit que dans un dossier temporaire du runner (0700, fichier 0600) et effacé à la
  fin du job, même en cas d'échec. Le mot de passe n'est passé qu'à Gradle, par l'environnement de l'étape ;
  il n'est écrit dans aucun fichier.
- **Rien n'est affiché** que des longueurs, des formes et l'**empreinte SHA-256** du certificat : ni le mot
  de passe, ni le magasin, ni le nom du certificat (`Owner: CN=…`, que le propriétaire est invité à ne pas
  remplir avec son vrai nom : le certificat est lisible par tous dans l'APK).
- **Contrôle** : `apksigner verify` (schéma v2 ou v3, un seul signataire, empreinte égale à celle du
  magasin) et `jarsigner` / `keytool` pour le bundle (même certificat).
- **Branches** : le même chemin est essayé avec une **clé jetable** créée par le job (`throwaway`), masquée
  dans le journal comme un secret ; rien n'est publié.
- **Publication** : `contents: write` seulement pour ce job ; il remplace l'APK de la pré-release
  `continuous` et n'ajoute un APK à une release numérotée que si elle n'en a pas (jamais remplacé).

## 10. Revue de novembre 2026 (1.8.1)

Relecture de tout le code avec les yeux d'un attaquant : serveur (routes, garde, appairage, fichiers,
requêtes sortantes), fenêtre de bureau, interface, applications, chaîne de publication, dépendances. Le
modèle des sections précédentes a tenu : aucune faille qui donne à un site web ou à une machine d'Internet
la lecture des données, l'écriture sur le PC ou l'exécution de code n'a été trouvée. Ce qui a été trouvé
relève du durcissement — des portes qui n'auraient dû être qu'entrouvertes. Tout est corrigé dans la 1.8.1.

| # | Constat | Qui pouvait s'en servir | Gravité | Correction |
|---|---|---|---|---|
| 1 | L'interface pouvait être affichée dans un cadre par un autre site (détournement de clic) ; aucune politique de contenu ; `nosniff` seulement sur les médias | un site ouvert dans le navigateur du PC pendant que Corde tourne | moyenne | §3 règle 7 |
| 2 | La page d'un autre logiciel du PC (autre port de la boucle locale) avait tous les droits de « ce PC » : lire, supprimer, ouvrir l'accès réseau, lier Corde à un serveur de son choix | une page servie par un autre logiciel du PC, ou une faille de ce logiciel | moyenne | §3 règle 2, `--dev-origins` |
| 3 | Aucune limite de connexions ni de délai : quelques centaines de connexions muettes bloquaient le serveur | toute machine qui atteint le port (réseau local ; serveur Corde : avant tout appairage) | moyenne (déni de service) | §3 règle 8 |
| 4 | Noms de périphériques de Windows acceptés comme identifiant de disposition et comme fichier `base` | un appareil du réseau local, accès réseau activé | faible à moyenne (blocage de fils du serveur, écriture vers un port série) | §5 |
| 5 | Dispositions sans limite de nombre ni de taille | un appareil du réseau local, accès réseau activé | faible (disque, mémoire) | §5 |
| 6 | Une route qui change quelque chose était ouverte au réseau par défaut si on oubliait de la lister | personne aujourd'hui (aucune route oubliée) ; risque pour la suite | préventif | §3 règle 4 |
| 7 | Serveur Corde : on pouvait lui demander si un fichier quelconque existait ; position d'un morceau qui déborde ; fichiers incomplets jamais nettoyés ni bornés ; paquets décodés tous à la fois | un appareil **appairé** | faible | §7.4 |
| 8 | Serveur Corde : deux demandes simultanées pouvaient retirer les deux derniers administrateurs ; un appareil révoqué à l'instant exact de l'ouverture de son WebSocket le gardait | un appareil administrateur ; course de quelques millisecondes | très faible | §7.2, `ws.rs` |
| 9 | Le PC suivait les redirections du serveur auquel il est lié | qui contrôle ce serveur ou le réseau entre les deux | faible | §7.5 |
| 10 | Analyse de la session en cours recalculée à chaque demande ; un canal nommé mille fois lu mille fois ; appels au modèle de langage sans plafond | un appareil du réseau local (ou appairé) | faible (charge du PC pendant une course, facture) | §5 |
| 11 | `?server=` dans l'adresse de la page pointait l'interface vers n'importe quel serveur | qui fait ouvrir un lien au pilote | faible (affichage de fausses données) | l'interface ne suit `?server=` que vers une adresse du réseau de la maison (`net/url.ts`) ; l'adresse tapée dans les réglages n'est pas limitée |
| 12 | SQLite embarqué concerné par un avis de sécurité | qui peut écrire dans le dossier de données | faible | §5, `rusqlite` 0.41 |
| 13 | Actions GitHub désignées par une étiquette (qui peut être déplacée) dans les tâches qui signent les mises à jour | qui compromet le dépôt d'une de ces actions | chaîne de publication | toutes épinglées sur un commit (`.github/workflows/`) |

**Ce qui reste, par choix** (inchangé, décrit plus haut) : pas de compte ni de mot de passe sur le PC ; HTTP
en clair sur le réseau de la maison (§2, §7.1) ; une machine hostile du Wi-Fi lit ce que l'interface montre
quand l'accès réseau est activé, y compris des chemins du PC (§5) ; le cookie du serveur Corde n'est pas
isolé par port (un autre service web de la même machine, sur un autre port, le reçoit dans ses requêtes :
ne pas faire tourner sur la machine du serveur Corde un service web auquel on ne fait pas confiance) ; la
fenêtre de bureau n'a pas de garde de navigation propre (ses commandes — démarrage avec Windows,
redémarrage, mises à jour signées — ne sont accordées qu'aux pages de la boucle locale, et l'interface
n'ouvre aucun lien vers une autre page locale).

**À faire par le propriétaire du dépôt** (réglages de GitHub, hors du code) : activer le signalement privé
des failles (c'est la voie qu'indique [SECURITY.md](../SECURITY.md)), l'analyse des secrets avec blocage à
la poussée, les alertes Dependabot ; interdire la suppression et la réécriture de la branche `main` ;
protéger le compte par une double authentification.
