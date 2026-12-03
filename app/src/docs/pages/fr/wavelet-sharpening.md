---
title: Accentuation par Wavelets
group: Traitement
order: 40
---
# Accentuation par Wavelets

L’étape Wavelets fait ressortir les détails fins de l’image empilée. Elle découpe l’image en six couches, des structures les plus fines (couche 1) aux plus grossières (couche 6), et vous laisse renforcer ou affaiblir chaque couche séparément. C’est l’étape qui transforme un stack flou en une planète nette. Un terme vous est inconnu ? Consultez le [Glossaire](glossary).

> Nouveau dans l’étape Wavelets ? [Les Wavelets en pratique](wavelets-in-practice) la parcourt avec des valeurs d’exemple.

> Elle demande une image empilée : elle fonctionne dès que l’étape Stack a tourné. Les boutons de l’étape sont décrits sur [Wavelets et Enregistrer](step-wavelets-save).

## Les six couches

Chaque couche a un curseur de -5,0 à 100,0. La valeur du curseur est un facteur pour cette couche :

| Curseur | Effet |
|---|---|
| 1,0 | La couche reste telle quelle. C’est la valeur de départ : une image toute neuve n’est donc pas modifiée |
| Au-dessus de 1,0 | Le détail de la couche devient plus fort, l’image paraît plus nette |
| Entre 0 et 1,0 | Le détail devient plus faible |
| 0 | La couche est supprimée |
| En dessous de 0 | La couche est inversée. Rarement utile |

Commencez par les couches 1 à 3 et augmentez-les un peu à la fois. Trop sur la couche 1 fait croître le bruit de l’image avec le détail.

Avec le filtre gaussien (par défaut), la couche 1 contient les structures les plus fines et le bruit le plus fin. Chacune des couches 2 à 6 contient les structures de sa propre taille et ne porte que peu du bruit de pixel le plus fin (à partir de la couche 3, presque aucun). Vous pouvez donc augmenter les couches 2 et 3 pour les structures moyennes, comme les bandes nuageuses, sans beaucoup de bruit en plus.

## Ce que vous pouvez régler

Les couches se trouvent en haut de l’étape. Le groupe *Réglages Wavelets* avec **Espacement des couches**, **Filtre Wavelet**, **Taille de la première couche**, **Pas de taille**, **Lancer Tout appliquer automatiquement**, **Garder les valeurs des couches pour un nouveau stack** et **Déplacer tous les curseurs ensemble** est sous **Avancé**.

| Réglage | Ce qu’il fait | Valeur de départ |
|---|---|---|
| Case d’une couche | Désactivée, la couche reste intacte, quoi que dise son curseur | Activée |
| Curseur | Intensité de la couche. Sa valeur s’affiche sous forme de texte à droite du curseur. Le bouton **Aperçu** de la couche (un œil) est **Pas encore disponible** | 1,0 |
| **Débruitage** | Supprime le détail faible de la couche avant de la renforcer. Ce qui compte comme faible est jugé d’après le bruit sur la planète elle-même, et non d’après le ciel sombre autour, si bien que la même valeur agit de la même façon sur une grande et sur une petite planète (une planète minuscule, sous environ 0,1 % de l’image, est jugée d’après l’image entière). 0 est désactivé | 0,00 |
| **Accentuation** | Largeur du lissage qui découpe cette couche dans l’image. Plus elle est grande, plus la couche capte de structure très fine, et de bruit. 0 ne lisse rien : la couche est vide et son curseur ne fait rien. Le champ s’arrête à 0,5 avec le filtre Gaussien et à 0,16 avec Par défaut ; une valeur plus grande ne changerait plus rien. Seul le curseur règle l’intensité | 0,100 |
| **Espacement des couches** | Comment les couches grandissent en taille : Linéaire (régulièrement) ou Dyadique (2^n : doublement d’une couche à l’autre) | Linéaire |
| **Filtre Wavelet** | Le lissage à partir duquel les couches sont construites : Par défaut (spline B3) ou Gaussien | Gaussien |
| **Taille de la première couche**, **Pas de taille** | Taille de la couche la plus fine et de combien chaque couche suivante grandit | 1 et 0 |
| **Réinitialiser les Wavelets** | Un lien à côté du titre des couches. Remet tout aux valeurs de départ | |

Les valeurs hors de la plage des curseurs sont ramenées à ses limites. Débruitage accepte de 0 à 100. Accentuation accepte de 0 jusqu’à la limite du filtre indiquée plus haut ; un projet ou un schéma avec une valeur plus grande est ramené à cette limite à l’ouverture. Passer du filtre Gaussien à Par défaut ramène les valeurs d’Accentuation supérieures à 0,16 à 0,16 ; revenir à Gaussien les laisse à 0,16.

## Retirer le bruit avec la couche 1

Le bruit le plus fin se trouve surtout dans la couche 1. Pour en retirer davantage, faites passer **Accentuation** de la couche 1 de 0,10 à 0,15, puis à 0,20 (avec Par défaut, le champ s’arrête à 0,16), et baissez le curseur de la couche 1 ; à 0, la couche est entièrement supprimée. Plus Accentuation est grande, plus de bruit est capté dans la couche 1 et part avec elle, mais aussi plus de détail très fin. Vérifiez le résultat dans l’aperçu.

