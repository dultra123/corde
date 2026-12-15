# Corde — fiche de présentation

> À jour pour la **version 1.16.1** (15 décembre 2026). Cette fiche rassemble, en un seul endroit, ce qu'il
> faut pour présenter Corde (site, page de présentation, annonce) : ce qu'elle fait, où elle tourne, ce qui
> est nouveau, ce qui arrive, les images et les liens. Elle ne dit que ce qui existe ; le détail et l'état
> exact de chaque partie sont dans le [README](../README.md) et dans [STATUS.md](STATUS.md).

## En une phrase

**Corde — télémétrie en direct, analyse des tours et ingénieur de course pour Le Mans Ultimate.**

Depuis la 1.7.0, Corde trouve toute seule le jeu qui tourne et lit aussi **Assetto Corsa Competizione**,
depuis la 1.8.0 le premier **Assetto Corsa**, depuis la 1.9.0 **iRacing**, depuis la 1.11.0 **Assetto Corsa
EVO**, depuis la 1.12.0 **Assetto Corsa Rally**, depuis la 1.13.0 **rFactor 2** et, depuis la 1.15.0,
**DiRT Rally 2.0**, tous en version expérimentale (Competizione et iRacing ont été essayés en jeu le
21 novembre 2026, Assetto Corsa Rally corrigé d'après le jeu le 27 ; les autres pas encore). Le Mans Ultimate reste le jeu de
référence : c'est le seul pour lequel tout est disponible et vérifié.

Version plus longue : Corde tourne à côté du jeu. Elle lit la télémétrie de Le Mans Ultimate, l'affiche en
direct (widgets ou tableau de bord de course, sur le PC comme sur le téléphone), enregistre chaque session, analyse ta
conduite et te propose des ajustements de réglage que tu affines avec ton ressenti. Tout reste chez toi : pas
de compte, pas de cloud.

Le nom vient du **point de corde** : l'endroit où la trajectoire idéale touche l'intérieur du virage.

## En bref

| | |
|---|---|
| Version actuelle | **1.16.1** (15 décembre 2026) |
| Prix | Gratuit |
| Licence | Logiciel libre, GPL-3.0-or-later ; code source public |
| Jeux | Le Mans Ultimate (complet, vérifié) ; Assetto Corsa Competizione (expérimental, depuis la 1.7.0) ; Assetto Corsa (expérimental, depuis la 1.8.0) ; iRacing (expérimental, depuis la 1.9.0) ; Assetto Corsa EVO (expérimental, depuis la 1.11.0) ; Assetto Corsa Rally (expérimental, depuis la 1.12.0) ; rFactor 2 (expérimental, depuis la 1.13.0) ; DiRT Rally 2.0 (expérimental, depuis la 1.15.0). Détection automatique. Détail : [JEUX.md](JEUX.md) |
| PC | Windows (64 bits), installeur `Corde_<version>_x64-setup.exe` |
| Téléphone | Navigateur du téléphone, application iPhone (iOS 17 ou plus récent), application Android (Android 8 ou plus récent) |
| Serveur maison (facultatif) | Corde serveur, pour Raspberry Pi 5 (Linux arm64), Linux x64, ou un NAS avec Docker (Synology : Container Manager) |
| Langues | Français et anglais |
| Auteur | dultra__ et les contributeurs |
| Site officiel | <http://corderacing.com/> |
| Dépôt | <https://github.com/dultra123/corde> |

## Ce que fait Corde

Chaque bloc ci-dessous peut devenir une section de page. Les images sont dans [`docs/images/`](images/) ;
elles viennent du simulateur intégré et de la course de démonstration (aucune donnée réelle de pilote).

### 0. Plusieurs jeux, sans rien choisir (nouveau en 1.7.0, enrichi jusqu'à la 1.11.0)

Corde ne demande pas à quel jeu tu joues : elle regarde toutes les deux secondes si un jeu qu'elle connaît
est en piste, s'y branche, et recommence à chercher quand tu le quittes. Chaque session est enregistrée
sous le nom de son jeu.

- **Le Mans Ultimate** : tout ce que décrit cette fiche, vérifié en jeu.
- **Assetto Corsa Competizione** — **expérimental** : direct, enregistrement, chronos officiels des tours,
  comparaison de tours, pneus, freins, carte ; rien à installer ni à activer dans le jeu. Essayé en jeu le
  21 novembre 2026 (une session de sept tours), corrigé d'après cet essai en 1.9.1 ; reste « expérimental ».
  Pas de temps par secteur ni de classement complet pour l'instant ; l'ingénieur de réglages,
  l'import des résultats et le planning des courses restent ceux de Le Mans Ultimate.
- **Assetto Corsa** (le premier) — **expérimental**, depuis la 1.8.0 : direct, enregistrement, chronos
  officiels, trois températures par pneu et usure ; rien à activer dans le jeu ; voitures et circuits
  ajoutés compris. Le jeu ne publie que ta voiture : pas de classement. Pas encore vérifié face au jeu.
- **iRacing** — **expérimental**, depuis la 1.9.0 : direct, enregistrement, chronos officiels, carburant,
  classement avec les autres voitures et écarts, carte du circuit (reconstruite par Corde depuis la
  1.9.1) ; rien à activer dans le jeu. Corde ne fait que lire : elle n'envoie aucune commande au jeu. Le
  jeu ne publie pas, en roulant, les températures et pressions des pneus, les températures des freins ni
  les temps par secteur. Essayé en jeu le 21 novembre 2026 (seul en piste) ; reste « expérimental ».
- **Assetto Corsa EVO** — **expérimental**, depuis la 1.11.0 : direct, enregistrement, chronos officiels,
  trois températures et la pression de chaque pneu, freins, niveaux d'antipatinage, d'ABS et de
  cartographie avec leur maximum, écarts devant et derrière, carte ; rien à activer dans le jeu. Pas de
  classement (le jeu ne donne des autres voitures que leur position), pas de temps par secteur ni d'usure
  des pneus. Pas encore vérifié face au jeu ; le jeu est en accès anticipé et son format peut changer.
- **Assetto Corsa Rally** — **expérimental**, depuis la 1.12.0 : direct, enregistrement, carte de la
  spéciale ; chaque passage d'une spéciale est compté comme un tour, avec le temps du jeu, et deux passages
  se comparent comme deux tours ; rien à activer dans le jeu. Pas de classement ni de temps
  intermédiaires. Corrigé en 1.14.1 d'après des pages relevées dans le jeu (avant, Corde ne le voyait
  pas) ; le comptage des passages reste à voir en roulant. Le jeu est en accès anticipé et son format
  peut changer.
