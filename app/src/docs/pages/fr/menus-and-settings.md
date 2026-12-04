---
title: Menus et réglages
group: Utiliser la fenêtre
order: 8
---
# Menus et réglages

Un menu se ferme avec Échap ou par un clic à l’extérieur. Une entrée avec une flèche ouvre un sous-menu à sa droite.

## Enregistrements récents

Les derniers enregistrements ouverts, le plus récent en premier (jusqu’à dix). Un clic rouvre le fichier. Dans la barre des menus du Mac (**Fichier ▸ Ouvrir récent**), chaque entrée nomme le dossier après le nom du fichier, par exemple *JUPITER.SER — /Users/me/Astro/2026-11-27*, parce qu’un menu natif ne peut pas afficher d’infobulle ; un dossier trop long est raccourci au milieu. Dans le menu de la barre d’outils, le dossier figure dans l’infobulle. Tant qu’il n’y en a pas, le menu indique *Aucun enregistrement récent*. La liste est conservée d’une session à l’autre. **Effacer les récents** à la fin du menu (et sous la liste dans l’étape *Ouvrir*) la vide ; les fichiers eux-mêmes restent où ils sont, et l’enregistrement ouvert reste ouvert. Pour retirer une seule entrée, cliquez sur le **×** à sa fin ou faites un clic droit dessus et choisissez **Retirer de la liste** ; le fichier reste où il est et rien n’est ouvert.

## Réglages

Sous Windows et Linux, la barre d’outils a un menu **Réglages** avec les entrées ci-dessous (**Ctrl+,** l’ouvre). Sur Mac, il n’y a pas de menu de ce genre : **Siderea Planets ▸ Réglages… (⌘,)** ouvre une **fenêtre Réglages** à part avec **CPU**, **Preview Area**, **Langue**, **Lumière rouge**, **Afficher les réglages avancés**, **Afficher l’utilisation du CPU et de la mémoire** et **Rechercher automatiquement les mises à jour** ; une modification prend effet aussitôt et est conservée comme décrit plus bas. Échap ferme la fenêtre.

| Entrée | Choix | Par défaut |
|---|---|---|
| Preview Area | 2048 × 2048 px · 1024 × 1024 px · 512 × 512 px · 256 × 256 px · 128 × 128 px | 512 × 512 px ; la taille choisie est conservée d’une session à l’autre |
| Thème | Sombre · Clair · Lumière rouge. Sur Mac la fenêtre suit macOS, et *Lumière rouge* est une case à cocher dans la fenêtre Réglages | Sombre ; ton choix est conservé d’un lancement à l’autre |
| Langue | English · Deutsch · Français · Italiano · Español, chacune sous son propre nom ; voir *Langue* plus bas | la langue de l’ordinateur si l’app la propose, sinon l’anglais ; votre choix est conservé d’une session à l’autre |
| Afficher les réglages avancés | case à cocher : ouvre la section *Avancé* de chaque panneau d’étape quand vous la cochez. Vous pouvez ensuite fermer et ouvrir chaque section séparément ; la décocher les laisse telles quelles | désactivé ; votre choix est conservé d’une session à l’autre |
| Afficher l’utilisation du CPU et de la mémoire | case à cocher : la charge CPU de l’app en part de tous les cœurs et la mémoire qu’elle occupe, à l’extrémité gauche de la barre d’état. Elle est mesurée une fois par seconde tant que la fenêtre est visible ; décochée, le champ disparaît et rien n’est mesuré | activé |
| Rechercher automatiquement les mises à jour | case à cocher : cherche une nouvelle version au démarrage de l’app, au plus une fois par jour, voir [Mises à jour](updates) | activé |
| Rechercher des mises à jour… | (Windows et Linux ; sur Mac, il se trouve dans le menu *Siderea Planets*) cherche une nouvelle version tout de suite | |