## Une image un peu plus sombre

Même avec tous les curseurs à 1,0, **Tout appliquer** assombrit un peu l’image, d’environ un pour cent dans les tons moyens : le résultat passe par une courbe de tonalité fixe. L’aperçu montre aussi la courbe, tout comme l’image enregistrée. **Avant** (dans l’interrupteur **Avant/Après**) montre le stack sans elle.

## Couleur et Accentuer la luminosité seule

Les deux cases **Couleur** et **Accentuer la luminosité seule** décident du traitement de la couleur, dans l’aperçu et dans **Tout appliquer**. Elles se trouvent en haut de l’étape Wavelets, au-dessus des couches :

| Couleur | Accentuer la luminosité seule | Résultat |
|---|---|---|
| Activée | Désactivée | Le rouge, le vert et le bleu sont accentués chacun séparément |
| Activée | Activée | Seule la luminosité est accentuée. La teinte et la saturation restent comme dans le stack, ce qui empêche le bruit de couleur de croître avec le détail |
| Désactivée | | L’image est d’abord réduite en gris et le résultat est en niveaux de gris |

*Accentuer la luminosité seule* ne compte qu’avec Couleur. Les deux sont grisées pour les enregistrements en niveaux de gris, où rien ne change.

## Actualiser l’aperçu et Tout appliquer

Déplacer un curseur actualise l’aperçu aussitôt. Seule la *Preview Area* est calculée, un carré de 512×512 pixels par défaut que vous pouvez changer sous Réglages > Preview Area et afficher avec **Afficher la Preview Area**. La barre d’état indique combien de temps a pris le dernier aperçu, par exemple *Aperçu calculé en 85 ms*. L’aperçu ne tourne que dans l’étape Wavelets : quand vous ouvrez Enregistrer, ou revenez à Wavelets après **Tout appliquer** avec les mêmes valeurs, l’image de **Tout appliquer** reste telle quelle. Cela garde l’aperçu rapide, même pour de grandes images. La zone est calculée avec une petite bordure autour d’elle, de sorte que ce que vous voyez correspond à l’aspect de l’image entière.

**Actualiser l’aperçu** calcule de nouveau la Preview Area avec les réglages actuels. **Tout appliquer**, le bouton en bas de l’étape, applique les réglages à toute l’image et ouvre l’étape Enregistrer (vous pouvez l’annuler ou le mettre en pause, voir [Progression, annulation et pause](progress-cancel-pause)) ; ensuite, déplacer un curseur montre de nouveau l’aperçu de la zone sur l’image empilée. **Avant** dans l’interrupteur **Avant/Après** montre l’image empilée sans aucune modification, pour comparer.

> Avec Débruitage, l’aperçu et **Tout appliquer** utilisent la même valeur de bruit : l’aperçu montre donc ce que donne **Tout appliquer**.

## Lancer Tout appliquer automatiquement, Garder les valeurs des couches et Déplacer tous les curseurs ensemble

Ces trois cases se trouvent sous **Avancé**, dans le groupe *Réglages Wavelets* :

| Case | Ce qu’elle fait |
|---|---|
| Lancer Tout appliquer automatiquement | Une fois que vous avez cessé de bouger les curseurs pendant environ une demi-seconde, **Tout appliquer** se lance tout seul |
| Garder les valeurs des couches pour un nouveau stack | Conserve les valeurs des couches quand une nouvelle image empilée arrive. Sans elle, les couches reviennent à leurs valeurs de départ. Les valeurs de couches qui viennent d’un fichier de projet sont de toute façon conservées pour la première image empilée après **Ouvrir un projet…** |
| Déplacer tous les curseurs ensemble | Déplacer un curseur déplace les six de la même valeur |

## Schémas Wavelets

**Enregistrer le schéma…** et **Charger un schéma…** demandent un fichier et enregistrent ou lisent les réglages du panneau. Un schéma Wavelets est un petit fichier `.rwv` : les schémas que vous avez créés une fois peuvent donc être réutilisés dans toute session ultérieure. La barre d’état indique alors *Schéma enregistré* ou *Schéma chargé* avec le nom du fichier, ou l’erreur si le fichier n’a pas pu être écrit ou lu. Après **Charger un schéma…**, l’aperçu est calculé avec les nouvelles valeurs, et le message reste. La liste *Schémas enregistrés* est **Pas encore disponible**.

## Ce qui fonctionne aujourd’hui

| Élément | État |
|---|---|
| Six couches avec intensité, Débruitage et Accentuation, Espacement des couches Linéaire et Dyadique, les deux filtres | Fonctionne |
| Aperçu de la Preview Area, **Actualiser l’aperçu**, **Tout appliquer** et **Avant/Après** | Fonctionne |
| **Couleur** et **Accentuer la luminosité seule** dans l’aperçu et dans **Tout appliquer** | Fonctionne |
| **Enregistrer le schéma…** et **Charger un schéma…** | Fonctionne |
| Liste **Schémas enregistrés** | **Pas encore disponible** |
| Bouton **Aperçu** d’une couche | Grisé : **Pas encore disponible** |
| **Réaligner sur l’image traitée** | Grisé : **Pas encore disponible** |
| **Relancer Stack** | Grisé : **Pas encore disponible** |
