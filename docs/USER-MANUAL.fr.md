<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Calendrier : guide

Calendrier montre vos journées, et trouve le temps pour ce que vous avez à faire. Tout reste sur cet ordinateur. Il n’émet aucun son : ce sont les alarmes d’[Horloge](https://github.com/beonux/beonux-clock) qui sonnent.

## Se déplacer

Calendrier s’ouvre sur la journée d’aujourd’hui. La barre du haut affiche la date choisie à côté du logo `b`. Appuyez sur la date pour ouvrir un petit mois et aller à n’importe quel jour. Appuyez sur **+** à côté de la date pour créer un événement.

Passez de **Jour** à **Semaine**, **Mois** ou **Année** dans la barre du haut. Vous pouvez aussi appuyer sur Ctrl et 1, 2, 3 ou 4. Quand vous n’écrivez pas, appuyez sur D, W, M ou Y.

Dans la vue Année, appuyez sur un mois pour l’ouvrir. Appuyez sur un jour dans la vue Semaine, Mois ou Année pour ouvrir ce jour. Page précédente et Page suivante reculent et avancent. Ctrl et T (ou T) revient à aujourd’hui.

Une journée commence à sept heures du matin. Aujourd’hui s’ouvre à l’heure qu’il est. Faites défiler vers le haut pour les heures plus tôt.

## Écrire ce que vous voulez faire

La ligne du bas accepte des phrases entières. Ctrl et L y mène.

- `déjeuner avec Ana mardi 13h` est un événement, car il a une heure.
- `2 heures pour le rapport d'ici vendredi` est une tâche. Elle a une durée, et un plan trouve le moment. `d'ici vendredi` comprend le vendredi, et `avant vendredi` s’arrête au jeudi.

Au-dessus de la ligne, vous lisez ce qui a été compris. Entrée l’enregistre.

## Laisser un plan trouver le moment

Un plan prend le premier moment libre dans vos heures de planification. Il dit où la tâche trouve sa place et pourquoi, et montre jusqu’à trois autres créneaux.

Quand quelque chose occupe le créneau d’une tâche, le plan le nomme. Sans créneau libre, il montre la durée, l’échéance et vos heures de planification.

Appuyez sur **Accepter**, ou sur **Pas maintenant**. Rien ne change avant que vous n’acceptiez.

Un plan arrive aussi de lui-même :

- Autre chose a pris le créneau d’une tâche.
- Le créneau d’une tâche se termine après son échéance.
- Le créneau d’une tâche est passé, et elle n’est pas terminée.

Quand rien ne convient, Calendrier le dit, et la tâche reste où elle est.

Seules les tâches bougent. Un événement reste où il est, tout comme ce qui est en cours.

**Heures de planification**, dans le menu du b, contient les jours et les heures qu’un plan peut utiliser. Au début, ce sont le lundi au vendredi, de 9 h à 18 h. Vous pouvez aussi y laisser vos tâches se déplacer sans qu’on vous demande.

**Annuler**, dans le même menu, annule votre dernier changement. Ensuite, il annule le dernier plan, même des jours plus tard. Une tâche venue avec le plan disparaît alors, sauf si vous l’avez modifiée depuis.

## La carte

Une carte apparaît dix minutes avant un rendez-vous, et quand une tâche commence. Elle n’émet aucun son. **Reporter de 15 min** déplace la tâche d’un quart d’heure. Échap ferme la carte. Ce qui dure des journées entières n’a pas de carte.

Après une veille, et après l’ouverture de votre session, la carte apparaît pour ce qui est encore en cours.

## Écrire un événement

Appuyez sur **+** à côté de la date, ou sur Ctrl et N (ou N). Cliquez ou appuyez sur une demi-heure libre dans un jour ou une semaine. Avec une souris, glissez sur les heures pour choisir une durée. Écrivez un titre, comme `Déjeuner demain 13h`, puis appuyez sur Terminé ou Entrée.

- **Événement | Tâche** choisit entre un événement fixe et une tâche flexible.
- **Le point de couleur** à côté du titre ouvre les huit couleurs et leur étiquette commune.
- **Une heure** peut se taper : `9`, `930`, `9:30` ou `21h15`. Les boutons avancent de quinze minutes, et les pastilles (`30 min`, `1 h`, `2 h`) règlent la durée.
- **La fin** suit le début, et l’événement garde donc sa durée.
- **Toute la journée** sert aux jours entiers, comme un voyage.
- **Plus d’options** ouvre **Répéter** (chaque jour, semaine, mois ou année, avec une date de fin facultative) et **Notes**.

## Couleurs et étiquettes

Chaque événement a l’une des huit couleurs. Un nouvel événement est indigo. Appuyez sur le point de couleur à côté du titre pour en choisir une autre.

Une couleur peut avoir une étiquette, comme `Travail`. Tapez-la dans la fenêtre des couleurs. Tous les événements de cette couleur portent alors cette étiquette, même ceux d’avant. Videz le champ pour enlever l’étiquette.

Un plan qui déplace une tâche garde sa couleur.

## Modifier ou supprimer

Appuyez sur l’événement. Pour un événement qui se répète, vous choisissez : tous, ou seulement celui-ci.

On ne vous demande jamais si vous êtes sûr. **Revenir en arrière**, ou Ctrl et Z, annule la dernière modification.

## Rechercher

Ctrl et F cherche dans les titres, les lieux, les notes et les étiquettes. Ce qui vient en premier est en haut.

## Fichiers de calendrier

Ouvrez un fichier qui se termine par `.ics`, comme une invitation reçue par e-mail. Calendrier dit combien d’événements il contient, et ne les ajoute que si vous appuyez sur Les ajouter.

**Enregistrer une copie**, dans le menu du b, écrit tous vos événements dans un tel fichier. D’autres calendriers peuvent le lire, et certains affichent ses couleurs. Ils n’affichent pas vos étiquettes.

## Touches

| Touche | Ce qu’elle fait |
| :--- | :--- |
| Ctrl+L ou Ctrl+K | Écrire ce que vous voulez faire |
| Ctrl+N | Nouvel événement |
| Ctrl+T | Aujourd’hui |
| Page précédente, Page suivante | Reculer, avancer |
| Ctrl+1, Ctrl+2, Ctrl+3, Ctrl+4 | Jour, semaine, mois, année (ou D, W, M, Y) |
| Ctrl+F ou / | Rechercher |
| Ctrl+Z | Annuler la dernière modification |
| Ctrl+O | Ouvrir un fichier de calendrier |
| Ctrl+S | Enregistrer l’événement ouvert |
| Échap | Quitter les champs ou la recherche |
| F1 | Ce guide |
| F10 | Menu |
| Ctrl+W | Fermer la fenêtre |
| Ctrl+Q | Fermer toutes les fenêtres |

## Où sont vos événements

Dans `~/.local/share/beonux-calendar/calendar.ics`. Vous seul pouvez le lire. Copiez ce fichier pour garder vos événements, et remettez-le au même endroit pour les retrouver. Une fenêtre ouverte voit le changement d’elle-même.

Vos heures de planification sont dans `~/.config/beonux-calendar/rules`.

Si le fichier est endommagé, Calendrier le garde sous le nom `calendar-damaged.ics` à côté d’un nouveau, et le signale.

Un fichier peut avoir 32 Mo et 50 000 événements. Un événement qui se répète est affiché au plus 1 000 fois.

## Dans un terminal

`beonux-calendar list 2026-12-30 2027-01-02` écrit les événements de ces jours sur une ligne de JSON, et n’ouvre aucune fenêtre. Sans le second jour, c’est un seul jour, et sans les deux, c’est aujourd’hui.

`beonux-calendar due` affiche la carte pour ce qui commence maintenant. `beonux-calendar plan` demande à systemd de le faire quand la prochaine chose commence. La fenêtre et un service à l’ouverture de session font les deux pour vous.