**Lumière rouge** sert la nuit au télescope : toute la fenêtre passe en rouge sur noir, pour que les yeux restent adaptés à l’obscurité. L’image elle-même garde ses couleurs, car c’est sur elle que tu juges la netteté et la couleur ; une planète brillante continue donc de briller. Les lignes d’un graphique qui ne se distinguent autrement que par la couleur se reconnaissent en lumière rouge à leurs tirets.

En dessous, sous *Pas encore disponible*, le menu liste des entrées grisées qu’aucune étape n’utilise encore : Traitement automatique, Détecter couleur/N&B, Réglage de la luminance, Étirer FIT/TIFF, Jouer des sons, Échanger les canaux rouge/bleu, Attendre au chargement d’une image seule, Agrandir pendant les messages, Enregistrer dans un sous-dossier et Soustraire le bias. Les cases à cocher qui activent et désactivent des éléments sur l’image ne sont pas dans un menu de la barre d’outils mais dans **Afficher ▾** en haut à droite de l’image, voir [La zone d’image](image-area). La **Preview Area** est la partie de l’image que calcule l’aperçu Wavelets, voir [Accentuation par Wavelets](wavelet-sharpening).

## Langue

La fenêtre, ses menus, les messages d’état, les boîtes de dialogue et cette documentation sont disponibles en **English**, **Deutsch**, **Français**, **Italiano** et **Español**. Au premier démarrage, l’app utilise la langue de l’ordinateur, ou l’anglais si elle ne la propose pas. **Réglages ▸ Langue** la change ; chaque langue est listée sous son propre nom, vous la retrouvez donc même quand la fenêtre est dans une langue que vous ne lisez pas. Le changement s’applique aussitôt, sans redémarrage, dans la fenêtre principale, la fenêtre Réglages, cette Aide et, sur Mac, la barre des menus, et il est conservé pour le prochain démarrage.

- L’Aide affiche les pages dans la langue que vous avez choisie. Une page qui n’est pas encore traduite s’affiche en anglais.
- L’anglais est la langue source ; l’allemand est écrit à la main. **Le français, l’italien et l’espagnol sont des traductions automatiques** et peuvent contenir des erreurs : la boîte de dialogue À propos le signale quand l’une d’elles est active. Les corrections sont les bienvenues, voir la section *Translations* de CONTRIBUTING.md dans le code source.
- Les termes techniques de l’astrophotographie gardent leur nom anglais là où c’est celui que vous rencontrez dans d’autres programmes et forums : Alignpoints, Align, Stack, Wavelets, Frames, Preview Area, Darkframe et Flatfield. Le [Glossaire](glossary) donne les deux formes, l’anglaise et la locale.
- Les nombres, tailles et dates suivent la langue : l’allemand a une virgule décimale (*0,50*), l’anglais un point (*0.50*). Dans un champ numérique, vous pouvez saisir un point ou une virgule.
- Les textes qui viennent du moteur de calcul lui-même, comme le détail technique d’une erreur de fichier, et la liste des licences tierces restent en anglais.

## Barre d’outils

**Sélectionner un enregistrement…** ouvre un enregistrement, comme le bouton de l’étape *Ouvrir* ; vous pouvez aussi déposer une vidéo ou des images sur la fenêtre. **Nouveau projet** à côté des menus ramène la fenêtre au départ (voir *Fichier* plus bas) ; il est verrouillé pendant un calcul et tant qu’aucun enregistrement n’est ouvert. **Nouvelle fenêtre** ouvre une autre fenêtre avec un projet à part (voir *Plusieurs fenêtres*) ; elle est toujours disponible. **Ouvrir un projet…** et **Enregistrer le projet…** à côté des menus ouvrent et enregistrent un fichier de projet (voir [Enregistrer et exporter](save-and-export)). **Ouvrir un projet…** est verrouillé pendant un calcul ; **Enregistrer le projet…** l’est aussi tant qu’aucun enregistrement n’est ouvert. Le champ **CPU** (cœurs de processeur à utiliser ; sur Mac, il se trouve dans la fenêtre Réglages et non dans la barre d’outils) est le nombre de threads que tous les calculs utilisent : Placer les Alignpoints, Align, Stack, Enregistrer la vidéo alignée et Enregistrer la vidéo moyennée, l’aperçu Wavelets et Tout appliquer, les panneaux de couleur et de tonalité, et l’enregistrement d’une image. Il commence au nombre de cœurs logiques de votre ordinateur et va de 1 jusqu’à ce nombre ; une valeur plus petite ou plus grande est ramenée à la plus proche. Tous les cœurs sont donc utilisés dès le départ ; diminuez le nombre si l’ordinateur doit rester libre pour d’autres tâches. Une modification s’applique au prochain calcul, un calcul en cours se termine avec le nombre avec lequel il a démarré. La valeur n’est pas enregistrée dans le fichier de projet, car le nombre de cœurs appartient à l’ordinateur. **À propos** montre la version de Siderea Planets, sa licence (GPL-3.0-or-later) et un lien vers le code source ; **Licences tierces** dans la même boîte de dialogue liste les licences des composants que contient le programme. Échap ferme la boîte de dialogue.

