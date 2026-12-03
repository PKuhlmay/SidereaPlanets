---
title: Wavelets et Enregistrer
group: Utiliser la fenêtre
order: 7
---
# Wavelets et Enregistrer

Étapes 6 et 7 : faire ressortir les détails fins de l’image empilée, puis écrire le résultat dans un fichier. L’étape Wavelets s’ouvre après **Stack**. Un terme vous est inconnu ? Consultez le [Glossaire](glossary).

## Boutons

| Bouton | Où | Ce qu’il fait | État |
|---|---|---|---|
| Tout appliquer | Wavelets, bas du panneau | Applique les réglages à toute l’image. L’étape Enregistrer s’ouvre ensuite | Fonctionne, avec progression ; **Annuler** et **Pause** fonctionnent, voir [Progression, annulation et pause](progress-cancel-pause) |
| Actualiser l’aperçu | Wavelets, à gauche de Tout appliquer | Calcule la Preview Area avec les réglages actuels. Il ne fait qu’actualiser l’aperçu : ce qu’écrit **Enregistrer l’image** est le résultat de **Tout appliquer** avec les mêmes réglages | Fonctionne. **Annuler** abandonne le résultat |
| Enregistrer l’image | Enregistrer, bas du panneau | Enregistre l’image accentuée avec les réglages actuels, avec les valeurs de couleur et de tonalité appliquées ; lance d’abord **Tout appliquer** si les réglages ont changé depuis le dernier (voir [Enregistrer et exporter](save-and-export)) | Fonctionne |
| Réaligner sur l’image traitée | Wavelets, sous Avancé | Aligne de nouveau avec l’image accentuée | Grisé : Pas encore disponible |
| Relancer Stack | Wavelets, sous Avancé | Empile de nouveau | Grisé : Pas encore disponible |
| Ajuster › | Haut de la zone d’image | Affiche ou masque le panneau Ajustements à droite | Fonctionne |
| Retourner et pivoter | Panneau Ajustements | Ouvre une carte qui met l’image en miroir et la fait pivoter de 90° ou d’un angle quelconque, voir [Couleur et tonalité](color-and-tones) | Fonctionne |
| Redimensionner l’image | Panneau Ajustements | Ouvre une carte qui met à l’échelle l’image enregistrée selon un pourcentage ou une taille en pixels, voir [Couleur et tonalité](color-and-tones) | Fonctionne |
| Recadrer | Panneau Ajustements | Ouvre l’outil de recadrage : choisissez la partie de l’image qui est enregistrée, voir [Recadrer avant d’enregistrer](save-and-export) | Fonctionne |
| Recadrer… | Enregistrer, dans le panneau | Le même outil de recadrage | Fonctionne |

L’enregistrement est possible dès que le stack existe : si **Tout appliquer** n’a pas tourné pour les valeurs actuelles, **Enregistrer l’image** le lance d’abord. Les réglages de l’étape Wavelets sont enregistrés dans le fichier de projet, voir [Enregistrer et exporter](save-and-export).

## Réglages de l’étape Wavelets

Vous voyez d’abord les cases **Couleur** et **Accentuer la luminosité seule** et les six couches ; le reste est sous **Avancé**.

Six couches, chacune avec une case à cocher, **Débruitage** (0,00), **Accentuation** (0,100) et un curseur ; Débruitage accepte de 0 à 100 et Accentuation de 0 jusqu’à la limite du filtre (0,5 Gaussien, 0,16 Par défaut), une valeur hors de cette plage est ramenée à ses limites ; la valeur du curseur s’affiche sous forme de texte à sa droite. Le curseur va de −5,0 à 100,0 et démarre à 1,0. Le bouton **Aperçu** d’une couche (un œil) est grisé : **Pas encore disponible**. **Réinitialiser les Wavelets**, un lien à côté du titre, remet toutes les couches à ces valeurs.

**Couleur** et **Accentuer la luminosité seule** décident du traitement de la couleur, voir [Accentuation par Wavelets](wavelet-sharpening). Les deux sont verrouillés pour les enregistrements en niveaux de gris, et *Accentuer la luminosité seule* l’est aussi sans Couleur.

