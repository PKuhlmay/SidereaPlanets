---
title: Les Wavelets en pratique
group: Traitement
order: 40.5
---
# Les Wavelets en pratique

Un parcours de l’étape Wavelets avec des valeurs d’exemple : ce que fait chaque champ, comment trouver de bonnes valeurs pour votre propre stack et que faire quand quelque chose semble faux. La liste complète des commandes se trouve sur [Accentuation par Wavelets](wavelet-sharpening) ; les mots que vous ne connaissez pas figurent dans le [Glossaire](glossary).

> Les valeurs ci-dessous sont des **points de départ**, pas des règles. Chaque enregistrement est différent : le bruit, la netteté du stack et la taille de la planète changent ce qui rend bien. Jugez à l’œil dans l’aperçu, avec un zoom de 100 %.

## Ce que contiennent les couches

Le stack est découpé en six couches selon la taille des structures. Avec les réglages de départ (Espacement des couches Linéaire), à peu près ainsi :

| Couche | Ce qu’elle contient | La monter pour |
|---|---|---|
| 1 | Les détails les plus fins et le grain le plus fin de l’image | Rendre les petits détails et les contours plus nets |
| 2 | Des détails fins, les contours des petites marques | Des marques plus nettes |
| 3 | Des structures moyennes : les contours des bandes nuageuses, les petites taches, les cratères | Faire ressortir les bandes et leur contraste |
| 4 à 6 | Des structures grossières : larges bandes, dégradés, la lueur près du bord du disque | Rarement nécessaire. Les monter donne plus de contraste local et peut sembler dur |

La couche 1 contient le bruit le plus fin. Les couches 2 à 6 ne contiennent que des structures de leur propre taille ; vous pouvez donc monter les couches 2 et 3 sans renforcer le grain.

## Ce que fait chaque champ

| Champ | Ce qu’il fait | Valeurs typiques |
|---|---|---|
| Case | Désactivée, elle laisse la couche telle quelle, quels que soient les autres champs | Activée |
| Curseur (le nombre dessous) | Avec quelle force la couche est appliquée. 1,0 ne change rien, plus haut est plus net, 0 supprime la couche | Couche 1 : 3 à 8. Couches 2 et 3 : 1,5 à 4. Couches 4 à 6 : 1,0 |
| **Débruitage** | Retire les détails faibles de la couche avant qu’elle ne soit renforcée. Ce qui est faible se juge par rapport au bruit sur la planète. 0 est désactivé | 0 à 1,0 sur les couches 1 à 3. Au-dessus de 2, la couche est presque vide |
| **Accentuation** | La largeur du lissage qui découpe la couche dans l’image : plus large, elle capte plus de détail très fin et de bruit dans cette couche. Elle ne change pas l’intensité ; c’est le curseur qui la règle | 0,100 (départ). 0,15 à 0,20 sur la couche 1 pour capter plus de bruit |

Ce que font différentes valeurs de Débruitage, mesuré sur le stack de test de Jupiter : avec la couche 1 à Débruitage 0,25, il reste 73 % de la couche sur la planète ; à 1,0, il en reste 23 % ; à 3,0, il ne reste rien. Doubler le Débruitage de 1,0 à 2,0 retire donc la plus grande partie du reste ; avancez par petits pas.

## Un premier passage, pas à pas

1. Lancez **Stack** et ouvrez l’étape Wavelets. Laissez **Couleur** activée. Si l’image a du bruit de couleur, cochez aussi **Accentuer la luminosité seule** : seule la luminosité est alors accentuée.
2. Regardez l’aperçu à 100 %. Affichez la Preview Area avec **Afficher la Preview Area** si vous ne la voyez pas.
3. Montez le curseur de la **couche 1** à environ 3. Les détails les plus fins deviennent plus nets. Montez-le pas à pas jusqu’à ce que le grain commence à gêner, puis redescendez un peu.
4. Montez la **couche 2** à environ 2, puis la **couche 3** à environ 2. Surveillez les contours des bandes nuageuses : ils doivent devenir plus nets, pas plus durs.
5. Si du grain apparaît, retirez-le dans la couche 1 : réglez **Débruitage** de la couche 1 sur 0,5 et montez-le jusqu’à ce que le grain soit calme mais que les marques fines soient encore là.
6. Comparez avec **Avant** dans le commutateur **Avant/Après**.
7. Appuyez sur **Tout appliquer**. Il applique les valeurs à toute l’image et ouvre l’étape Enregistrer.

