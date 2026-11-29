---
title: Mises à jour
group: Utiliser la fenêtre
order: 8.5
---
# Mises à jour

Siderea Planets peut rechercher une nouvelle version et l’installer pour vous. Les nouvelles versions sont publiées comme releases sur GitHub ; l’app les y trouve.

## Rechercher une nouvelle version

- **Au démarrage.** Au démarrage, l’app recherche une nouvelle version, au plus une fois par jour. Vous désactivez cela avec **Réglages ▸ Rechercher automatiquement les mises à jour**. Si l’ordinateur est hors ligne, cette recherche ne dit rien ; elle recommence au démarrage suivant, un autre jour.
- **À la main.** **Rechercher des mises à jour…** recherche aussitôt, quand vous le voulez. Sur Mac, il se trouve dans le menu **Siderea Planets** ; sous Windows et Linux, dans le menu **Réglages** de la barre d’outils. Le résultat apparaît dans la barre d’état : *Siderea Planets est à jour*, ou une remarque indiquant que la recherche n’a pas fonctionné (par exemple parce que vous êtes hors ligne). Il est verrouillé pendant un calcul.

## La boîte de dialogue

Quand une nouvelle version existe, une boîte de dialogue affiche son numéro et ses nouveautés (les notes de version). Vous avez trois choix :

- **Installer et redémarrer** télécharge la mise à jour, l’installe et relance Siderea Planets. Le bouton est verrouillé pendant un calcul (Align, Stack, Wavelets …) ; son infobulle l’indique. Attendez la fin du calcul, ou annulez-le. Le travail non enregistré n’est pas enregistré pour vous : utilisez d’abord **Enregistrer le projet…** si vous voulez conserver la session.
- **Plus tard** ferme la boîte de dialogue. La recherche automatique propose la même version le lendemain.
- **Ignorer cette version** ferme la boîte de dialogue et la recherche automatique ne mentionne plus cette version. Une version plus récente est toujours proposée. **Rechercher des mises à jour…** montre toujours la version la plus récente, ignorée ou non.

La mise à jour est vérifiée par rapport à une signature avant d’être installée ; un téléchargement modifié en chemin est refusé.

## Ce que fait chaque installation

| Installation | Se met à jour toute seule |
|---|---|
| App macOS | oui |
| Installateur Windows | oui |
| Version portable Windows (le ZIP) | non |
| AppImage Linux | oui |
| Paquet Linux `.deb` | non |

Le paquet `.deb` appartient à votre gestionnaire de paquets, et la version portable de Windows est un simple EXE qui n’a jamais été installé ; Siderea Planets ne peut donc remplacer ni l’un ni l’autre. La boîte de dialogue vous indique tout de même la nouvelle version, avec l’adresse de la page des versions : téléchargez le nouveau `.deb` et installez-le comme avant, ou décompressez le nouveau ZIP par-dessus l’ancien. Si vous voulez une app qui se met à jour toute seule, utilisez l’installateur Windows ou, sous Linux, l’AppImage.