- **rFactor 2** — **expérimental**, depuis la 1.13.0 : le même moteur que Le Mans Ultimate, lu par le même
  convertisseur : direct, enregistrement, chronos officiels et secteurs, classement et écarts, pneus,
  freins, carburant, carte. Un plugin livré avec le jeu est à activer une fois dans ses options. Le jeu
  ne publie pas le niveau des aides. Pas encore vérifié face au jeu.
- **DiRT Rally 2.0** — **expérimental**, depuis la 1.15.0 : direct, enregistrement, carte de la spéciale,
  températures des freins ; chaque passage d'une spéciale est compté comme un tour, avec le temps du jeu.
  Une ligne est à ajouter une fois dans un fichier de réglages du jeu, pour qu'il envoie ses mesures ;
  Corde les écoute sur le PC seulement et ne répond jamais. Le jeu ne donne ni le nom de la spéciale ni
  celui de la voiture (Corde affiche la longueur de l'une, le régime maximal de l'autre), ni les pneus, ni
  de classement. Pas encore vérifié face au jeu.
- **Prévus, sans date** : Automobilista 2 et Project CARS 2, RaceRoom.
  L'état de chacun est tenu à jour dans [JEUX.md](JEUX.md).

**Un profil par jeu** (nouveau en 1.10.0) : Corde retient, pour chaque jeu, la disposition des widgets (PC
et téléphone), le tableau de bord de course et l'affichage du Direct, et les remet dès qu'elle détecte ce
jeu. La première fois qu'un jeu est vu, il reçoit une disposition à son nom, sans les widgets pour lesquels
il ne publie rien (iRacing : pas de pneus ni de freins ; Assetto Corsa Competizione et EVO : pas de
classement) ;
on peut les remettre. Tout se règle dans Réglages → Profils par jeu, et se coupe d'un interrupteur.

Corde ne fait que lire ce que le jeu publie (ou écouter ce qu'il envoie) : elle n'écrit rien dans le jeu.

Image : aucune pour l'instant (l'accueil affiche « Jeu détecté — » suivi du nom du jeu).

### 1. Le tableau de bord en direct (PC)