## Valeurs d’exemple

| Cas | Couche 1 | Couche 2 | Couche 3 | Couches 4 à 6 | Débruitage (couche 1) | Accentuation (couche 1) |
|---|---|---|---|---|---|---|
| Départ en douceur, toute planète | 3,0 | 2,0 | 1,5 | 1,0 | 0 | 0,100 |
| Stack net d’une grande planète, comme Jupiter | 6,0 | 3,0 | 3,0 | 1,0 | 0 à 0,5 | 0,100 |
| Petite planète, comme Saturne | 6,0 | 3,0 | 3,0 | 1,0 | 0,5 à 1,0 | 0,100 |
| Stack granuleux | 6,0 | 2,5 | 2,0 | 1,0 | 1,0 | 0,200 |

Tout ce qui n’est pas nommé reste à la valeur de départ (Débruitage 0, Accentuation 0,100, curseur 1,0). Avec les couches 1 à 3 à 6,0, 3,0 et 3,0, la planète paraît nettement plus nette que le stack mais pas dure sur les deux enregistrements de test (Jupiter et Saturne) ; prenez-le comme référence quand vous essayez d’autres valeurs.

## Retirer le bruit

Il y a trois outils. Utilisez les deux premiers avant **Tout appliquer**, le troisième après :

- **Débruitage d’une couche.** Retire ce qui est faible dans cette couche, avant que la couche ne soit montée. Idéal pour les couches 1 et 2.
- **Accentuation de la couche 1.** Montez-la de 0,10 à 0,15 puis 0,20 (avec Par défaut, le champ s’arrête à 0,16) et baissez un peu le curseur de la couche 1 : une plus grande part du grain est maintenant dans la couche 1 et part donc avec elle. Le prix est un peu moins de détail très fin.
- **Débruitage (%) sur la carte Débruitage/Anti-ringing** (Ajustements, voir [Couleur et tonalité](color-and-tones)). Agit sur l’image terminée et atteint aussi le grain de quelques pixels de large que la montée des couches 2 et 3 peut laisser. Une valeur d’environ 40 % est un bon départ.

## Quand quelque chose semble faux

| Ce que vous voyez | Que faire |
|---|---|
| Planète granuleuse, bruitée | Baissez la couche 1, réglez Débruitage de la couche 1 sur 0,5 à 1,0, ou montez Accentuation de la couche 1 à 0,15–0,20 (avec Par défaut, 0,16 au plus). Puis Débruitage (%) sur la carte à environ 40 % |
| Surface tachetée, irrégulière | Baissez la couche 3, ou utilisez Débruitage (%) sur la carte |
| Anneau sombre ou clair autour de la planète | Baissez les couches 1 et 2, puis utilisez **Anti-ringing** sur la carte Débruitage/Anti-ringing |
| Lisse comme du plastique, marques fines disparues | Le Débruitage est trop élevé : baissez-le, ou baissez Débruitage (%) sur la carte |
| Rien ne change | La case de la couche est désactivée, son curseur est encore à 1,0, ou Accentuation est à 0 (la couche est alors vide) |
| Les couleurs semblent bruitées | Cochez **Accentuer la luminosité seule** |

## Réglages avancés en bref

Sous **Avancé**, vous pouvez changer la façon dont les couches sont découpées. Les valeurs par défaut conviennent à la plupart des stacks :

- **Espacement des couches** : Linéaire (les couches grandissent régulièrement) ou Dyadique (chaque couche double). Dyadique rend les couches 5 et 6 beaucoup plus grossières.
- **Filtre Wavelet** : Gaussien (par défaut) ou Par défaut (un autre lissage). Gaussien garde le grain le plus fin dans la couche 1, ce qui rend le Débruitage efficace à cet endroit.
- **Taille de la première couche** et **Pas de taille** : la taille de la couche 1 et de combien chaque couche suivante grandit.

Les valeurs que vous aimez peuvent être conservées avec **Enregistrer le schéma…** et réutilisées avec **Charger un schéma…**, voir [Accentuation par Wavelets](wavelet-sharpening).
