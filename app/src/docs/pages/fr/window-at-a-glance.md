---
title: La fenêtre en un coup d’œil
group: Premiers pas
order: 3
---
# La fenêtre en un coup d’œil

La fenêtre vous guide dans le travail en sept étapes ; l’emplacement d’un réglage est décidé par l’étape à laquelle il appartient. Si un terme est nouveau pour vous, cherchez-le dans le [Glossaire](glossary). De haut en bas :

| Élément | Ce qu’il fait |
|---|---|
| Barre d’outils | **Sélectionner un enregistrement…** ouvre un enregistrement. Les menus Enregistrements récents et Réglages (pas sur Mac, voir [Menus et réglages](menus-and-settings)) se trouvent à côté, suivis de **Ouvrir un projet…** et **Enregistrer le projet…** pour les fichiers de projet. **Annuler** et **Pause** sont au milieu ; **Aide**, **À propos** et, sous Windows et Linux, le nombre de cœurs de processeur à utiliser (threads pour les calculs, tous les cœurs par défaut) à droite ; sur Mac, ce champ se trouve dans la fenêtre Réglages |
| Barre des étapes | Les sept étapes **Ouvrir · Alignpoints · Align · Meilleurs frames · Stack · Wavelets · Enregistrer**. À droite : nom du fichier, taille, nombre de frames et codec |
| Panneau d’étape (à gauche) | Ne montre que l’étape où vous êtes : ce qu’elle fait, ses réglages et, en bas, l’unique bouton qui la lance |
| Zone d’image | L’image. **Afficher ▾** en haut à droite contient les cases à cocher qui activent et désactivent des éléments sur l’image ; dans l’étape Wavelets, **Ajuster ›** se trouve à côté |
| Panneau Ajustements (à droite) | Étape Wavelets uniquement : les boutons Ajustements, Contraste/Luminosité et Mémoriser, Restaurer, Différence |
| Barre des frames | Alignpoints, Align et Meilleurs frames uniquement : état, **Aller au frame**, **Lecture** avec sa durée et un curseur sur tous les frames |
| Barre d’état | À gauche, la charge CPU de l’app en part de tous les cœurs (**CPU (12)** signifie 12 cœurs) et la mémoire qu’elle occupe, que vous pouvez masquer dans Réglages ; puis la progression, l’action en cours, le résultat, la position sous le pointeur et le temps ; à droite, la version, le build et la date de sa création, par exemple `0.1.0 · a4e826b · 2026-11-13 13:38` |

> La fenêtre se construit étape par étape. Les parties qui ne fonctionnent pas encore sont grisées et marquées **Pas encore disponible** ; survolez-les pour voir la note.

## Les sept étapes

| Étape | Ce qu’elle fait | Bouton en bas | Décrite sur |
|---|---|---|---|
| 1 Ouvrir | Choisir un enregistrement | **Sélectionner un enregistrement** | [Sélectionner un enregistrement](select-a-recording) |
| 2 Alignpoints | Marquer les détails sur lesquels les frames sont alignés | **Placer les Alignpoints** | [Alignpoints, Align et Meilleurs frames](steps-alignpoints-align-limit) |
| 3 Align | Aligner chaque frame et évaluer sa netteté | **Align** | [Alignpoints, Align et Meilleurs frames](steps-alignpoints-align-limit) |
| 4 Meilleurs frames | Garder les frames les plus nets | **Garder les meilleurs frames** | [Alignpoints, Align et Meilleurs frames](steps-alignpoints-align-limit) |
| 5 Stack | Additionner les frames gardés en une seule image | **Stack** | [L’étape Stack](step-stack) |
| 6 Wavelets | Accentuer le stack | **Tout appliquer** (et **Actualiser l’aperçu**) | [Wavelets et Enregistrer](step-wavelets-save) |
| 7 Enregistrer | Écrire l’image terminée dans un fichier | **Enregistrer l’image** | [Wavelets et Enregistrer](step-wavelets-save) |

## Avant d’ouvrir un enregistrement

Seule l’étape **Ouvrir** est disponible. Les autres étapes sont grisées, et la zone d’image vous demande de sélectionner un enregistrement ou de déposer une vidéo ou des images dessus. Survolez une étape grisée pour voir ce qu’il faut faire d’abord, par exemple *Lancez d’abord Align*.

## Ce que montre un panneau d’étape

De haut en bas :