Dix widgets : tours et écart, commandes (volant, pédales, régime), pneus (températures sur trois zones,
pressions, usure), freins, carburant et énergie, écarts, classement, carte du circuit, session et météo,
électronique. Chaque widget se déplace, s'étire, se supprime ; plusieurs dispositions peuvent être gardées.

Images : `dashboard.png` (le tableau de bord), `dashboard-edition.png` (le mode édition), `accueil.png`
(l'écran d'accueil).

### 2. Le tableau de bord de course (téléphone, tablette, PC)

Un vrai tableau de bord de course, comme l'écran d'un volant : grand rapport au centre, rampe de régime qui
clignote au moment de passer le rapport, vitesse, écart au meilleur tour, position, tours, carburant. Quatre
pages : **Course**, **Pneus & freins**, **Carburant & énergie**, **Chronos & écarts**.

- **Sur le téléphone** : plein écran, pages à faire glisser du doigt, écran qui reste allumé. Pensé pour un
  téléphone posé en paysage à côté du volant ; il marche aussi en portrait.
- **Sur le PC et la tablette** (depuis la 1.2.0) : il se choisit dans le menu des dispositions de la page
  Direct, à côté des dispositions de widgets, et s'affiche dans la page. Un clic pour y aller, un clic pour
  revenir aux widgets ; plein écran sur demande.

Images : `tableau-de-bord-telephone.png` (page Course), `tableau-de-bord-pneus.png`,
`tableau-de-bord-carburant.png`, `tableau-de-bord-chronos.png`, `tableau-de-bord-portrait.png` (page Course
en portrait), `tableau-de-bord-pc.jpg` (dans la page Direct du PC), `tableau-de-bord-menu.png` (le menu des
dispositions avec le groupe « Tableaux de bord »).

### 3. Le Studio : tes propres tableaux de bord (enrichi en 1.3.0 et 1.5.0)

Un éditeur, sur le PC, pour composer ses propres tableaux de bord de course : des pages d'éléments placés sur
une grille. Une **valeur au choix** parmi une soixantaine de données (vitesse, écart, carburant, pressions,
températures, électronique…), des jauges, du texte, l'heure, les blocs du tableau de bord Corde et les
widgets. On glisse, on redimensionne, on annule, on regarde le résultat avec une course de démonstration.

Nouveau en 1.5.0 :

- **Un onglet « Studio »** dans la barre du haut du PC, à côté d'Accueil, Direct, Sessions, Courses et
  Profil : le Studio est une section comme les autres, on y entre et on en sort par les onglets.
- **Le bouton « Format »** de l'éditeur dit le format en clair (« 852 × 393 », « Rond 480 × 480 ») et ouvre
  un panneau : des formats courants, la largeur et la hauteur, un bouton pour les inverser, la forme de la
  page. Le format se choisit aussi à la création (« Nouveau ») et se change à tout moment : les éléments
  restent en place.
- **Formats courants** : téléphone en paysage (852 × 393) ou en portrait (393 × 852), tablette 4:3
  (1024 × 768), écran 16:9 (1920 × 1080), bandeau large de volant (800 × 240), **écran rond de volant
  (480 × 480)**, écran carré (720 × 720), petit écran 5:3 (800 × 480), petit écran 3:2 (480 × 320), tout
  l'écran — ou **personnalisé** : n'importe quelle taille de 100 à 4000 pixels de côté.
- **Forme de la page** : rectangle, **coins arrondis** (rayon au choix) ou **rond** — pour le petit écran
  rond au centre de certains volants. Rien n'est dessiné hors de la forme ; autour, c'est noir. Dans
  l'éditeur, la zone qui sera cachée est hachurée.

Depuis la 1.3.0 :

- **Photos, logos et vidéos** choisis sur le PC, en élément ou en **fond de page** (vidéo en boucle, sans
  son). Avant l'envoi, Corde retire d'une photo sa position GPS et les informations de l'appareil ; d'une
  vidéo MP4, il ne garde que les images.
- **Couleur selon la valeur** : par exemple l'autonomie en rouge sous 3 tours, en orange sous 6, en vert
  sinon.
- **« Afficher quand… »** : un élément n'apparaît qu'avec le limiteur, dans les stands, sous drapeau jaune
  ou bleu, ou quand une donnée passe un seuil.