Dans une fenêtre étroite, certains boutons de la barre d’outils n’affichent que leur icône pour que tout tienne ; l’infobulle indique toujours ce que fait le bouton, et un lecteur d’écran lit toujours son nom. Le champ **CPU** perd d’abord son libellé, puis **À propos**, **Aide**, **Enregistrer le projet…**, **Ouvrir un projet…** et **Nouveau projet**, et enfin **Annuler** et **Pause** ensemble. **À propos** affiche alors un cercle d’information, **Annuler** une croix et **Pause** un symbole de pause (un symbole de lecture tant que le calcul est en pause). Dans une fenêtre plus large, les libellés reviennent.

## Plusieurs fenêtres

**Nouvelle fenêtre** (**⇧⌘N**, sous Windows et Linux **Ctrl+Maj+N** ; dans la barre d’outils à côté de *Nouveau projet* et, sur Mac, dans le menu *Fichier*) ouvre une autre fenêtre à l’état de départ vide. Chaque fenêtre est un projet à part : elle a son propre enregistrement, ses propres points d’alignement, résultats, sa propre progression, **Annuler** et **Pause**. Vous pouvez donc aligner un enregistrement pendant que vous en regardez un autre, et un calcul dans une fenêtre ne touche pas les autres. Le titre d’une fenêtre nomme l’enregistrement ou le projet qu’elle contient, ce qui permet de les distinguer ; sur Mac, le menu **Fenêtre** les liste.

Toutes les fenêtres tournent sur le même ordinateur. Le nombre de threads de **CPU** vaut pour toutes ; si deux fenêtres calculent en même temps, elles se partagent les cœurs et chaque calcul dure plus longtemps. Les réglages, la liste des *Enregistrements récents*, les schémas, le thème et la langue sont les mêmes dans toutes les fenêtres ; un changement dans l’une se voit aussitôt dans les autres.

Sur Mac, la barre des menus et les raccourcis agissent sur la fenêtre dans laquelle vous avez travaillé en dernier. Un fichier ouvert de l’extérieur (double-clic dans le Finder, **Ouvrir avec**, un second lancement sous Windows et Linux) s’ouvre dans cette fenêtre si elle n’a pas encore d’enregistrement, sinon dans une nouvelle fenêtre.

Fermer une fenêtre met fin à son projet : l’enregistrement et les résultats sont abandonnés, la mémoire est libérée et un calcul encore en cours dans cette fenêtre est arrêté. Si la fenêtre contient un résultat non enregistré, on vous pose d’abord la question (voir [Enregistrer et exporter](save-and-export)). **Quitter Siderea Planets** (**⌘Q**) pose la question dans chaque fenêtre qui contient un tel résultat, l’une après l’autre, et amène chaque fois cette fenêtre au premier plan ; **Annuler** dans l’une d’elles arrête la fermeture, tout comme la fermeture de la fenêtre qui pose la question. Sous Windows et Linux, il n’y a pas de Quitter : fermer la dernière fenêtre termine l’app.

