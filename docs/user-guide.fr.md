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
| **Tableau de bord** | Totaux du compte, gains du jour, derniers jours, téléchargements mensuels et derniers événements. Le résumé du jour a une bande par source : Nexus Mods (téléchargements, endorsements, kudos, vues du profil), puis une ligne repliée pour les vidéos, avec les vues de chaque plateforme connectée. Les gains de chaque mod sont listés dessous ; les flèches passent d'un jour à l'autre. |
| **Mods** | Tous les mods publics, en grille ou en tableau, avec recherche, filtre par jeu et tri. Ouvrez-en un pour son historique et ses derniers endorsements. |
| **Vidéos** | Vos vidéos sur vos mods, avec leurs vues, « J'aime » et commentaires. Dans une fenêtre étroite, on y va depuis **Mods**. |
| **Analytics** | Tous les chiffres sur la période de votre choix, pour tous vos mods, un jeu ou une sélection. |
| **Activité** | Endorsements, mods publiés ou mis à jour, « J'aime » et commentaires de vos vidéos, alertes déclenchées. |
| **Alertes** | Vos règles d'alerte. |
| **Réglages** | Profils, plateformes, vidéos, langue, intervalle, notifications, démarrage. |

## Suivre plusieurs profils

Ouvrez le menu en haut à droite, sur le nom du compte.

- **Ajouter un profil** suit un autre compte, dix au plus. Le bouton est aussi dans les réglages. Son tableau de bord
  s'ouvre tout de suite et se remplit après la première synchronisation.
- **Choisissez un profil** pour voir ses chiffres. Le nombre à côté des autres compte ce que vous n'avez pas encore lu.
- **Ne plus suivre**, dans les réglages, efface tout ce qui a été enregistré sur ce profil. Les autres gardent le leur.
  Ceux qui lisent une chaîne YouTube du même compte Google sont à reconnecter.

Tous les profils sont relevés en arrière-plan, même ceux qui ne sont pas affichés. Chacun a ses alertes et son activité.
La langue, l'intervalle et les réglages de notification sont communs.

Avec plusieurs profils, les notifications commencent par le nom de celui qui est concerné. Le résumé quotidien reste une
seule notification, qui liste les téléchargements et endorsements de ceux qui ont gagné quelque chose.

Dans **Réglages**, utilisez **Vérifier les mises à jour** pour lancer une recherche immédiate.
Si une version est disponible, le bouton indique le numéro de version à installer.

## Associer un téléphone Android

