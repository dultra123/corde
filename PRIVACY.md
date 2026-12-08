# Vie privée

Ce document décrit ce que Corde fait **aujourd'hui** (version 0.8) avec tes données. Il est vérifié dans le
code ; s'il devient faux, c'est un bogue à signaler.

## En bref

- **Tout reste sur ton PC.** Corde n'a pas de serveur en ligne, pas de compte, pas de télémétrie, pas de
  statistiques d'usage, pas de publicité.
- **Rien n'est envoyé sur Internet**, sauf si tu actives toi-même l'extracteur LLM optionnel (voir plus bas).
- **L'application de bureau vérifie les mises à jour sur GitHub** (activé par défaut, désactivable) : elle
  lit un petit fichier public ; GitHub voit l'adresse IP de ta connexion, rien d'autre n'est envoyé (voir
  plus bas).
- **Deux pages publiques peuvent être lues, si tu l'actives** : le planning des courses en ligne
  (racecontrol.gg et lmu.tools), désactivé par défaut. Rien de toi n'y est envoyé (voir plus bas).
- **L'accès depuis le réseau local est désactivé par défaut** : seul ton PC peut ouvrir Corde tant que tu
  n'as pas activé l'accès depuis le téléphone.
- **Serveur Corde de la maison (optionnel, 0.7)** : si tu installes Corde serveur sur ta propre machine
  (Raspberry Pi) et que tu y appaires ton PC, le PC lui envoie tes sessions **sur ton réseau** ; rien ne passe
  par Internet ni par un service à nous (voir plus bas).
- **Application iPhone (0.8)** : elle garde tes serveurs, tes courses et tes réglages **sur le téléphone**,
  lit les deux pages du planning si tu l'actives, et ne parle qu'aux serveurs Corde que tu as ajoutés.
  Rien n'est envoyé ailleurs (voir plus bas).
- **Application Android (1.0)** : la même, sans aucune bibliothèque Google ; ses données ne partent ni dans
  la sauvegarde Google ni vers un nouveau téléphone (voir plus bas).
- **Tableau de bord du téléphone (1.1)** : garder l'écran allumé et « Voir une démonstration » ne font aucun
  appel réseau ; la démonstration est calculée sur l'appareil et n'est pas gardée (voir plus bas).

## Ce que Corde lit (en lecture seule)

| Source | Quoi |
|---|---|
| Mémoire partagée du jeu qui tourne (Le Mans Ultimate : `LMU_Data` ; Assetto Corsa Competizione, Assetto Corsa, Assetto Corsa EVO, Assetto Corsa Rally et iRacing : celle que chacun publie ; rFactor 2 : celle du plugin de mémoire partagée livré avec le jeu) | la télémétrie en direct : ta voiture, la session, la météo, et le classement en direct (avec les noms des autres pilotes, pour Le Mans Ultimate et iRacing). Corde n'y écrit rien et n'envoie aucune commande au jeu |
| Paquets de télémétrie que DiRT Rally 2.0 envoie (depuis la 1.15), reçus sur ton PC seulement (`127.0.0.1`, port 20780) | les mesures de ta voiture sur la spéciale : vitesse, régime, pédales, freins, chrono, distance. Ces paquets ne contiennent aucun nom. Corde les écoute sans jamais rien renvoyer, et ne touche pas au fichier de réglages du jeu : la ligne qui active l'envoi, c'est toi qui l'ajoutes |
| API locale du jeu (`http://127.0.0.1:6397`, sur ton PC) | uniquement des requêtes de lecture (`GET`) d'une liste fermée : description de l'API, données du garage (limites des réglages de ta voiture). Jamais ton profil, jamais de ticket d'authentification, jamais une écriture |
| Fichiers de résultats du jeu (`UserData\Log\Results\*.xml`) | tes résultats de course, de qualification et d'essais. **Ils contiennent les noms et les temps des autres pilotes de la session** |
| Fichiers de réglages du jeu (`UserData\player\Settings\…\*.svm`) et `UserData\player\Settings.JSON` | tes réglages de voiture (pour proposer des modifications) et le port de l'API locale du jeu |