- **Nouveaux éléments** : jauge circulaire, formes, bandeau d'alerte, rampe de régime réglable.
- **Style** de chaque élément (fond, transparence, coins arrondis, contour) et police des chiffres au choix.
- **Éditeur plus confortable** : sélection de plusieurs éléments, repères d'alignement, copier / coller,
  recherche d'un élément.

À savoir :

- **Chaque appareil choisit son tableau de bord** ; le téléphone en garde une copie pour l'afficher PC éteint
  (les images, elles, restent sur le PC : PC éteint, leur place est vide).
- **Sur un petit écran branché au PC** : une fenêtre de navigateur à l'adresse `…#/dash`, en plein écran ;
  un tableau de bord 480 × 480 remplit exactement un écran 480 × 480.
- **Sur l'écran d'un volant MOZA KS Pro ou CS Pro** (expérimental, depuis la 1.14.0) : le Studio a un
  modèle et un format « Écran de volant MOZA » (780 × 248) et un bouton **Exporter pour le volant MOZA**,
  qui écrit le tableau de bord au format de ce volant. Le fichier se charge sur le volant avec le logiciel
  de son fabricant, qui reste celui qui pilote l'écran et lui envoie les données : Corde ne parle pas au
  volant. Seuls les éléments simples s'exportent (valeurs, barres, textes, rampe de régime, alertes), sans
  images ; Corde liste ce qu'elle a laissé de côté. Pas encore vu sur un volant.
  Guide : [VOLANT-MOZA.md](VOLANT-MOZA.md).
- **Un téléphone dont l'application n'est pas encore à jour** affiche un tableau de bord rond ou arrondi
  en rectangle, sans rognage.
- **Partage par fichier** : un tableau de bord s'exporte et s'importe (`.cordedash`, avec ses images et
  vidéos). Le fichier ne contient ni nom de PC, ni adresse, ni données de course.
- Le tableau de bord « Corde » reste le modèle de départ : on le duplique pour le modifier.
- Les images et vidéos viennent uniquement de fichiers choisis sur le PC : jamais d'un lien internet.
- Pas encore dans le Studio : formules, sons.

Images : `studio-onglet.png` (l'onglet Studio dans la barre du haut, et la bibliothèque), `studio-nouveau.png`
(le dialogue « Nouveau tableau de bord » : modèle de départ et format), `studio-format.png`
(le panneau « Format » ouvert : formats courants, taille, forme), `studio-rond.png` (un tableau de bord rond
dans l'éditeur, l'extérieur du cercle hachuré), `studio-edition.png` (l'éditeur : éléments à gauche, page au
centre, propriétés à droite — capture d'avant l'onglet), `studio-image.png` (un logo ajouté à une page, ses
réglages à droite), `studio-couleurs.png` (les règles de couleur selon la valeur),
`tableau-de-bord-photo.png` (un tableau de bord avec logo, image de fond, jauge circulaire et bandeau
d'alerte), `tableau-de-bord-personnalise.png` (un tableau de bord d'exemple), `studio-volant-moza.png` (le
modèle « Écran de volant MOZA » dans l'éditeur), `studio-export-moza.png` (la fenêtre qui suit l'export
pour le volant MOZA).

### 4. Sessions et tours

Chaque session est enregistrée automatiquement, avec les temps officiels du jeu. On ouvre un tour ou on en
compare deux : écart de temps le long du tour, vitesse, gaz, frein, volant, rapport, régime, accélérations.
Export CSV.

Depuis la 1.16.0, la liste des sessions est faite pour plusieurs jeux : rangée par jour, une étiquette par
jeu et un bouton par jeu pour n'en voir qu'un, les sessions sans tour mises de côté (et supprimables d'un
seul geste), une carte par session sur le téléphone.

Images : `sessions-liste.png` (la liste, par jour et par jeu), `sessions-liste-telephone.png` (la même sur
un téléphone), `session.png`, `tour-comparaison.png`.

### 5. L'ingénieur de course

Après une session d'au moins trois tours propres, l'ingénieur analyse les données : régularité, style de
pilotage, pneus, freins, équilibre de la voiture virage par virage, suspension. Il en tire des constats
chiffrés, puis propose trois orientations de réglage — **agressif**, **soft et sûr**, **pluie** — avec la
raison de chaque changement. Tu en essaies un, tu écris ton ressenti avec tes mots, et Corde propose l'étape
suivante. Elle lit tes propres fichiers de réglage et peut écrire les fichiers prêts à charger dans le
garage du jeu, sans jamais modifier ni écraser un fichier existant.

Images : `ingenieur-analyse.png`, `ingenieur-equilibre-constats.png`, `ingenieur-reglages.png`,
`ingenieur-ressenti.png`, `ingenieur-reglage-fichiers.png`.

### 6. Profil et résultats de course

Corde lit les fichiers de résultats du jeu : classements, positions, incidents, et un profil qui rassemble
toutes tes courses par circuit et par voiture.

Images : `profil.png`, `resultat-course.png`.

### 7. Courses en ligne et rappels (enrichi en 1.6.0)

Le planning en ligne de Le Mans Ultimate : courses quotidiennes, hebdomadaires, événements spéciaux,
championnats, avec circuit, durée, catégories et niveaux SR / DR requis. Tu choisis tes départs ; Corde
affiche le compte à rebours et te prévient avant le départ, sur le PC et sur le téléphone. L'inscription se
fait dans le jeu ou, depuis sa mise à jour 1.5, sur le site officiel : Corde y renvoie par un lien, elle ne
s'inscrit jamais à ta place. Le planning est désactivé par défaut ; une fois activé, Corde lit deux pages
publiques (racecontrol.gg et lmu.tools), sans compte, et seulement si ces sites l'acceptent (elle suit
leur fichier `robots.txt`). Planning non officiel.

