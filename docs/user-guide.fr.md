# Guide d'utilisation

[English](user-guide.md) | **Français**

## Premiers pas

1. Installez l'application depuis la page [Releases](https://github.com/LINDECKER-Charles/nexus-stats-desktop/releases).
   Votre système signale un éditeur inconnu : le [README](../README.fr.md#installation) explique quoi faire.
2. Saisissez votre pseudo Nexus Mods, ou collez le lien de votre profil. Après un changement de pseudo, seul le nouveau
   fonctionne.
3. Vérifiez que c'est le bon compte, puis choisissez **Suivre ce compte**.

La première synchronisation lit vos mods publics et vos endorsements récents. Ensuite, l'application relève vos chiffres
toutes les 30 minutes tant qu'elle tourne.

## Ce que montre chaque écran

| Écran | Contenu |
|---|---|
| **Tableau de bord** | Totaux du compte, gains du jour, derniers jours, téléchargements mensuels et derniers événements. Le résumé du jour dit ce que chaque mod a fait, et combien de kudos et de vues le profil a gagnés ; les flèches passent d'un jour à l'autre. |
| **Mods** | Tous les mods publics, en grille ou en tableau, avec recherche, filtre par jeu et tri. Ouvrez-en un pour son historique et ses derniers endorsements. |
| **Vidéos** | Vos vidéos sur vos mods, leurs chiffres et ceux que vous mettez à jour. Dans une fenêtre étroite, on y va depuis **Mods**. |
| **Analytics** | Tous les chiffres sur la période de votre choix, pour tous vos mods, un jeu ou une sélection. |
| **Activité** | Endorsements, mods publiés ou mis à jour, alertes déclenchées. |
| **Alertes** | Vos règles d'alerte. |
| **Réglages** | Profils et leurs comptes sociaux, langue, intervalle, notifications, démarrage. |

## Suivre plusieurs profils

Ouvrez le menu en haut à droite, sur le nom du compte.

- **Ajouter un profil** suit un autre compte, dix au plus. Le bouton est aussi dans les réglages. Son tableau de bord
  s'ouvre tout de suite et se remplit après la première synchronisation.
- **Choisissez un profil** pour voir ses chiffres. Le nombre à côté des autres compte ce que vous n'avez pas encore lu.
- **Ne plus suivre**, dans les réglages, efface tout ce qui a été enregistré sur ce profil. Les autres ne changent pas.

Tous les profils sont relevés en arrière-plan, même ceux qui ne sont pas affichés. Chacun a ses alertes et son activité.
La langue, l'intervalle et les réglages de notification sont communs.

Avec plusieurs profils, les notifications commencent par le nom de celui qui est concerné. Le résumé quotidien reste une
seule notification, qui liste les téléchargements et endorsements de ceux qui ont gagné quelque chose.

## Posts, vidéos et comptes sociaux

Aucun accès public ne donne ces chiffres : vous les lisez sur leurs pages et vous les saisissez. L'application garde
l'historique, calcule les gains et dit toujours depuis quel jour.

1. **Ajouter une vidéo**, dans **Vidéos** ou sur la fiche d'un mod : collez son lien YouTube, TikTok ou Instagram, vérifiez
   le titre, cochez les mods qu'elle montre. Le titre d'une vidéo YouTube se remplit seul quand vous êtes connecté.
2. **Mettre à jour les chiffres** réunit tout dans un tableau : vues, « J'aime » et commentaires de chaque vidéo, puis, dans
   l'onglet **Mods**, le nombre de posts de chaque mod. **Ouvrir les posts** mène à la page où le lire. La touche Tab passe
   d'un champ au suivant. Un champ laissé vide garde son dernier nombre.
3. **Comptes sociaux**, dans *Réglages > Profils* : ajoutez vos comptes et leur nombre d'abonnés.

- Une saisie par jour et par chiffre : la dernière de la journée remplace les précédentes. Une erreur se corrige donc le jour
  même, avec le bon nombre.
- Le premier nombre n'a pas de gain, faute de comparaison.
- Une vidéo associée à deux mods compte pour chacun, mais une seule fois dans le total du profil.
- Les **posts** sont ceux de la page du mod, vos réponses comprises. Les **commentaires** sont ceux d'une vidéo.
- Un lien raccourci, comme ceux de `vm.tiktok.com`, est refusé : ouvrez-le dans un navigateur et copiez l'adresse complète.

Ces chiffres ne déclenchent ni alerte ni notification, et n'entrent pas dans Analytics.

## Alertes

Une alerte surveille un mod ou tous. Quand elle se déclenche, vous recevez une notification système et l'activité en
garde la trace.

| Type | Se déclenche |
|---|---|
| Nouvel endorsement | À chaque endorsement reçu |
| Gain en un jour | Quand une journée atteint le nombre de téléchargements ou d'endorsements choisi, une fois par jour et par mod |
| Total atteint | Quand le total atteint votre objectif, une seule fois |
| Paliers | À 10, 25, 50, 100, 250, 500, 1 000 et ainsi de suite |

Trois alertes existent dès le départ, pour tous les mods : nouveaux endorsements, paliers de téléchargements et paliers
d'endorsements.

Le **résumé quotidien** est une notification à part, envoyée à 20 h par défaut. Il donne aussi les kudos et les vues du
profil gagnés quand un seul profil est concerné. Changez l'heure ou désactivez-le dans les réglages.

Les alertes surveillent des mods : il n'y en a pas sur les kudos et les vues du profil.

## Analyser vos chiffres

**Analytics** s'ouvre sur tous vos mods. Prenez une période, un jeu ou **Choisir des mods**. Choisir un mod dans le tableau
comparatif, ou **Analyser ce mod** sur sa fiche, le montre seul.

| Bloc | Il répond à |
|---|---|
| Chiffres clés | Combien, à quel rythme, et est-ce mieux que la période juste avant ? Aujourd'hui est exclu de cette comparaison, car la journée n'est pas finie. |
| Évolution | Quand est-ce que ça a bougé ? Les repères sous les barres montrent les mods publiés ou mis à jour. |
| Comparer les mods, Répartition | Quel mod, quel jeu ou quelle catégorie apporte le plus ? |
| Endorsements | Quels jours et à quelle heure arrivent-ils, et qui en a donné à plusieurs mods ? |
| Avant et après les mises à jour | Quelle était la moyenne de chaque côté d'une mise à jour ? C'est une comparaison : la mise à jour n'est pas forcément la cause. |
| Compte entier | Tous les mois, les téléchargements uniques, les kudos et les vues du profil. Nexus Mods ne les publie que pour le compte. |

Un pourcentage n'apparaît que s'il repose sur assez de chiffres pour avoir un sens. Sinon, l'écran dit pourquoi. Le bouton
tableau d'un graphique donne ses valeurs exactes.

Les endorsements et les mois plus anciens se chargent peu à peu, après chaque synchronisation. En attendant, l'écran dit
depuis quel jour ils sont connus.

## Avoir des chiffres complets

L'API de Nexus Mods ne donne pas les téléchargements, kudos et vues du profil passés jour par jour. L'application les
calcule en comparant ses propres relevés : un jour où elle n'a pas tourné reste donc inconnu.

- Activez **Lancer au démarrage**.
- Laissez **Réduire dans la zone de notification** activé : fermer la fenêtre n'arrête alors pas les relevés.

## Lire les chiffres

| Vous voyez | Cela veut dire |
|---|---|
| **—** | Inconnu : l'application n'a pas relevé ce chiffre, ou vous ne l'avez pas encore saisi. Ce n'est pas zéro. |
| « Téléchargements comptés depuis le… », « Kudos et vues du profil comptés depuis le… » | L'application a été fermée plusieurs jours. Le gain les couvre tous. |
| Une barre plus pâle dans Analytics | Une estimation : l'application était fermée, et le gain a été réparti également sur ces jours. Le total est exact. |
| Des endorsements un jour sans téléchargements | Les endorsements sont datés par Nexus Mods : ils sont connus même quand l'application était fermée. |
| Un total qui baisse | Nexus Mods a corrigé son compteur, un mod a été masqué, ou un kudos a été retiré. Pour une vidéo, un compte ou des posts : le nombre saisi est plus bas que le précédent. |

## Dépannage

**Le compte est introuvable.** Vérifiez l'orthographe, ou collez le lien du profil. Si vous avez changé de pseudo,
utilisez le nouveau.

**Un mod manque.** Les mods masqués, non publiés ou modérés ne sont pas publics : l'application ne peut pas les voir.

**Le site affiche un autre nombre.** Nexus Mods actualise ses compteurs par vagues. Attendez le prochain relevé ou
choisissez **Synchroniser maintenant**.

**Aucune notification n'apparaît.** Utilisez *Réglages > Envoyer un test*. Si rien ne s'affiche, autorisez les
notifications de l'application dans votre système et vérifiez qu'aucun mode « ne pas déranger » n'est actif.

**L'application se ferme avec sa fenêtre sous Linux.** Votre bureau n'a pas de zone de notification. Sous GNOME, une
extension comme AppIndicator en ajoute une.

**Autre chose.** [Ouvrez un ticket](../SUPPORT.md) et joignez le journal, après l'avoir relu :

| Système | Dossier du journal |
|---|---|
| Windows | `%LOCALAPPDATA%\io.github.lindecker-charles.nexus-stats\logs\` |
| macOS | `~/Library/Logs/io.github.lindecker-charles.nexus-stats/` |
| Linux | `~/.local/share/io.github.lindecker-charles.nexus-stats/logs/` |

## Sauvegarder, déplacer, effacer

Quittez d'abord l'application depuis son icône dans la zone de notification.

- **Sauvegarder ou changer d'ordinateur** : copiez le dossier de données indiqué dans la
  [page confidentialité](../PRIVACY.md).
- **Effacer** : *Réglages > Profils > Ne plus suivre*, pour chaque profil. Les téléchargements passés jour par jour et
  les chiffres que vous avez saisis ne pourront pas être récupérés.