## Ce que Corde écrit

Dans son **dossier de données**, `%LOCALAPPDATA%\Corde` (sous Linux : `~/.local/share/corde`) :

- `corde.db` : tes sessions, tours, événements, les résultats importés (dont le classement complet, donc les
  noms des autres pilotes), tes ressentis écrits dans la page Ingénieur, les analyses ;
- `sessions\…\*.parquet` : les échantillons de télémétrie enregistrés ;
- `layouts\` : tes dispositions du tableau de bord ; `settings.json` : tes réglages (accès réseau, planning
  des courses…) ;
- `races\` : les courses que tu as choisies (nom, circuit, heure de départ), les réglages de la page Courses
  (délais de rappel, ton DR / SR tels que tu les as saisis, exigences d'accès, correction d'heure) et la
  liste des rappels déjà envoyés ;
- `diagnostics\lmu-api\` : une copie de la description de l'API locale du jeu et des données du garage ;
- `diagnostics\races\` : seulement si une page de planning n'a pas pu être lue, la copie de cette page
  publique (une par site, remplacée à chaque fois) ;
- `diagnostics\dirt-rally-2\` : seulement si tu roules sur DiRT Rally 2.0, et tant que ce jeu est
  expérimental : une copie des paquets des dernières spéciales (un toutes les 50 ms ; trois fichiers de
  16 Mo au plus, les plus anciens effacés). Des mesures de la voiture, aucun nom. Elle sert à corriger la
  lecture de ce jeu ; tu peux l'effacer quand tu veux ;
- `logs\` (application de bureau) : le journal. Il peut contenir des chemins de ton PC (donc le nom de ton
  compte Windows) et ton nom de pilote.
- seulement si tu as appairé un serveur Corde : `hub-link.json` (adresse du serveur et clé de ce PC auprès de
  lui) et `sync-hashes.json` (sommes de contrôle des fichiers d'échantillons, pour ne pas les renvoyer).

**Ces données ne quittent pas ton PC**, y compris les fichiers de résultats et les noms des autres pilotes
qu'ils contiennent.

Hors de ce dossier, Corde n'écrit que :

- les fichiers de réglage `Corde_*.svm`, dans le dossier `Settings` du jeu, **uniquement quand tu cliques
  sur « Créer les fichiers de réglage »** (jamais en écrasant un fichier existant) ;
- pour l'application de bureau : son profil d'affichage (WebView2) et la position de la fenêtre, dans
  `%LOCALAPPDATA%\app.corde.desktop` et `%APPDATA%\app.corde.desktop`, et l'entrée « démarrer avec Windows »
  si tu l'actives.

L'interface garde aussi quelques préférences dans le stockage local de ton navigateur (langue, adresse du serveur, dispositions,
navigation automatique, son des rappels de course), sur chaque appareil.

## Accès depuis le réseau local

Désactivé par défaut. Quand tu l'actives (bouton de l'écran d'accueil), **tout appareil connecté au même
réseau** peut ouvrir Corde et voir ce que l'interface montre : sessions, télémétrie, résultats avec les noms
des autres pilotes, chemins de dossiers. Certaines actions restent réservées au PC (suppressions, création
des fichiers de réglage, réglages). Active-le seulement sur un réseau de confiance, et coupe-le quand tu n'en
as plus besoin. Détails : [docs/SECURITY-MODEL.md](docs/SECURITY-MODEL.md).

## Serveur Corde de la maison (optionnel, 0.7)

Tu peux installer **Corde serveur** sur une machine à toi, toujours allumée, chez toi (un Raspberry Pi :
[docs/SERVEUR.md](docs/SERVEUR.md)). Rien ne se passe tant que tu n'y as pas **appairé** ton PC.

- **Ce que le PC lui envoie**, après chaque session terminée, au démarrage et toutes les 5 minutes : tes
  sessions (tours, événements, réglages capturés, fichiers d'échantillons), tes **résultats importés** (dont
  le classement complet : **les noms des autres pilotes**), tes ressentis et les itérations de l'ingénieur.
  Pas les dispositions, ni les réglages, ni tes choix de courses.
- **Ce que le serveur renvoie au PC** : les ressentis que tu as saisis sur le serveur.
- **Par où** : directement du PC à l'adresse que tu as donnée (ton réseau local, ou ton propre VPN), en HTTP,
  jamais par un proxy, jamais par un service en ligne. Corde n'a pas de serveur à nous.
- **Qui peut lire le serveur** : seulement les appareils que tu as appairés avec un code obtenu sur le serveur
  lui-même. Sur le réseau de la maison, ce trafic n'est **pas chiffré** (comme l'accès depuis le téléphone) :
  dehors, passe par un VPN ([docs/ACCES-EXTERIEUR.md](docs/ACCES-EXTERIEUR.md)).
- **Ce que le serveur garde**, dans `/var/lib/corde` : les mêmes données que le PC (`corde.db`, `sessions/`),
  la liste des appareils appairés (`hub/devices.json` : nom, dates, empreinte de la clé, jamais la clé
  elle-même), le dernier PC qui a envoyé quelque chose (nom, version, adresse de son direct), ses propres
  choix et réglages de courses (`races/`), et son journal système (`journalctl -u corde` : adresses IP des
  appareils qui s'appairent ou sont refusés ; jamais un code ni une clé).
- **Le serveur lui-même ne contacte Internet** que si un appareil administrateur active le planning des
  courses en ligne sur lui (mêmes deux pages, mêmes règles que plus bas).
- **Sur un NAS (image de conteneur)** : ce n'est pas Corde mais le NAS (Docker, Container Manager) qui va
  chercher l'image de Corde serveur dans le registre de GitHub (`ghcr.io`), quand tu crées le projet et à
  chaque mise à jour ; Container Manager peut aussi y regarder de lui-même si une image plus récente existe.
  GitHub voit alors l'adresse de ta connexion, comme pour un téléchargement, et rien d'autre : aucune donnée
  de Corde n'y part, et le téléchargement est anonyme (pas de compte). Pour l'éviter : installe l'image
  depuis le fichier de la page des versions ([docs/SYNOLOGY.md §5](docs/SYNOLOGY.md)).
- **Effacer** : supprimer une session sur le PC ne la supprime pas du serveur ; supprime-la aussi sur le
  serveur (appareil administrateur), ou efface tout le serveur (`sudo /opt/corde/uninstall.sh --purge`).
  Pour que le PC arrête d'envoyer : Réglages → Serveur Corde → **Dissocier**.

## Application iPhone

L'application iPhone (0.8, [docs/IOS.md](docs/IOS.md)) est l'interface de Corde dans une application. Elle
n'a ni compte, ni statistiques d'usage, ni publicité, ni service à nous.

- **Ce qu'elle lit** :
  - si tu actives le planning dans sa page Courses : les deux mêmes pages publiques, `https://racecontrol.gg/`
    et `https://lmu.tools/schedule`, **lues par le téléphone lui-même**, seulement quand l'application est
    ouverte, au plus toutes les 10 / 60 minutes (« Actualiser » au plus une fois par minute), avec une
    requête `GET` et l'en-tête `User-Agent: Corde/<version> (+https://github.com/dultra123/corde)`, sans
    compte ni donnée de pilote. Comme sur le PC, le fichier `robots.txt` de chaque site est demandé
    d'abord (au plus une fois par jour) et suivi. Les cookies qu'un site enverrait sont effacés après
    chaque lecture. Les
    images des courses viennent directement des adresses `https://` données par les sites, sans `Referer` ;
  - **les photos des courses, pour le widget « Courses en images » (0.10)** : l'application télécharge
    elle-même les photos des courses que ces deux pages citent, **au plus 8** (celles des courses que montre
    le widget), **seulement quand le planning est activé et que Corde est ouverte**, depuis l'adresse
    `https://` donnée par le site (jamais une adresse IP écrite telle quelle, ni `localhost`, ni un nom en
    `.local`), sans
    cookie, sans `Referer`, avec le même `User-Agent`. L'hébergeur de ces images voit **l'adresse IP du
    téléphone**, comme quand l'interface les affiche ;
  - les serveurs Corde **que tu as ajoutés** dans « Mes serveurs » (ton PC, ton serveur Corde), à l'adresse
    que tu as saisie ou scannée : les mêmes pages que dans le navigateur ;
  - l'appareil photo, **seulement** quand tu touches « Scanner le QR code », pour lire le QR code affiché par
    Corde sur ton PC. Aucune image n'est gardée.