Depuis la mise à jour 1.5 du jeu (décembre 2026), RaceControl a un nouveau site que Corde ne sait pas
encore lire : le planning affiché vient de lmu.tools, sans les photos des courses (chaque course garde un
bandeau au nom de son circuit).

Nouveau en 1.6.0 : **« Mes courses » te suivent d'un appareil à l'autre.** Le PC, le serveur Corde et
l'application du téléphone s'échangent les courses choisies et retirées : choisie sur le PC, elle est dans
l'application du téléphone à sa prochaine ouverture, à la maison comme en 5G (par le serveur Corde et le
VPN), et l'inverse. L'application du téléphone indique avec quels serveurs les courses sont partagées. Il
faut que les trois soient à jour ; les réglages de la page restent propres à chaque appareil.

Image : `courses.png`.

### 8. L'application iPhone

La même interface dans une vraie application : onglets en bas, notifications, et la page **Courses sans PC**
(le téléphone lit lui-même le planning et sonne les rappels, application fermée). **Widgets** pour l'écran
d'accueil et l'écran verrouillé (prochaines courses, mes courses, « Courses en images »), **compte à rebours
dans la Dynamic Island**, tableau de bord de course, et **« Voir une démonstration »** pour l'essayer sans PC.

Distribution : en test par **TestFlight, sur invitation**. Elle n'est **pas sur l'App Store**.

Images : `iphone.png` (aperçu du mode application), `widgets-iphone.jpg` (planche d'essai des widgets et de
la Dynamic Island), `widget-courses-en-images.jpg` (planche d'essai du widget « Courses en images » ; les
photos y sont des dessins d'exemple).

### 9. L'application Android

La même application pour Android 8 ou plus récent, **sans aucune bibliothèque Google** : courses sans PC,
rappels en notifications à l'heure exacte, tableau de bord de course, démonstration sans PC. Pas encore de
widgets ni de compte à rebours.

Distribution : par un fichier APK à installer à la main, joint aux versions sur GitHub. **Au 14 novembre
2026, ce fichier n'est pas encore publié**, et l'application n'a été essayée que sur un émulateur. Elle
n'est **pas sur le Play Store**.

### 10. Dans OBS, pour les streamers

Chaque widget, ou une disposition entière, s'affiche sur fond transparent par-dessus le jeu dans une source
« Navigateur » d'OBS. Une page de Corde donne l'adresse à copier, la taille conseillée et un aperçu.

Images : `obs-overlay.png`, `obs-page.png`.

### 11. Corde serveur (Raspberry Pi ou NAS), facultatif

Un petit serveur chez soi, toujours allumé, qui garde les sessions, l'ingénieur, le profil et les courses, et
les montre au téléphone PC éteint. Seuls les appareils appairés (code à 8 chiffres) y accèdent ; il ne
s'ouvre jamais sur Internet (de l'extérieur, on passe par son propre VPN).

