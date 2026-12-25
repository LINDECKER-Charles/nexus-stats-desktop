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
| **Tableau de bord** | Totaux du compte, gains du jour, derniers jours, téléchargements mensuels et derniers événements. Le résumé du jour dit ce que chaque mod a fait ; les flèches passent d'un jour à l'autre. |
| **Mods** | Tous les mods publics, en grille ou en tableau, avec recherche, filtre par jeu et tri. Ouvrez-en un pour son historique et ses derniers endorsements. |
| **Activité** | Endorsements, mods publiés ou mis à jour, alertes déclenchées. |
| **Alertes** | Vos règles d'alerte. |
| **Réglages** | Compte, langue, intervalle, notifications, démarrage. |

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

Le **résumé quotidien** est une notification à part, envoyée à 20 h par défaut. Changez l'heure ou désactivez-le dans les
réglages.

## Avoir des chiffres complets

L'API de Nexus Mods ne donne pas les téléchargements passés jour par jour. L'application les calcule en comparant ses
propres relevés : un jour où elle n'a pas tourné reste donc inconnu.

- Activez **Lancer au démarrage**.
- Laissez **Réduire dans la zone de notification** activé : fermer la fenêtre n'arrête alors pas les relevés.

## Lire les chiffres

| Vous voyez | Cela veut dire |
|---|---|
| **—** | Inconnu : l'application n'a pas relevé ce chiffre. Ce n'est pas zéro. |
| « Téléchargements comptés depuis le… » | L'application a été fermée plusieurs jours. Le gain les couvre tous. |
| Des endorsements un jour sans téléchargements | Les endorsements sont datés par Nexus Mods : ils sont connus même quand l'application était fermée. |
| Un total qui baisse | Nexus Mods a corrigé son compteur, ou un mod a été masqué. |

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
- **Effacer** : *Réglages > Ne plus suivre ce compte*. Les téléchargements passés jour par jour ne pourront pas être
  récupérés.