- **Ce qu'elle garde sur le téléphone** (stockage de l'application, effacé avec elle) : la liste de tes
  serveurs (nom, adresse), le serveur actif, la **clé d'appairage** de ton serveur Corde (jamais affichée),
  tes courses choisies, les réglages de la page Courses (délais de rappel, DR / SR saisis, affichage,
  correction d'heure), le choix d'activer le planning, et quelques préférences d'affichage (langue…). Les
  pages du planning ne sont gardées qu'en mémoire, le temps que l'application est ouverte. Ces données
  sont incluses dans les sauvegardes de ton iPhone (iCloud ou ordinateur), comme celles de toute
  application.
- **Les rappels** sont des **notifications locales** programmées par l'application sur le téléphone : rien
  ne passe par un service de notifications (pas de notification push).
- **Widgets et compte à rebours (0.9)** : pour ses widgets (écran d'accueil, écran verrouillé) et le compte à
  rebours de la Dynamic Island, l'application range sur le téléphone, dans un élément du trousseau iOS
  partagé avec ses propres widgets seulement, une copie du planning lu, de tes courses choisies et de la
  langue. Jamais l'adresse d'un serveur ni la clé d'appairage. Les widgets ne lisent rien sur Internet. Ils
  montrent le nom et l'heure de tes courses **sur l'écran verrouillé** : retire-les comme n'importe quel
  widget, ou coupe le compte à rebours dans les réglages de la page Courses. Depuis la 0.10, cette copie
  dit aussi, pour chaque course, le SR / DR qu'elle demande et si ton profil est en dessous (pas tes notes
  elles-mêmes) ; et l'application garde à côté, dans le même trousseau, une **copie réduite des photos**
  téléchargées pour le widget (au plus 8, 48 Kio chacune). Couper le planning les efface. Particularité du
  trousseau : ces éléments **restent sur le téléphone si tu supprimes l'application** (ils sont remplacés
  ou effacés quand tu la réinstalles ; rien de secret dedans).
