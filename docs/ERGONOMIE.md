# Étude d'ergonomie de Corde — décembre 2026

> Demande du propriétaire, 9 décembre 2026 : « le tableau de mes dernières courses est devenu fouillis
> maintenant qu'on a mis tous les autres jeux, il faut que ce soit plus clair ; je n'ai plus aucune image
> dans le calendrier des courses ; fais une étude sur l'ergonomie pour que Corde soit plus intuitive. »
>
> Ce document dit ce qui a été regardé, ce qui gêne, ce qui est corrigé dans la **1.16.0** et ce qui vient
> ensuite, dans l'ordre. Il est tenu à jour à chaque version qui touche à l'ergonomie.

## Comment l'étude a été faite

- **Toutes les pages**, sur un écran de PC (1920 × 1080) et à la largeur d'un téléphone (390 points) :
  Accueil, Direct, Sessions, Courses, Profil, Studio, Réglages.
- **Avec une vraie liste** : celle d'une installation utilisée trois semaines avec six jeux — 73
  enregistrements, dont **35 sans un seul tour** (jeu ouvert puis fermé, sortie des stands sans boucler)
  et 13 sessions fantômes sans nom laissées par un jeu de rallye. Une liste de démonstration propre ne
  montre pas ces défauts.
- **Cinq questions par page** : qu'est-ce que je regarde en premier ? De quel jeu s'agit-il ? Qu'est-ce
  qui est du bruit ? Est-ce que le même mot veut dire la même chose partout ? Est-ce lisible sur le
  téléphone sans faire défiler de côté ?

## Ce qui gêne, du plus gênant au moins gênant