| Réglage sous Avancé (groupe *Réglages Wavelets*) | Par défaut |
|---|---|
| Lancer Tout appliquer automatiquement, Garder les valeurs des couches pour un nouveau stack, Déplacer tous les curseurs ensemble | désactivé (voir [Accentuation par Wavelets](wavelet-sharpening)) |
| Espacement des couches | Linéaire (ou Dyadique (2^n)) |
| Taille de la première couche | 1 |
| Pas de taille | 0 |
| Filtre Wavelet | Gaussien (ou Par défaut) |

L’aperçu se met à jour pendant que vous déplacez un curseur ; le fonctionnement et le rôle de chaque réglage sont décrits sur la page [Accentuation par Wavelets](wavelet-sharpening). **Charger un schéma…** et **Enregistrer le schéma…** (sous Avancé) ouvrent et enregistrent des fichiers de schéma Wavelets (`.rwv`). La liste *Schémas enregistrés* est **Pas encore disponible**.

## Cases à cocher du menu Afficher

Dans les étapes Wavelets et Enregistrer, **Afficher ▾** en haut à droite de l’image contient : Afficher l’image entière · Afficher les Alignpoints · Afficher la Preview Area. **Afficher l’image entière** est **Pas encore disponible**. **Avant/Après** dans la barre de zoom compare avec le stack non accentué, voir [La zone d’image](image-area).

## Ajustements (à droite)

Quinze boutons en trois colonnes, de Histogram à Recadrer. Histogram, Gamma, Mixage des couleurs, RGB Align, RGB Balance, Débruitage/Anti-ringing, Masque, Retourner et pivoter et Redimensionner l’image fonctionnent : chacun est un interrupteur pour sa propre carte sur l’image, voir [Couleur et tonalité](color-and-tones). **Vue comparée** est un interrupteur pour la vue partagée du stack et du résultat. **Recadrer** ouvre l’outil de recadrage, voir [Recadrer avant d’enregistrer](save-and-export). RGB Align et RGB Balance demandent une image en couleur et sont grisés pour un enregistrement en niveaux de gris. Les quatre autres (Vue agrandie, Vue taille du stack, Filtre Wavelet et Afficher le graphique en courbe) sont grisés et ne peuvent pas être pressés : **Pas encore disponible**.

**Contraste/Luminosité** a deux curseurs, chacun avec son étiquette et un champ au-dessus. Contraste démarre à 100 et Luminosité à 0. **Réinitialiser** rétablit les deux valeurs de départ. **Garder** est **Pas encore disponible**. **Mémoriser**, **Restaurer** et **Différence** conservent et comparent des images, voir [Couleur et tonalité](color-and-tones) ; *Image mémorisée* est verrouillée tant que rien n’est mémorisé.

## Enregistrer

L’étape Enregistrer enregistre le stack accentué avec vos réglages de couleur et de tonalité. Au-dessus de **Enregistrer l’image** se trouve le groupe **Recadrage** avec **Recadrer…** : il découpe l’image selon un rectangle à l’enregistrement, voir [Recadrer avant d’enregistrer](save-and-export). Le groupe **Taille** indique la taille du fichier et si l’image est retournée ou pivotée ; les valeurs se règlent avec **Retourner et pivoter** et **Redimensionner l’image** dans l’étape Wavelets. **Enregistrer l’image** ouvre la liste des types de fichier, voir [Enregistrer et exporter](save-and-export). Si le résultat de **Tout appliquer** ne correspond pas aux valeurs actuelles, le panneau indique que vos dernières modifications sont d’abord appliquées à toute l’image (Tout appliquer). Après l’enregistrement, l’étape affiche le nom du fichier ; **Enregistrer l’image** reste disponible, pour un autre type de fichier ou un autre emplacement, et **Sélectionner un autre enregistrement…** fonctionne comme **Sélectionner un enregistrement**. Avec **Envoyer à Siderea lors de l’enregistrement** activé (Mac uniquement), le groupe **Siderea** envoie chaque image enregistrée à Siderea Viewer, voir [Enregistrer et exporter](save-and-export).