## Sur Mac

Le Mac a une barre des menus en plus de la barre d’outils ; chaque élément fait ce que fait le même bouton de la fenêtre et est grisé quand le bouton est verrouillé.

- **Siderea Planets ▸ À propos de Siderea Planets** ouvre la même boîte de dialogue À propos que la barre d’outils (version, licence, code source). **Rechercher des mises à jour…** cherche une nouvelle version, voir [Mises à jour](updates). **Réglages… (⌘,)** ouvre la fenêtre Réglages (voir *Réglages* plus haut). **Quitter Siderea Planets (⌘Q)** demande d’abord confirmation quand un résultat n’est pas enregistré (voir [Enregistrer et exporter](save-and-export)). Le thème suit l’apparence de macOS, clair ou sombre, y compris pendant que l’app tourne ; il n’y a donc pas d’entrée *Thème* ; *Lumière rouge* dans la fenêtre Réglages passe en lumière rouge et en revient. La barre d’outils du Mac n’a ni le menu *Réglages* ni le champ *CPU* ; les deux sont dans la fenêtre Réglages.
- **Fichier** contient **Nouveau projet (⌘N)**, qui ramène la fenêtre au départ : l’enregistrement, les points d’alignement, le stack et tous les autres résultats sont fermés, et l’étape *Ouvrir* s’affiche de nouveau. Vos réglages, les schémas et les *Enregistrements récents* restent tels quels. L’entrée est grisée pendant un calcul et tant qu’aucun enregistrement n’est ouvert ; si le stack ou l’image accentuée n’a pas été enregistré, on vous le demande d’abord (voir [Enregistrer et exporter](save-and-export)). Le menu contient aussi **Nouvelle fenêtre (⇧⌘N)** (voir *Plusieurs fenêtres*), **Sélectionner un enregistrement… (⌘O)**, **Ouvrir récent** (la liste des *Enregistrements récents*, avec le dossier de chaque fichier ; elle est grisée pendant un calcul, et **Effacer le menu** à sa fin la vide), **Ouvrir un projet…**, **Enregistrer l’image… (⌘S)** et **Enregistrer le projet…**. **Enregistrer l’image…** écrit l’image empilée ou accentuée dans le dernier type de fichier choisi (*TIFF (16 bit)* au départ), sans redemander le type ; elle est grisée tant que le stack n’existe pas.
- **Édition** contient Annuler, Rétablir, Couper, Copier, Coller et Tout sélectionner pour les champs de nombres et de texte.
- **Présentation** contient **Zoom avant (⌘+)**, **Zoom arrière (⌘-)**, **Ajuster à la fenêtre (⌘0)** et **Taille réelle (⌘1)** pour l’image ; **Frame précédent (⌥⌘←)** et **Frame suivant (⌥⌘→)**, qui fonctionnent dans les étapes avec la barre des frames ; **Afficher l’image**, les cases à cocher du menu **Afficher ▾** en haut à droite de l’image (voir [La zone d’image](image-area)) pour l’étape où vous êtes, afin de les activer sans la souris ; et le plein écran. *Afficher l’image* indique *Rien à afficher* tant qu’aucun enregistrement n’est ouvert et que l’étape n’est pas *Ouvrir*.
- **Exécuter** contient **Annuler (⌘.)**, **Pause (⌘P)** (il indique **Reprendre** pendant la pause) et **Aller à l’étape** avec les sept étapes, nommées comme dans la barre des étapes (*Ouvrir*, *Alignpoints*, *Align*, *Meilleurs frames*, *Stack*, *Wavelets*, *Enregistrer* ; ⌥⌘1 à ⌥⌘7), qui ouvrent une étape comme un clic sur la barre des étapes.
- **Fenêtre** contient Placer dans le Dock et Agrandir, puis la liste des fenêtres ouvertes avec leur titre ; un clic sur l’une d’elles l’amène au premier plan. **Aide ▸ Aide de Siderea Planets (⇧⌘H)** ouvre cette documentation.