| n° | Où | Constat | État |
|---|---|---|---|
| 1 | Sessions | Une seule longue liste, dix colonnes, tous les jeux mélangés ; le jeu n'apparaît qu'en gris après le nom du circuit | **corrigé en 1.16.0** |
| 2 | Sessions | La moitié des lignes sont des sessions sans tour : elles noient celles qu'on cherche | **corrigé en 1.16.0** (mises de côté, une case pour les revoir, un lien pour les supprimer d'un coup) |
| 3 | Assetto Corsa Rally | Une session vide « sans nom » enregistrée après chaque spéciale | **corrigé en 1.16.0** (à la source) |
| 4 | Sessions, téléphone | Le tableau dépasse de l'écran : on ne voit que la date et le circuit | **corrigé en 1.16.0** (une carte par session) |
| 5 | Partout | « Jeu détecté » ne dit pas **lequel**, alors que Corde en lit huit | **corrigé en 1.16.0** (nom du jeu dans la barre du haut et sur l'accueil) |
| 6 | Accueil | « Ta dernière session » montrait le dernier enregistrement, même vide | **corrigé en 1.16.0** (la dernière session roulée, avec son jeu) |
| 7 | Courses | « Inscrit » voulait dire « Corde me rappellera le départ », alors qu'on peut maintenant s'inscrire pour de bon sur le site du jeu | **corrigé en 1.16.0** (« Rappel ») |
| 8 | Courses | Plus de photos : elles venaient de l'ancienne page de RaceControl, que Corde ne lit plus | à faire — voir « Les images du calendrier » |
| 9 | Sessions, filtre | Un même circuit porte un nom différent selon le jeu (« Circuit de Spa-Francorchamps », « Circuit De Spa Francorchamps — GP », « Spa ») | à faire |
| 10 | Sessions | Relancer une séance crée une nouvelle ligne : quatre lignes pour une soirée sur le même circuit | à faire (regrouper les relances d'un même jeu, circuit et voiture) |
| 11 | Téléphone | Six onglets en haut, en icônes seules : il faut les essayer pour savoir | à faire (libellés, barre en bas) |
| 12 | Vocabulaire | « dashboard », « tableau de bord », « Direct », « disposition », « widgets » : plusieurs mots pour deux choses | à faire (un mot par chose, partout) |
| 13 | Accueil | Rien ne dit ce qu'on a fait par jeu ; « Tes dernières courses » ne concerne que Le Mans Ultimate sans le dire | à faire |
| 14 | Réglages | Une seule longue fenêtre | à revoir après les points ci-dessus |

## Ce qui change en 1.16.0

### La liste des sessions

![La liste des sessions, par jour et par jeu](images/sessions-liste.png)

- **Par jour** : « Aujourd'hui », « Hier », puis la date ; chaque jour dit combien de sessions et de
  tours. Dans la ligne, l'heure suffit.
- **Le jeu en clair** : une étiquette de couleur par jeu sur chaque ligne, et une rangée de boutons
  « Tous · LMU · AC EVO · AC Rally… » avec le nombre de sessions. Un clic, et il ne reste que ce jeu.
  Avec un seul jeu, rien de tout cela n'apparaît : la page reste simple.
- **Les sessions sans tour sont mises de côté.** Le sous-titre dit combien ; la case « Afficher aussi
  les sessions sans tour » les ramène (le choix est retenu sur l'appareil). La session en cours
  d'enregistrement reste toujours visible.
- **Moins de colonnes** : heure, jeu, circuit, type, voiture, tours, meilleur tour, durée. La météo et la
  taille restent dans la page de la session.
- **« Supprimer les N sessions sans tour… »**, en bas : un seul geste pour le ménage, après
  confirmation. Rien n'est supprimé sans ce clic, et aucune session qui a un tour n'est touchée.
- **Sur le téléphone**, une carte par session : heure, jeu, type, circuit, voiture, tours, meilleur tour,
  durée — sans défilement de côté.

![La même liste sur un téléphone](images/sessions-liste-telephone.png)

### Ailleurs

- **Le nom du jeu** remplace « Jeu détecté » dans la barre du haut (« Le Mans Ultimate » ; « LMU » sur un
  téléphone) et dans la suite de voyants de l'accueil.
- **« Ta dernière session »**, sur l'accueil, est la dernière session **roulée** — pas un jeu ouvert puis
  refermé —, avec l'étiquette de son jeu.
- **Courses** : ce que Corde fait quand tu touches un horaire s'appelle maintenant un **rappel**.
  « S'inscrire » est réservé à la vraie inscription, sur le site du jeu.
- **Assetto Corsa Rally** : plus de session vide sans nom après chaque spéciale.

## Les images du calendrier

Les photos des courses venaient d'un seul endroit : l'ancienne page d'accueil de RaceControl, qui les
citait à côté de chaque course quotidienne. Ce site a été refait le 8 décembre 2026 ; Corde ne lit plus
cette page (elle suit désormais la consigne que le site donne aux programmes), et l'autre source du
planning ne donne aucune image. D'où les bandeaux dessinés, sans photo.

Corde ne peut pas livrer de photos de circuits : elles appartiennent à d'autres. Ce qui est prévu, par
ordre de préférence :

1. **Si le nouveau site accepte d'être lu** et montre encore ses images : adapter le lecteur. Cela se
   saura en lisant, sur le PC du propriétaire, ce que Corde 1.15.1 ou plus récente reçoit du site.
2. **Sinon, dessiner le circuit** : le tracé vu d'en haut, tiré de tes propres tours enregistrés. Une
   course sur un circuit où tu as déjà roulé aurait son dessin ; les autres gardent le bandeau.

## Les règles retenues pour la suite

1. **Dire le jeu.** Dès que plusieurs jeux sont en cause, chaque ligne, chaque carte, chaque titre dit
   lequel.
2. **Ce qui a été roulé d'abord.** Le bruit (sessions vides, essais ratés) est rangé, jamais effacé sans
   qu'on le demande.
3. **Un mot par chose.** Un rappel n'est pas une inscription ; un tableau de bord n'est pas un
   « dashboard » à un endroit et une « disposition » à un autre.
4. **Le téléphone n'est pas un petit PC.** Pas de tableau qui dépasse : des cartes.
5. **Simple quand c'est simple.** Ce qui ne sert qu'avec plusieurs jeux n'apparaît qu'avec plusieurs
   jeux.

## La suite, dans l'ordre

1. Les images du calendrier (ci-dessus).
2. Regrouper les relances d'une même séance, et reconnaître un même circuit sous ses différents noms.
3. Le téléphone : onglets avec leur nom.
4. Le vocabulaire, d'un bout à l'autre de l'application.
5. L'accueil : ce qu'on a fait, par jeu.
6. Les réglages.