- **Rien n'est envoyé ailleurs** : ni à nous, ni à Apple par l'application (Apple voit, comme pour toute
  application installée par TestFlight, les rapports de plantage si tu as accepté de les partager dans les
  réglages de l'iPhone), ni aux sites du planning au-delà des requêtes décrites plus haut.
- **Effacer** : supprimer l'application efface tout ce qu'elle garde, sauf la copie des widgets rangée dans
  le trousseau (plus haut : coupe le planning avant de supprimer l'application pour effacer aussi les
  photos ; le reste de cette copie est remplacé à la réinstallation). Pour qu'un serveur Corde l'oublie
  aussi : « Oublier l'appairage » dans « Mes serveurs » (ou la page Appareils du serveur).
- **Tableau de bord et démonstration (1.1)** : garder l'écran allumé sur le tableau de bord passe par un
  réglage de l'iPhone (`isIdleTimerDisabled`), sans autorisation, et ne dit rien à personne. « Voir une
  démonstration » calcule une course inventée **sur le téléphone** : aucun appel réseau, rien n'est
  enregistré ni gardé au prochain lancement. La page du tableau de bord retenue (Course, Pneus…) et le
  choix « Affichage du Direct » restent sur le téléphone, avec les autres réglages.
- **Tableaux de bord personnalisés (1.2)** : faits dans le Studio du PC, ils sont enregistrés **sur le PC**
  (`<données>/dashes/`) ; chaque appareil en garde une copie (20 au plus) et retient lequel il affiche.
  Un fichier **exporté** (`<nom>.cordedash.json`) ne contient que la définition du tableau de bord (nom,
  format, couleurs, pages, éléments et leurs réglages) : **ni nom d'appareil, ni adresse de serveur, ni
  chemin, ni donnée de course** ; l'auteur seulement si tu l'as saisi. Rien n'est envoyé ailleurs : le
  partage se fait en donnant le fichier à quelqu'un.
- **Images et vidéos des tableaux de bord (1.3)** : seulement des fichiers que tu choisis sur ton PC ;
  Corde ne va jamais chercher d'image sur internet. Ils sont gardés **sur le PC**
  (`<données>/dash-assets/`) et lus par tes appareils sur le PC (PC éteint : une place vide).
  - **Photos** : avant l'envoi, Corde réenregistre la photo dans l'application : **la position GPS,
    l'appareil photo, la date et les autres métadonnées (EXIF) sont retirées**, et elle est ramenée à
    2560 pixels au plus. Un **GIF** est gardé tel quel (son animation).
  - **Vidéos** : d'un **MP4 / MOV**, Corde ne garde que **les images**. Avant l'envoi, il retire **le son**
    (une vidéo de tableau de bord est toujours muette), la position, la date, l'appareil, le nom, et les
    données qu'une caméra d'action enregistre en continu (sa trace GPS). Un **WebM** est gardé tel quel,
    **son compris** : il n'est jamais joué, mais il reste dans le fichier. Ce que la vidéo montre est gardé
    tel quel.
  - **Fichier partagé** (`<nom>.cordedash`, depuis la 1.3) : la définition comme ci-dessus **plus les images
    et vidéos qu'elle utilise**, telles qu'elles sont gardées sur ton PC (photos déjà nettoyées). Quand il
    contient une vidéo, Corde te prévient : **elle est partagée telle quelle** — regarde ce qu'elle montre
    avant de l'envoyer. À l'import, les images d'un ami passent par le même nettoyage.
  - **Ne mets et ne partage que des images dont tu as le droit** (tes photos, tes dessins, un logo que tu
    peux utiliser).
  - **Fichier pour l'écran d'un volant MOZA** (`<nom>.mzdash`, depuis la 1.14, expérimental) : fabriqué
    sur ton appareil et téléchargé, rien n'est envoyé. Il contient la disposition, les couleurs et les
    textes que tu as tapés ; pas d'image, pas de nom de PC, pas de chemin, pas d'identifiant de ton
    matériel, pas de donnée de course. Corde ne parle pas au volant : c'est toi qui charges le fichier,
    avec le logiciel de ton choix.

## Application Android

L'application Android (1.0, [docs/ANDROID.md](docs/ANDROID.md)) est **la même que l'application iPhone**
(section précédente) : mêmes lectures (les deux pages du planning si tu l'actives, leurs images, les serveurs
Corde que tu as ajoutés), même stockage sur le téléphone, mêmes rappels en **notifications locales** (aucun
service de notifications push). Elle n'a **ni widgets ni compte à rebours** pour l'instant, donc aucune copie
pour eux. Ce qui diffère :

- **Aucune bibliothèque Google** : pas de Google Play services, pas de Firebase, pas d'analyse d'usage, pas
  de publicité. Le lecteur de QR code utilise ZXing (libre, tout sur le téléphone) ; la bibliothèque de Google
  qu'il pourrait utiliser (ML Kit, qui envoie des statistiques d'usage à Google) est retirée de l'application.
  Corde fonctionne sur un téléphone sans services Google.