Deux façons de l'installer : sur un **Raspberry Pi** (ou une machine Linux), ou, depuis la 1.4.0, sur un
**NAS Synology** déjà allumé à la maison (application Container Manager), à la souris, sans taper de
commande. La même image marche sur tout NAS ou machine avec Docker. Depuis la 1.12.0, le NAS va chercher
Corde serveur tout seul : rien à télécharger ni à importer, et une mise à jour se fait en deux clics (arrêter
le projet, puis le créer à nouveau).

Image : `serveur.png`.

### Mises à jour

Depuis l'application Windows : Réglages → Mises à jour → Rechercher une mise à jour, puis Installer et
redémarrer. Chaque version est signée et vérifiée avant l'installation ; rien ne s'installe sans un clic.

## Où ça tourne

| Appareil | Comment | État |
|---|---|---|
| PC Windows | Installeur depuis la page des versions | Utilisé avec le jeu |
| Téléphone ou tablette, navigateur | Même Wi-Fi que le PC, QR code à scanner | Fait |
| iPhone | Application, par TestFlight sur invitation | En test |
| Android | Application, fichier APK | Fichier pas encore publié |
| Raspberry Pi 5 / Linux | Corde serveur, archive `corde-server-<version>-linux-arm64.tar.gz` | Pas encore essayé sur un vrai Pi |
| NAS Synology (processeur Intel ou AMD) / Docker | Corde serveur, image `ghcr.io/dultra123/corde-server` (ou le fichier `corde-server-<version>-docker-x64.tar.gz`) | Installé sur un vrai NAS (DS220+, DSM 7.4.1) : démarrage, appairage et envoi des sessions du PC vérifiés (1.4.1) |

## Nouveautés

- **1.16.1 (15 décembre 2026)** — courses en ligne : le planning de lmu.tools est lu d'après sa page
  d'aujourd'hui (quotidiennes, hebdomadaires, événements spéciaux), une semaine terminée est annoncée
  comme telle, et une page dont les horaires ne sont pas compris est signalée au lieu de laisser une
  liste vide. Le nouveau site de RaceControl n'est pas encore lu.
- **1.16.0 (9 décembre 2026)** — plus clair avec plusieurs jeux : la liste des sessions est rangée par
  jour et par jeu, les sessions sans tour sont mises de côté, le nom du jeu détecté s'affiche en haut ;
  sur le téléphone, une carte par session. Première étape d'une étude d'ergonomie
  ([ERGONOMIE.md](ERGONOMIE.md)).
- **1.15.1 (8 décembre 2026)** — Courses : un lien pour s'inscrire sur le site officiel (possible depuis
  la mise à jour 1.5 du jeu) ; Corde suit désormais la consigne que chaque site donne aux programmes avant
  de lire sa page ; mises à jour de sécurité de bibliothèques.
- **1.15.0 (8 décembre 2026)** — un huitième jeu, en version expérimentale : DiRT Rally 2.0 (direct,
  enregistrement, chaque passage d'une spéciale compté comme un tour). Une ligne à ajouter une fois dans
  un fichier de réglages du jeu ; Corde écoute sur le PC seulement.
- **1.14.1 (27 novembre 2026)** — correction : Assetto Corsa Rally n'était pas détecté (le jeu ne remplit
  pas tout ce que ses pages prévoient). Corde lit maintenant ce que le jeu écrit vraiment.
- **1.14.0 (26 novembre 2026)** — le Studio exporte un tableau de bord pour l'écran d'un volant MOZA
  KS Pro ou CS Pro (expérimental) : un modèle et un format prêts, un fichier à charger sur le volant avec
  le logiciel de son fabricant. Corde ne parle pas au volant.
- **1.13.0 (22 novembre 2026)** — un septième jeu, en version expérimentale : rFactor 2 (le moteur de Le
  Mans Ultimate : chronos officiels, secteurs, classement, pneus, freins, carte), après activation d'un
  plugin livré avec le jeu.
- **1.12.0 (22 novembre 2026)** — Corde serveur sur un NAS se met à jour en deux clics (arrêter le projet,
  puis le créer à nouveau) : le NAS va chercher la nouvelle version tout seul, sans fichier à télécharger ni
  à importer. Un sixième jeu, en version expérimentale : Assetto Corsa Rally (chaque passage d'une spéciale
  compte comme un tour, avec le temps du jeu). La répartition de freinage s'affiche « — » quand le jeu ne
  la donne pas.
- **1.11.0 (21 novembre 2026)** — un cinquième jeu, en version expérimentale : Assetto Corsa EVO (direct,
  enregistrement, chronos officiels, pneus, freins, niveaux des aides, carte).
