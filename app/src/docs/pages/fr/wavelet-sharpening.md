---
title: Accentuation par Wavelets
group: Traitement
order: 40
---
# Accentuation par Wavelets

L’étape Wavelets fait ressortir les détails fins de l’image empilée. Elle découpe l’image en six couches, des structures les plus fines (couche 1) aux plus grossières (couche 6), et vous laisse renforcer ou affaiblir chaque couche séparément. C’est l’étape qui transforme un stack flou en une planète nette. Un terme vous est inconnu ? Consultez le [Glossaire](glossary).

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

## Ce que vous pouvez régler

Les couches se trouvent en haut de l’étape. Le groupe *Réglages Wavelets* avec **Espacement des couches**, **Filtre Wavelet**, **Taille de la première couche**, **Pas de taille**, **Lancer Tout appliquer automatiquement**, **Garder les valeurs des couches pour un nouveau stack** et **Déplacer tous les curseurs ensemble** est sous **Avancé**.

| Réglage | Ce qu’il fait | Valeur de départ |
|---|---|---|
| Case d’une couche | Désactivée, la couche reste intacte, quoi que dise son curseur | Activée |
| Curseur | Intensité de la couche. Sa valeur s’affiche sous forme de texte à droite du curseur. Le bouton **Aperçu** de la couche (un œil) est **Pas encore disponible** | 1,0 |
| **Débruitage** | Supprime le détail faible de la couche, qui est surtout du bruit, avant de la renforcer. 0 est désactivé | 0,00 |
| **Accentuation** | Réglage fin de la couche : met à l’échelle l’action du curseur. À 0,100, le curseur agit exactement comme indiqué | 0,100 |
| **Espacement des couches** | Comment les couches grandissent en taille : Linéaire (régulièrement) ou Dyadique (2^n : doublement d’une couche à l’autre) | Linéaire |
| **Filtre Wavelet** | Le lissage à partir duquel les couches sont construites : Par défaut ou Gaussien (plus lisse) | Gaussien |
| **Taille de la première couche**, **Pas de taille** | Taille de la couche la plus fine et de combien chaque couche suivante grandit | 1 et 0 |
| **Réinitialiser les Wavelets** | Un lien à côté du titre des couches. Remet tout aux valeurs de départ | |

Les valeurs hors de la plage des curseurs sont ramenées à ses limites. Débruitage et Accentuation acceptent de 0 à 100.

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

> Avec Débruitage, l’aperçu juge la quantité de bruit à partir de la Preview Area, **Tout appliquer** à partir de l’image entière. Les deux peuvent différer légèrement.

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