Téléchargez l’[APK Android 64 bits](https://github.com/LINDECKER-Charles/nexus-stats-desktop/releases/latest) sur votre téléphone (ARM64 ou x86-64).
Ouvrez le fichier pour l’installer. Pour les mises à jour, installez le nouvel APK par-dessus l’ancien.

Si votre PC est déjà associé, touchez le nuage sur l’écran d’accueil, puis **Ouvrir le site**.
Créez un nouveau code dans le même compte et collez-le sous cinq minutes dans **Associer cet appareil**.
Laissez l’application ouverte pendant le premier échange. Android peut suspendre les échanges en arrière-plan.

## Associer deux ordinateurs

1. Sur le PC qui connaît déjà vos comptes, ouvrez le nuage puis **Ouvrir le site**.
   Connectez-vous et scannez le QR avec votre application d’authentification. Validez un code.
2. Nommez le PC et créez un code à usage unique. L’administrateur peut autoriser le partage des
   accès YouTube et TikTok. Décochez cette option pour limiter la synchronisation à Nexus.
3. Collez le code dans le nuage sous cinq minutes. Attendez la première synchronisation avant
   de créer un nouveau code pour le second PC. Sur Linux, déverrouillez le trousseau de session.
4. Si les deux PC ont cette autorisation, ils utilisent les mêmes comptes compatibles.
   En cas de refus du fournisseur, renouvelez l’accès une seule fois depuis un PC autorisé.

Révoquez un PC perdu sur le portail. Déconnecter le PC conserve ses données locales.
Déconnecter une plateforme partagée retire l’accès pour tous les PC autorisés du profil.
Le serveur assure les relevés Nexus en l’absence de PC. Un seul PC autorisé relève les chiffres des vidéos.
Le serveur prend aussi le relais pour les chaînes partagées quand les PC autorisés sont hors ligne.
À côté du pseudo, le tableau de bord, le menu et les réglages indiquent le dernier statut public communiqué
par [Nexus Mods](https://graphql.nexusmods.com/#definition-User) depuis la version 0.7.2.
Le statut **Banni**, **Non banni** ou **Supprimé** est actualisé à chaque relevé du profil.
Le statut reste inconnu tant que Nexus ne fournit aucune confirmation. Une erreur de connexion
ne signifie jamais que le compte est banni. Installez la mise à jour sur les deux PC.

Cliquez sur **Synchronisation serveur** sous votre profil, dans son menu ou en haut des réglages.
Le nuage affiche le compte, la double authentification, le nombre de PC associés et l’état des
échanges. Installez la version 0.7.0 ou supérieure sur les deux PC pour partager l’historique
vidéo, la sélection, les liens avec les mods et l’état de lecture des notifications.
Les règles d’alerte, les nombres de messages saisis et les préférences de notification suivent
votre compte. Les options de démarrage et de réduction restent propres à chaque PC.

### Résumé du jour

Choisissez **Vidéos** puis une date avec les flèches. **Jour**, **7 jours** et **30 jours**
se terminent à la date choisie. Chaque plateforme affiche la variation de ses vues, mentions
J’aime et commentaires, avec le cumul en dessous. Cliquez sur un logo pour filtrer le classement.
Cliquez de nouveau pour retrouver toutes les plateformes.

Le classement retient la meilleure progression des vues sur une même plateforme. Dépliez un mod
pour voir les miniatures et les chiffres de chaque vidéo ou post. Une publication liée à deux
mods apparaît dans chacun et compte une seule fois dans le total de sa plateforme.

Les chiffres quotidiens de la plateforme sont prioritaires. À défaut, l’application compare les
derniers relevés de deux jours consécutifs. Sur plusieurs jours, un intervalle sans relevé peut
être couvert par ses deux extrémités, sans attribuer son gain à un jour précis. Un tiret indique
une donnée inconnue, un astérisque un relevé ancien ou une période incomplète. Zéro indique une
absence de variation mesurée. **Cumuls et abonnés** conserve les relevés pour comparaison.

## Vidéos

Connectez votre chaîne YouTube ou votre compte TikTok à un profil : l'application suit alors d'elle-même les vues, les
« J'aime » et les commentaires de vos vidéos, comme les chiffres de vos mods. Elle ne lit que votre propre compte et ne
peut rien y modifier.

### Connecter YouTube

Environ 5 minutes, une seule fois. Il faut le compte Google auquel appartient la chaîne.

1. Ouvrez le [mode personnel de Google Auth Platform](https://console.cloud.google.com/auth/overview/personal). Laissez
   *Créer un projet*, choisissez le type **Application de bureau**, saisissez un nom, acceptez le règlement de Google et
   continuez. Une fenêtre donne un ID client et un code secret : gardez-les sous la main, le code n'est affiché qu'une
   fois.
2. Activez [YouTube Data API v3](https://console.cloud.google.com/apis/library/youtube.googleapis.com) et
   [YouTube Analytics API](https://console.cloud.google.com/apis/library/youtubeanalytics.googleapis.com) dans le projet
   que Google vient de créer.
3. Dans l'application, ouvrez *Réglages > Plateformes > Connecter YouTube*, collez les deux valeurs, puis
   choisissez **Connecter**.
4. Votre navigateur s'ouvre : choisissez la chaîne et acceptez les deux autorisations, en lecture seule.

Cet accès est le vôtre : il ne marche que pour votre compte Google, sans contrôle de Google, qui le supprime après six
mois sans utilisation. Les autres profils de l'application le réutilisent. Déconnecter l'un d'eux coupe aussi ceux qui
lisent une chaîne du même compte Google : connectez-les à nouveau.

### Connecter TikTok

Environ 10 minutes, une seule fois. Il faut le compte TikTok qui publie les vidéos.

1. Ouvrez [TikTok for Developers](https://developers.tiktok.com/apps) et connectez-vous avec un compte développeur : il
   se crée avec une adresse e-mail (**Sign up**), à part de votre compte TikTok. Choisissez **Connecter une
   application**, puis **Individuelle**, donnez-lui un nom et gardez le type **Autre**.
2. Passez en **Sandbox**, choisissez **Create Sandbox** et nommez-le. Remplissez sa fiche : icône de 1024 × 1024 px,
   catégorie, description, adresses des conditions d'utilisation et de la politique de confidentialité, plateforme
   **Desktop** et son adresse. La [licence](../LICENSE), la [politique de confidentialité](../PRIVACY.md) et le dépôt de
   l'application conviennent.
3. Dans **Products**, choisissez **Add products**, puis **Login Kit**. Dans l'onglet **Desktop** de **Redirect URI**,
   enregistrez `http://127.0.0.1:*/callback/`.
4. Dans **Scopes**, choisissez **Add scopes** et ajoutez `user.info.profile`, `user.info.stats` et `video.list` ;
   `user.info.basic` y est déjà. Choisissez **Apply changes**.
5. Dans **Sandbox settings**, sous **Target Users**, choisissez **Add account** et connectez-vous avec le compte TikTok
   qui publie les vidéos.
6. En haut de la page du sandbox, sous **Credentials**, affichez la **Client key** et le **Client secret**. Dans
   l'application, ouvrez *Réglages > Plateformes > Connecter TikTok*, collez-les, puis choisissez **Connecter**. Dans le
   navigateur, connectez-vous avec ce compte et acceptez.

TikTok contrôle les applications publiées et refuse celles à usage personnel : un sandbox n'a pas besoin de contrôle, et
ne lit que les comptes que vous y avez ajoutés. TikTok ne liste que les vidéos publiques : une vidéo que vous rendez
privée quitte l'application une semaine plus tard, avec ses chiffres. TikTok ne donne que des totaux, jamais les gains
d'un jour.

### Choisir les vidéos et les relier

1. Dans **Vidéos**, choisissez **Ajouter des vidéos** et cochez toutes celles que vous voulez suivre.
2. Dites de quel mod parle chacune. L'application propose les mods dont le lien est dans la description, ou dont le nom
   est dans le titre : vérifiez-les. Une vidéo peut parler de plusieurs mods, un mod avoir plusieurs vidéos, et une
   vidéo rester sans mod.
3. Choisissez **Suivre**. Rien n'est enregistré avant.

- **Inconnu** veut dire que la plateforme ne donne pas ce compteur : sur YouTube, par exemple, si vous avez désactivé
  les commentaires ou masqué les « J'aime ».
- La page d’une vidéo conserve le relevé précédent. Ses graphiques de gains utilisent les chiffres
  quotidiens fournis par la plateforme, qui peuvent arriver avec retard.
- L'icône graphique d'une vidéo, dans **Vidéos** ou dans l'onglet *Vidéos* d'un mod, ouvre sa page : un graphique par
  compteur.
- Les vidéos privées ne sont jamais lues. Une vidéo que vous supprimez, ou que vous rendez privée, disparaît de
  l'application une semaine plus tard.
- Les vidéos YouTube non répertoriées sont lues comme les publiques. Pour les écarter, désactivez *Réglages > Vidéos >
  Inclure les vidéos non répertoriées* : celles que vous suiviez perdent leur historique une semaine plus tard, sauf si
  vous le réactivez avant.

### Laisser un agent relier les vidéos

L'application contient un serveur MCP, pour tout agent qui sait s'en servir. Il lit vos profils, vos mods et vos vidéos,
relie les vidéos aux mods et arrête d'en suivre. Il ne donne accès à rien d'autre, ni à vos plateformes ni à vos
réglages.

Ajoutez-le à la configuration de votre agent, avec le chemin de l'application sur votre ordinateur :

```json
{
  "mcpServers": {
    "nexus-stats": {
      "command": "C:\\Users\\vous\\AppData\\Local\\Nexus Stats Desktop\\nexus-stats-desktop.exe",
      "args": ["--mcp"]
    }
  }
}
```

| Système | Chemin |
|---|---|
| Windows | `%LOCALAPPDATA%\Nexus Stats Desktop\nexus-stats-desktop.exe`, écrit en entier |
| macOS | `/Applications/Nexus Stats Desktop.app/Contents/MacOS/nexus-stats-desktop` |
| Linux | `/usr/bin/nexus-stats-desktop`, ou le chemin de l'`.AppImage` |

Demandez-lui ensuite, par exemple : « Relie mes vidéos qui n'ont pas encore de mod, et signale-moi celles dont tu n'es
pas sûr. » L'application peut rester ouverte : elle montre les changements aussitôt.

### Déconnecter

*Réglages > Plateformes > Déconnecter* oublie l'accès et efface les vidéos lues avec lui, historique compris.
L'application demande ensuite à Google de retirer l'accès, ce qui coupe aussi les autres profils connectés avec le même
compte Google.

Si un accès ne marche plus, l'application le signale et indique le jour où les vidéos seront effacées : 30 jours après
la dernière fois où Google l'a accepté. Reconnectez-vous avant ce jour pour les garder. Si l'application n'a pas tourné
pendant plus longtemps, elles sont effacées dès que Google refuse l'accès.

## Posts

Les posts ne sont pas suivis : aucune des deux API de Nexus Mods ne donne leur nombre, même connecté, et une
application n'a pas le droit de le lire sur le site. Les nombres saisis avec une version précédente sont gardés, pour le
jour où Nexus Mods le donnera.

## Alertes

Une alerte surveille un mod ou tous. Quand elle se déclenche, vous recevez une notification système et l'activité en
garde la trace.

| Type | Se déclenche |
|---|---|
| Nouvel endorsement | À chaque endorsement reçu |
| Gain en un jour | Quand une journée atteint le nombre de téléchargements ou d'endorsements choisi, une fois par jour et par mod |
| Total atteint | Quand le total atteint votre objectif, une seule fois |
| Paliers | À 10, 25, 50, 100, 250, 500, 1 000 et ainsi de suite |
| Nouveaux « J'aime » ou commentaires | À chaque hausse du compteur d'une vidéo |
| Total atteint, paliers d'une vidéo | Comme ci-dessus, sur les vues, les « J'aime » ou les commentaires |

Cinq alertes existent dès le départ : nouveaux endorsements, paliers de téléchargements et paliers d'endorsements pour
tous les mods, nouveaux « J'aime » et nouveaux commentaires pour toutes les vidéos. Le premier relevé d'une vidéo ne
déclenche rien.

Le **résumé quotidien** est une notification à part, envoyée à 20 h par défaut. Il donne aussi les kudos et les vues du
profil gagnés quand un seul profil est concerné. Changez l'heure ou désactivez-le dans les réglages.

Il n'y a pas d'alerte sur les kudos et les vues du profil.

## Analyser vos chiffres

**Analytics** s'ouvre sur tous vos mods. Prenez une période, un jeu ou **Choisir des mods**. Choisir un mod dans le
tableau comparatif, ou **Analyser ce mod** sur sa fiche, le montre seul.

| Bloc | Il répond à |
|---|---|
| Chiffres clés | Combien, à quel rythme, et est-ce mieux que la période juste avant ? Aujourd'hui est exclu de cette comparaison, car la journée n'est pas finie. |
| Évolution | Quand est-ce que ça a bougé ? Les repères sous les barres montrent les mods publiés ou mis à jour. |
| Comparer les mods, Répartition | Quel mod, quel jeu ou quelle catégorie apporte le plus ? |
| Endorsements | Quels jours et à quelle heure arrivent-ils, et qui en a donné à plusieurs mods ? |
| Avant et après les mises à jour | Quelle était la moyenne de chaque côté d'une mise à jour ? C'est une comparaison : la mise à jour n'est pas forcément la cause. |
| Compte entier | Tous les mois, les téléchargements uniques, les kudos et les vues du profil. Nexus Mods ne les publie que pour le compte. |

Un pourcentage n'apparaît que s'il repose sur assez de chiffres pour avoir un sens. Sinon, l'écran dit pourquoi. Le
bouton tableau d'un graphique donne ses valeurs exactes.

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
| **—** ou **Inconnu** | L'application n'a pas relevé ce chiffre, la plateforme ne le donne pas, ou vous ne l'avez pas encore saisi. Ce n'est pas zéro. |
| « Téléchargements comptés depuis le… », « Kudos et vues du profil comptés depuis le… » | L'application a été fermée plusieurs jours. Le gain les couvre tous. |
| Une barre plus pâle dans Analytics | Une estimation : l'application était fermée, et le gain a été réparti également sur ces jours. Le total est exact. |
| Des endorsements un jour sans téléchargements | Les endorsements sont datés par Nexus Mods : ils sont connus même quand l'application était fermée. |
| Un total qui baisse | Nexus Mods a corrigé son compteur, un mod a été masqué, ou un kudos a été retiré. Pour une vidéo : la plateforme a corrigé son compteur, ou un « J'aime » ou un commentaire a été retiré. |

## Dépannage

**Le compte est introuvable.** Vérifiez l'orthographe, ou collez le lien du profil. Si vous avez changé de pseudo,
utilisez le nouveau.

**Un mod manque.** Les mods masqués, non publiés ou modérés ne sont pas publics : l'application ne peut pas les voir.

**Le site affiche un autre nombre.** Nexus Mods actualise ses compteurs par vagues. Attendez le prochain relevé ou
choisissez **Synchroniser maintenant**.

**Une plateforme demande de redonner l'accès.** Vous l'avez retiré, vous avez changé de mot de passe, ou l'application
n'a pas été lancée depuis longtemps. Passez par *Réglages > Plateformes* : vos vidéos et leur historique sont conservés
si vous le faites avant la date affichée.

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
  [page confidentialité](../PRIVACY.md). Les accès aux plateformes ne suivent pas : reconnectez-les.
- **Effacer** : *Réglages > Profils > Ne plus suivre*, pour chaque profil. Les téléchargements passés jour par jour,
  l'historique des vidéos et les posts saisis ne pourront pas être récupérés.