Un double-clic sur un fichier de projet (`.sidereaplanets`) dans le Finder, ou le choix de **Ouvrir avec ▸ Siderea Planets**, ouvre le projet. **Ouvrir avec** et un dépôt sur l’icône du Dock (ou sur l’app dans le Finder) fonctionnent aussi pour les enregistrements : vidéos SER et AVI, frames FITS et images fixes (BMP, JPEG, TIFF, PNG). Plusieurs fichiers d’image déposés ensemble s’ouvrent comme une seule série. Siderea Planets est l’app par défaut pour les seuls fichiers SER ; pour les autres types, elle est proposée sous **Ouvrir avec** et ne remplace pas le programme que vous avez choisi. Sous Windows et Linux, un double-clic sur un fichier de projet dans le gestionnaire de fichiers fait la même chose, une fois l’app installée avec son installateur ou son paquet ; si Siderea Planets tourne déjà, le projet s’ouvre dans la fenêtre où vous avez travaillé en dernier si elle est vide, sinon dans une nouvelle fenêtre. Déposer un enregistrement ou un fichier de projet sur la fenêtre l’ouvre aussi.

## Raccourcis clavier

Les raccourcis utilisent **⌘ (Cmd)** sur Mac et **Ctrl** sous Windows et Linux. Les raccourcis des étapes diffèrent, car Alt et un chiffre n’est libre que sous Windows.

| Action | Mac | Windows et Linux |
|---|---|---|
| Nouveau projet | ⌘N | Ctrl+N |
| Nouvelle fenêtre | ⇧⌘N | Ctrl+Maj+N |
| Sélectionner un enregistrement… | ⌘O | Ctrl+O |
| Enregistrer l’image… (dans le dernier type de fichier choisi) | ⌘S | Ctrl+S |
| Menu Réglages | ⌘, | Ctrl+, |
| Annuler un calcul | ⌘. | Ctrl+. |
| Mettre un calcul en pause ou le reprendre | ⌘P | Ctrl+P |
| Ouvrir l’étape 1 à 7 | ⌥⌘1 à ⌥⌘7 | Alt+1 à Alt+7 |
| Frame précédent et suivant | ← → ou ⌥⌘← et ⌥⌘→ ou ⌘[ et ⌘] | ← → ou Ctrl+[ et Ctrl+] |
| Ouvrir cette Aide | ⇧⌘H | F1 |
| Zoom avant, zoom arrière | ⌘+ et ⌘- | Ctrl+plus et Ctrl+moins |
| Ajuster l’image, l’afficher à 100 % | ⌘0 et ⌘1 | Ctrl+0 et Ctrl+1 |

Un raccourci qui ne convient pas au moment ne fait rien : pendant un calcul, seul Annuler fonctionne, et les touches fléchées laissent un champ de texte ou de nombre à son curseur. Les touches crochet sont repérées par leur position sur le clavier, elles fonctionnent donc aussi avec un clavier allemand (les touches à droite de la lettre P). Là, la seconde est la touche plus, qui zoome en avant : utilisez donc → pour le frame suivant ; ⌘ü revient toujours en arrière. Le menu nomme **⌥⌘←** et **⌥⌘→** pour Frame précédent et Frame suivant, car ⌘[ serait ⌥⌘5 sur un clavier allemand, le raccourci de l’étape 5 ; les touches fléchées sont au même endroit sur tous les claviers. L’Aide se place sur une lettre et sur F1 pour que ce soit la même touche sur un clavier américain et sur un clavier allemand (le ⇧⌘/ habituel serait ⇧⌘ß là-bas).

## Champs numériques

Cliquez dans un champ et saisissez, ou utilisez les petites flèches ou les touches haut et bas. Saisissez le séparateur décimal sous forme de point ou de virgule ; le champ l’affiche comme votre langue l’écrit (une virgule en allemand, français, italien et espagnol). Débruitage affiche deux décimales, Accentuation trois.