- **Pas de sauvegarde, pas de transfert** : ce que l'application garde (tes serveurs, la **clé
  d'appairage** de ton serveur Corde, tes courses choisies, tes réglages) **ne part pas dans la sauvegarde
  Google** de ton téléphone ni dans le **transfert vers un nouveau téléphone** (`allowBackup` coupé, règles
  d'extraction qui excluent tout). Sur un nouveau téléphone, tu réinstalles Corde, rajoutes tes serveurs et
  appaires à nouveau.
- **Autorisations** : notifications (à ton premier choix de course), « Alarmes et rappels » (proposée juste
  après, pour que les rappels sonnent à l'heure exacte), appareil photo (seulement au toucher de « Scanner
  le QR code », aucune image gardée). **Pas de localisation.**
- **Installée hors du Play Store** (fichier APK publié sur GitHub) : Google ne voit pas son installation par
  le Play Store ; sur un téléphone avec les services Google, Play Protect peut proposer d'analyser
  l'application à l'installation (c'est Android qui le propose, pas Corde).
- **Écran allumé et démonstration** : comme sur iPhone (l'écran reste allumé par un drapeau de la fenêtre,
  `FLAG_KEEP_SCREEN_ON`, sans autorisation ; la démonstration est calculée sur le téléphone, sans réseau).
- **Effacer** : désinstaller l'application efface tout ce qu'elle garde (il n'y a rien hors de l'application
  sur Android). Pour qu'un serveur Corde l'oublie aussi : « Oublier l'appairage » avant, ou la page Appareils
  du serveur.

## Planning des courses en ligne (optionnel, désactivé par défaut)

La page **Courses** affiche le planning en ligne de Le Mans Ultimate. Tant que tu ne l'actives pas (bouton
de la page, sur le PC ; réglage `online_schedule` de `settings.json`), Corde ne contacte **aucun** site.
Une fois activé :

- le serveur de Corde, **sur ton PC**, lit deux pages publiques et seulement elles (liste fermée dans le
  code) : `https://racecontrol.gg/` et `https://lmu.tools/schedule` ;
- **avant de lire une page, Corde demande au site s'il l'accepte** (depuis la 1.15.1) : elle lit son
  fichier `robots.txt` — la consigne qu'un site donne aux programmes —, au plus une fois par jour, et la
  suit. Si le site ne veut pas que des programmes lisent la page, Corde ne la lit pas et te le dit ;
- une page où Corde ne reconnaît aucune course (le site a changé) n'est relue que toutes les 6 heures, ou
  quand tu touches « Actualiser » ;
- **s'inscrire à une course** : le lien « S'inscrire sur RaceControl.gg » ouvre le site dans **ton**
  navigateur. Corde ne se connecte à aucun compte et ne s'inscrit jamais à ta place ;
- **quand** : seulement quand une page Courses est ouverte (sur le PC ou le téléphone), au plus toutes les
  10 minutes pour racecontrol.gg et toutes les 60 minutes pour lmu.tools ; le bouton « Actualiser » relit au
  plus une fois par minute ;
- **ce qui part** : une simple requête `GET`, avec les en-têtes `User-Agent: Corde/<version>
  (+https://github.com/dultra123/corde)`, `Accept: text/html` et `Accept-Language: en-GB,en;q=0.8`.
  **Aucun cookie, aucun compte, aucun identifiant, aucune donnée de pilote** (ni ton nom, ni tes rangs, ni
  tes courses choisies). Comme pour toute page web, ces sites voient l'adresse IP de ta connexion et la
  version de Corde ;
- **les images** des courses, quand les pages en citent, sont chargées directement par l'appareil qui
  affiche la page (PC ou téléphone), depuis l'adresse `https://` donnée par le site, sans en-tête
  `Referer` : le serveur de ces images voit l'adresse IP de cet appareil ;
- les pages lues ne sont pas enregistrées, sauf la copie de diagnostic d'une page illisible (plus haut).

Corde n'appelle jamais l'API du jeu pour t'inscrire, ni aucun autre service : l'inscription se fait dans
le jeu. Les rappels (bandeau et son) sont produits par Corde elle-même, sur ton PC et les appareils de ton
réseau où elle est ouverte ; rien ne passe par un service de notifications. Pour couper : **Affichage et
heure → Ne plus lire le planning sur ces sites** (ou `"online_schedule": false` dans `settings.json`).

## Mises à jour de l'application de bureau (activé par défaut, désactivable)

L'application Windows peut se mettre à jour depuis **Réglages → Mises à jour**. Pour savoir s'il existe
une version plus récente, elle lit **un seul fichier public** :
`https://github.com/dultra123/corde/releases/latest/download/latest.json` (GitHub le sert depuis son
stockage de fichiers, un domaine en `*.githubusercontent.com`, vers lequel `github.com` redirige).

- **Quand** : 30 secondes après le lancement, puis toutes les 6 heures, tant que la case « Rechercher
  automatiquement » est cochée ; et chaque fois que tu cliques sur « Rechercher une mise à jour ». C'est
  l'application de bureau qui le fait (pas le serveur, ni le navigateur du téléphone).
- **Ce qui part** : une simple requête `GET`, avec les en-têtes `User-Agent: tauri-plugin-updater/<version
  du module>` et `Accept: application/json`. **Aucun cookie, aucun compte, aucun identifiant, aucune donnée
  de pilote ni de session, pas même la version de Corde installée** (la comparaison se fait sur ton PC).
  Comme pour toute page web, **GitHub voit l'adresse IP de ta connexion** et l'heure de la requête.
- **Quand tu cliques sur « Installer et redémarrer »** : l'installeur de la nouvelle version est téléchargé
  depuis la même page des versions (même chose : GitHub voit ton adresse IP), sa signature est vérifiée sur
  ton PC, puis il s'installe. Rien n'est installé sans ce clic.
- **Pour couper** : décoche **Réglages → Mises à jour → Rechercher automatiquement** (réglage
  `update_auto_check` de `%LOCALAPPDATA%\Corde\desktop.json`). Corde ne contacte alors plus GitHub, sauf
  quand tu cliques toi-même sur « Rechercher une mise à jour ».
- `desktop.json` garde aussi la dernière version annoncée par une notification (pour ne pas la répéter) et,
  le temps d'une installation, la version d'avant et la version installée.

Les politiques de GitHub s'appliquent à ces requêtes : https://docs.github.com/site-policy/privacy-policies.

## Extracteur LLM (optionnel, désactivé par défaut)

Par défaut, ton ressenti (« ça sous-vire en entrée ») est interprété **sur ton PC**, par un dictionnaire.

Si tu définis la variable d'environnement `CORDE_ANTHROPIC_API_KEY` avec **ta propre clé** d'API Anthropic
(ou lances le serveur avec `--llm anthropic` et cette clé), Corde envoie **le texte de chaque ressenti** que tu
saisis à l'API d'Anthropic (`api.anthropic.com`), avec des consignes fixes et la liste des symptômes connus,
pour l'interpréter. Rien d'autre n'est envoyé : ni télémétrie, ni sessions, ni résultats, ni noms. La clé
n'est envoyée qu'à Anthropic, et n'est jamais écrite dans le journal. Les requêtes sont facturées sur ton
compte Anthropic et soumises à ses conditions. Sans la variable, rien ne part.

## Installation

L'installeur Windows peut télécharger le moteur d'affichage WebView2 depuis Microsoft s'il manque sur le PC
(il est déjà présent sur Windows 10 et 11 à jour). En dehors de ses propres mises à jour (plus haut), Corde
ne télécharge rien.

## Tout effacer

Désinstalle Corde (Paramètres Windows → Applications → Applications installées → Corde → Désinstaller), puis
supprime le dossier `%LOCALAPPDATA%\Corde`. Voir aussi le [README](README.md#désinstaller). Si tu as un
serveur Corde : `sudo /opt/corde/uninstall.sh --purge` sur le serveur ([docs/SERVEUR.md](docs/SERVEUR.md#10-désinstaller)).

---

## English summary

Corde keeps **everything on your PC**: no online service, no account, no telemetry or usage statistics.
The **desktop app checks for updates on GitHub** (on by default, can be turned off in Settings → Updates):
30 s after start-up, then every 6 hours, and when you click "Check for updates", it downloads one public
file (`https://github.com/dultra123/corde/releases/latest/download/latest.json`) with a plain `GET`; GitHub
sees your IP address, nothing else is sent (no cookie, no identifier, not even the installed version). The
installer of a new version is downloaded only when you click "Install and restart", and its signature is
checked on your PC. The **online race schedule is off by default**: once you turn it on, the server
reads two public pages only (`https://racecontrol.gg/`, `https://lmu.tools/schedule`), when the Races page
is open and at most every 10 / 60 minutes, with a plain `GET` (User-Agent `Corde/<version>`, no cookie, no
account, no driver data), and only if each site's `robots.txt` — asked first, at most once a day — lets
programs read the page; signing up for a race is a link to the official site, opened by your own browser; race pictures are loaded by the displaying device straight from the `https://`
address the sites give, without referrer. It reads the game locally and read-only (shared memory, `GET` requests to the game's
local API on `127.0.0.1`, results files, setup files) and stores sessions, imported results, feedback and
logs, plus your picked races and the Races page settings (`races\`), in `%LOCALAPPDATA%\Corde`. Game results files contain **other drivers' names**; they never leave the
PC. Outside its data folder Corde only writes `Corde_*.svm` setup files when you ask for them, plus the
desktop app's WebView2 profile, window state and the optional "start with Windows" entry. **LAN access is
off by default**; when you turn it on, any device on the same network can see what the UI shows. The
optional LLM extractor is **off by default**: only when you set `CORDE_ANTHROPIC_API_KEY` with your own key
does Corde send the text of each feedback you type to Anthropic's API (nothing else). The Windows installer
may download Microsoft's WebView2 runtime if it is missing. To erase everything: uninstall Corde, then
delete `%LOCALAPPDATA%\Corde`. **Home server (optional, 0.7)**: if you install Corde server on your own
always-on machine (a Raspberry Pi) and pair your PC with it, the PC sends it your sessions, imported results
(with other drivers' names), feedback and plan iterations, straight over your own network or VPN in plain HTTP
(no proxy, no online service), and gets back the feedback typed on the server. Only devices paired with a code
read on the server can open it; it keeps the same data in `/var/lib/corde`, plus the paired devices (a hash of
each key, never the key). Erase it with `sudo /opt/corde/uninstall.sh --purge`. **iPhone app (0.8)**: it keeps your servers (name,
address, the pairing key of your home server, never shown), your picked races and the Races page settings
**on the phone**; if you turn the schedule on, the phone itself reads the same two public pages (same rules,
only while the app is open, site cookies cleared); it only talks to the Corde servers you added; reminders
are local notifications (no push service); the camera is used only to scan the QR code shown by Corde on
your PC. Nothing is sent anywhere else. Deleting the app erases all of it. Since 0.9 its home-screen and
lock-screen widgets and its Live Activity show the schedule and your picked races from a copy kept on the
phone (a keychain item shared with its own widgets only; never a server address or pairing key); the widgets
read nothing from the Internet, and no push service is used. Since 0.10, for the « Races in pictures »
widget, the app itself downloads the pictures of the races those two pages cite (at most 8, only with the
schedule on and the app open; the hosting server sees the phone's IP address, as when the interface shows
them) and keeps reduced copies in the same keychain group; that copy also carries the SR / DR each race
requires and whether your profile is below it (not your ratings). Keychain items outlive the app: turn the
schedule off before deleting it to erase the pictures. **Android app (1.0)**: the same as the iPhone app,
without widgets for now, and **without any Google library** (no Play services, no Firebase, no analytics; the
QR code scanner uses ZXing, Google's ML Kit is removed); what it keeps (servers, pairing key, picks,
settings) is **excluded from Google backups and device-to-device transfers**; permissions: notifications,
exact alarms (offered for on-time reminders), camera only to scan the QR code; no location. Uninstalling it
erases everything. **Phone dashboard (1.1)**: keeping the screen on (Screen Wake Lock in a browser, `isIdleTimerDisabled` on iPhone, `FLAG_KEEP_SCREEN_ON` on Android, no permission) and the in-app demo (a made-up race computed on the device) make no network request; the demo is never kept.