- **1.10.0 (21 novembre 2026)** — un profil par jeu : Corde retient pour chaque jeu la disposition des
  widgets, le tableau de bord de course et l'affichage du Direct, et les remet dès qu'elle détecte ce jeu ;
  chaque jeu reçoit une disposition de départ sans ce qu'il ne publie pas.
- **1.9.1 (21 novembre 2026)** — après un premier essai en jeu d'Assetto Corsa Competizione et d'iRacing :
  carte du circuit pour iRacing, sens des mesures recalés, noms de circuit et de voiture.
- **1.9.0 (17 novembre 2026)** — un quatrième jeu, en version expérimentale : iRacing (direct,
  enregistrement, chronos officiels, classement et écarts).
- **1.8.1 (17 novembre 2026)** — revue de sécurité de tout le code : rien de grave trouvé, plusieurs
  verrous ajoutés (un site web ne peut plus afficher Corde dans un cadre caché ni la page d'un autre
  logiciel du PC agir sur Corde ; connexions limitées ; Corde serveur durci). Rien ne change à l'usage.
- **1.8.0 (17 novembre 2026)** — un troisième jeu, en version expérimentale : le premier Assetto Corsa.
- **1.7.0 (17 novembre 2026)** — Corde trouve toute seule le jeu qui tourne ; premier nouveau jeu, en
  version expérimentale : Assetto Corsa Competizione (direct, enregistrement, chronos des tours).
- **1.6.0 (16 novembre 2026)** — « Mes courses » partagées entre le PC, le serveur Corde et l'application
  du téléphone, à la maison comme en 5G : une course choisie ou retirée sur l'un l'est sur les autres.
- **1.5.0 (16 novembre 2026)** — le Studio a son onglet dans la barre du haut ; un tableau de bord prend le
  format qu'on veut (formats prêts, taille libre) et la forme qu'on veut : rectangle, coins arrondis ou
  rond, pour le petit écran rond d'un volant.
- **1.4.3 (16 novembre 2026)** — nouveau logo (un compte-tours : le « C » ambre et son aiguille blanche) ;
  sur un NAS, la page d'appairage du serveur indique la bonne commande.
- **1.4.2 (15 novembre 2026)** — l'application du téléphone accepte l'adresse que donne un VPN maillé
  (`100.x.y.z`) pour ouvrir Corde serveur depuis l'extérieur ; sur un NAS, le serveur indique la bonne
  commande d'appairage.
- **1.4.1 (15 novembre 2026)** — correction : Corde sur le PC ne se fige plus au premier envoi vers Corde
  serveur ; guide Synology relu sur un vrai NAS.
- **1.4.0 (15 novembre 2026)** — Corde serveur s'installe sur un NAS Synology (ou toute machine avec
  Docker) ; premier appairage sans terminal.
- **1.3.0 (15 novembre 2026)** — Studio : photos, logos et vidéos, couleurs selon la valeur, « Afficher
  quand… », jauge circulaire, formes, bandeau d'alerte, style des éléments, sélection multiple et
  copier / coller ; le partage emporte les images (`.cordedash`).
- **1.2.1 (15 novembre 2026)** — changer de page du tableau de bord à la souris (flèches, glisser) ; une
  couleur changée dans le Studio s'applique tout de suite.
- **1.2.0 (15 novembre 2026)** — le tableau de bord de course se choisit aussi sur le PC, dans le menu des
  dispositions ; le Studio, pour composer ses propres tableaux de bord et les partager par fichier.
- **1.1.0 (14 novembre 2026)** — tableau de bord de course pour le téléphone (quatre pages, écran allumé),
  utilisable aussi sur tablette et second écran ; « Voir une démonstration » dans les applications.
- **1.0.0 (14 novembre 2026)** — première version officielle ; application Android (première version).
- **Avant** — widgets iPhone, Dynamic Island et « Courses en images » ; application iPhone ; Corde serveur ;
  widgets dans OBS ; mises à jour depuis l'application ; courses en ligne ; ingénieur de course.

Le détail de chaque version est dans le [journal des versions](../CHANGELOG.md).

## Ce qui arrive (pas encore disponible)

À présenter comme « à venir », sans date :