1. Une ligne en vert avec le résultat de l’étape précédente, par exemple *Alignpoints · 82 points* ou *Align · Évalués : 10 frames*. Elle s’affiche quand vous êtes sur la prochaine étape à faire.
2. L’en-tête : *Étape 3 sur 7*, le nom de l’étape et une phrase sur ce qu’elle fait.
3. Les réglages dont vous avez le plus besoin.
4. **Avancé** : une ligne qui déplie les autres réglages de l’étape. Rien ne manque, les réglages rarement utilisés sont seulement rangés. La fenêtre se souvient pour chaque étape si Avancé est ouvert, même après un redémarrage.
5. En bas, le bouton qui lance l’étape, et en dessous *Ensuite :* et l’étape suivante.

Survolez un bouton ou un réglage pour voir une courte explication. Les réglages qui ne font encore rien sont grisés et marqués **Pas encore disponible**, vous ne pouvez donc pas les régler par erreur.

## L’étape suivante s’ouvre d’elle-même

En dehors d’un calcul, exactement un bouton dans toute la fenêtre est rempli d’orange : le bouton en bas du panneau d’étape. Quand une étape a tourné, l’étape suivante s’ouvre d’elle-même et son bouton est celui qui est rempli. Après **Sélectionner un enregistrement**, c’est Alignpoints ; après **Tout appliquer**, c’est Enregistrer. Pendant un calcul, le bouton est verrouillé et seul **Annuler** est rempli.

Après **Enregistrer l’image**, l’étape Enregistrer reste ouverte et montre le résultat ; au lieu de *Ensuite :*, elle propose de nouveau **Enregistrer l’image** et **Sélectionner un autre enregistrement…**.

## La barre des étapes

| Aspect d’une étape | Signification |
|---|---|
| Fond orange | L’étape que vous regardez |
| Coche verte | Terminée. Cliquez pour la revoir ; survolez pour voir son résultat |
| Numéro | Possible, pas encore faite. Cliquez pour l’ouvrir |
| Gris | Pas encore possible. L’infobulle dit quelle étape manque |

Pendant un calcul, aucune étape ne peut être cliquée. **Alt+1** à **Alt+7** (sur Mac **⌥⌘1** à **⌥⌘7**, aussi dans le menu **Exécuter ▸ Aller à l’étape**) ouvrent les étapes au clavier, comme un clic dessus ; une étape grise ne s’ouvre pas. Tous les raccourcis sont listés dans [Menus et réglages](menus-and-settings).

## Revenir à une étape

Cliquez sur une étape avec une coche pour revoir son résultat et ses réglages. Le panneau propose alors **‹Action› à nouveau**, par exemple **Relancer Align**, et un bouton rempli **Continuer :** qui vous mène à la prochaine étape encore ouverte. Quand des étapes suivantes seraient écartées, le panneau dit *Une nouvelle exécution écarte les résultats des étapes suivantes.*

**Placer les Alignpoints**, **Align** et **Garder les meilleurs frames** peuvent être relancés à tout moment une fois exécutés, même après Stack et Wavelets. Une nouvelle exécution écarte ce qui a été construit sur la précédente, et la barre des étapes revient à la prochaine étape à faire. Voir [Aligner vos frames](align-your-frames).

Wavelets compte comme terminée tant que le résultat de **Tout appliquer** correspond aux réglages actuels. Si vous modifiez ensuite une couche ou un autre réglage de l’étape, elle perd sa coche, et Enregistrer aussi.

## Aide

**Aide** dans la barre d’outils ouvre cette documentation dans une fenêtre à part, devant la fenêtre principale. Votre travail reste où il est : vous pouvez donc garder l’aide ouverte à côté. Appuyez sur Échap dans la fenêtre d’aide, ou fermez-la, quand vous avez fini. Le raccourci est **F1** (Mac : **⇧⌘H**, aussi dans la barre des menus sous **Aide ▸ Aide de Siderea Planets**) ; voir [Menus et réglages](menus-and-settings).

## Titre de la fenêtre

Le titre montre le nom du fichier. Pendant qu’une étape tourne, il montre l’étape et le pourcentage accompli, par exemple `Siderea Planets · Align 40%`, pour que vous puissiez la suivre dans la barre des tâches.

## Clair et sombre

La fenêtre est sombre par défaut, pour ne pas teinter votre jugement des couleurs d’une image. Choisissez **Réglages ▸ Thème ▸ Clair** pour le thème clair. La zone autour de l’image reste sombre dans les deux thèmes. Le choix est mémorisé. Sur Mac, la fenêtre suit à la place l’apparence de macOS (Réglages Système ▸ Apparence), et il n’y a pas d’entrée *Thème*.

Plus sur les éléments : [La zone d’image](image-area), [Menus et réglages](menus-and-settings), [Progression, annulation et pause](progress-cancel-pause).
