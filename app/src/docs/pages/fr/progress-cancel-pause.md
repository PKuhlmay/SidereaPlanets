---
title: Progression, annulation et pause
group: Utiliser la fenêtre
order: 9
---
# Progression, annulation et pause

Align, Stack et Tout appliquer peuvent prendre du temps. Pendant que l’un d’eux s’exécute, la fenêtre montre où il en est et vous permet de l’arrêter.

## Pendant l’exécution d’une étape

| Où | Ce que vous voyez |
|---|---|
| Barre d’état, premier champ | Une barre de progression avec le pourcentage accompli. Elle est de nouveau vide une fois l’étape terminée, qu’elle ait abouti, été annulée ou échoué |
| Barre d’état, deuxième champ | Ce qui se passe, par exemple *Alignement du frame : 4* |
| Barre d’état, dernier champ | *Temps écoulé* et *Temps restant* |
| Titre de la fenêtre | L’étape et le pourcentage, par exemple `Siderea Planets · Align 40%` |
| Barre d’étapes | Aucune étape ne peut être ouverte |
| Bouton en bas du panneau d’étape | Verrouillé. Seul **Annuler** est plein |

## Annuler et Pause

**Annuler** devient orange pendant l’exécution d’une étape et l’arrête (**⌘.**, Windows et Linux **Ctrl+.**) ; la barre d’état indique alors *Annulé*. **Pause** (**⌘P**, Windows et Linux **Ctrl+P**) suspend l’étape et affiche **Reprendre** jusqu’à ce que vous cliquiez de nouveau dessus ; le temps écoulé ne compte pas pendant la pause. En dehors d’une étape, les deux boutons sont verrouillés.

## Messages

Le troisième champ de la barre d’état montre le résultat de la dernière étape, par exemple *Alignement terminé*. Un problème y est aussi affiché, sous la forme *‹Étape› a échoué : ‹raison›*, par exemple *Align a échoué : …*. Une commande dont la fonction n’est pas encore construite est grisée et indique *Pas encore disponible* dans son infobulle.

Quand une exécution se termine avec succès, l’étape suivante s’ouvre d’elle-même. Si vous annulez, l’étape reste où elle est.

## Tout appliquer et Actualiser l’aperçu

**Tout appliquer** (étape Wavelets) peut être arrêté et mis en pause comme Align et Stack. Il travaille couche par couche et vérifie entre deux couches ; **Annuler** et **Pause** prennent donc effet après la couche en cours de calcul, ce qui sur une grande image prend un instant. La barre de progression compte les couches. Un **Tout appliquer** annulé ne change rien : l’image garde le résultat de l’exécution précédente, et **Enregistrer l’image** écrit toujours celui-là, pas un résultat à moitié terminé.

**Actualiser l’aperçu** ne calcule que la Preview Area, ce qui prend une fraction de seconde ; il n’est donc pas arrêté en cours de route. **Annuler** abandonne le résultat à son arrivée, et l’image reste comme elle était.