- Dans le Studio : formules, sons.
- Widgets sur Android.
- Publication sur l'App Store et le Play Store : pas décidée.
- Signature de l'installeur Windows (aujourd'hui, Windows affiche un avertissement à l'installation).
- D'autres simulateurs (Automobilista 2, Project CARS 2, RaceRoom…), et la suite pour les jeux
  expérimentaux (rFactor 2, Assetto Corsa Competizione, Assetto Corsa, Assetto Corsa EVO, Assetto Corsa
  Rally, iRacing, DiRT Rally 2.0) :
  vérification en jeu, temps par secteur, classement complet.

## Engagements

- **Tout reste chez toi** : pas de compte, pas de cloud, pas de télémétrie d'usage, pas de publicité.
- Corde ne contacte Internet que pour ce que tu actives (planning des courses, extracteur LLM optionnel) et
  pour chercher une mise à jour (désactivable).
- L'accès depuis le téléphone est fermé par défaut ; le port de Corde ne s'ouvre jamais sur Internet.
- Le code est relu pour la sécurité : dernière revue complète en novembre 2026 (version 1.8.1), compte
  rendu public dans [SECURITY-MODEL.md](SECURITY-MODEL.md), §10.
- Corde n'écrit dans le dossier du jeu que sur demande explicite, et n'écrase jamais un fichier.
- Code source public, sous licence libre.

Détails : [PRIVACY.md](../PRIVACY.md), [SECURITY-MODEL.md](SECURITY-MODEL.md).

## Liens utiles

- Site officiel : <http://corderacing.com/>
- Télécharger la dernière version : <https://github.com/dultra123/corde/releases/latest>
- Toutes les versions : <https://github.com/dultra123/corde/releases>
- Version et lien de l'installeur lisibles par un programme :
  <https://github.com/dultra123/corde/releases/latest/download/latest.json>
- Guide d'installation et d'utilisation : [TESTING-ON-PC.md](TESTING-ON-PC.md)
- Application iPhone : [IOS.md](IOS.md) · application Android : [ANDROID.md](ANDROID.md)
- Corde serveur : [SERVEUR.md](SERVEUR.md) · sur un NAS Synology : [SYNOLOGY.md](SYNOLOGY.md) · accès depuis l'extérieur : [ACCES-EXTERIEUR.md](ACCES-EXTERIEUR.md)
- Signaler une faille, en privé : onglet *Security* du dépôt → *Report a vulnerability*
- Une image du dépôt par son adresse directe :
  `https://raw.githubusercontent.com/dultra123/corde/main/docs/images/<fichier>`
- Icône : `apps/desktop/assets/corde-icon.svg` et `corde-icon-1024.png` ; pour les petites tailles (moins de
  64 px), `apps/desktop/assets/corde-mark.svg`. Le logo est un **compte-tours** : un anneau gris qui devient
  ambre dans la zone rouge, un « C » ambre au centre et une aiguille blanche. Toujours sur fond sombre, jamais
  redessiné, recoloré ni tourné.

## Mentions à garder

- Corde n'est pas affiliée à Studio 397 ni à Motorsport Games. « Le Mans Ultimate » est une marque de ses
  ayants droit.
- Licence : GPL-3.0-or-later. Copyright (C) 2026 dultra__ et les contributeurs.
- Polices Barlow et Barlow Semi Condensed : SIL Open Font License 1.1.
- Le planning des courses est non officiel.

## À ne pas écrire

Pour rester exact :

- pas « disponible sur l'App Store » ni « sur le Play Store » (ce n'est pas le cas) ;
- pas « application officielle » de Le Mans Ultimate ;
- pas « installeur signé » ni « sans avertissement Windows » ;
- pas « Corde pilote l'écran du volant » ni « compatible MOZA » : Corde **exporte un fichier** pour
  l'écran d'un volant MOZA KS Pro ou CS Pro, expérimental, pas encore vu sur un volant ;
- pas « compatible » ni « vérifié » pour rFactor 2, Assetto Corsa Competizione, Assetto Corsa, Assetto
  Corsa EVO, Assetto Corsa Rally, iRacing et DiRT Rally 2.0 : toujours « expérimental » (Competizione et
  iRacing : « essayés en jeu » ; Assetto Corsa Rally : « corrigé d'après le jeu, comptage des passages à
  voir » ; les autres : « pas encore vérifié face au jeu ») ; et aucun jeu de la liste « prévus » comme
  disponible ;
- pas de promesse de date pour ce qui est « à venir » ;
- l'auteur est présenté sous son pseudonyme, **dultra__**.
