# Nexus Stats Desktop

[![CI](https://github.com/LINDECKER-Charles/nexus-stats-desktop/actions/workflows/ci.yml/badge.svg)](https://github.com/LINDECKER-Charles/nexus-stats-desktop/actions/workflows/ci.yml)
[![Licence : MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Release](https://img.shields.io/github/v/release/LINDECKER-Charles/nexus-stats-desktop)](https://github.com/LINDECKER-Charles/nexus-stats-desktop/releases/latest)

[English](README.md) | **Français**

Une application de bureau qui suit les téléchargements et les endorsements des mods d'un auteur Nexus Mods, les kudos et
les vues de son profil, résume chaque journée et vous alerte quand il se passe quelque chose. Un pseudo suffit : ni clé
d'API, ni connexion.

> Projet non officiel. Ni affilié à Nexus Mods, ni approuvé ou sponsorisé par Nexus Mods ; les noms et marques
> appartiennent à leurs propriétaires.

![Tableau de bord](docs/screenshots/dashboard.png)

| Analytics | Mods |
|---|---|
| ![Analytics](docs/screenshots/analytics.png) | ![Mods](docs/screenshots/mods.png) |

| Vidéos | Leur association aux mods |
|---|---|
| ![Vidéos](docs/screenshots/videos.png) | ![Association des vidéos](docs/screenshots/videos-link.png) |

| Plusieurs profils | Alertes |
|---|---|
| ![Menu des profils](docs/screenshots/profiles.png) | ![Alertes](docs/screenshots/alerts.png) |

Ces écrans montrent des données d'exemple.

## Fonctionnalités

- Configuration à partir d'un pseudo ou d'une URL de profil.
- Plusieurs profils côte à côte, chacun avec ses chiffres, son activité et ses alertes.
- Tableau de bord : totaux du compte, gains du jour, historique récent et téléchargements mensuels.
- Kudos et vues du profil : gain du jour, comparaison avec la veille et 30 derniers jours.
- Résumé quotidien : ce que chaque mod et le profil ont gagné, jour par jour.
- Analyse sur la période de votre choix, pour tous les mods, un jeu ou une sélection : évolution, comparaisons,
  répartition, habitudes d'endorsement, avant et après chaque mise à jour.
- Historique et derniers endorsements de chaque mod.
- Vidéos YouTube et TikTok sur vos mods : connectez votre propre compte, choisissez les vidéos,
  reliez-les à vos mods et suivez leurs vues, leurs « J'aime » et leurs commentaires.
- Fil d'activité : endorsements, mods publiés ou mis à jour, « J'aime » et commentaires de vos vidéos, alertes.
- Règles d'alerte, pour un mod ou pour tous : nouvel endorsement, gain sur la journée, total atteint, paliers.
  D'autres surveillent les « J'aime » et les commentaires de vos vidéos.
- Notifications système et résumé quotidien facultatif.
- Actualisation automatique (toutes les 30 minutes par défaut), zone de notification, lancement au démarrage.
- Un serveur MCP, pour qu'un agent relie les vidéos aux mods à votre place.
- Français et anglais.

## Installation

Sur téléphone, suivez les [instructions Android](#android).

Téléchargez l'installeur de votre système depuis la page
[Releases](https://github.com/LINDECKER-Charles/nexus-stats-desktop/releases) : Windows (`.exe`), macOS
(`.dmg` universel) ou Linux (`.AppImage`, `.deb`, `.rpm`). Chaque release contient un fichier `SHA256SUMS`.

**Les installeurs ne sont pas signés par un éditeur enregistré** : votre système vous avertira.

- **Windows** : SmartScreen affiche « Windows a protégé votre ordinateur » avec un éditeur inconnu. Choisissez
  *Informations complémentaires*, puis *Exécuter quand même*.
- **macOS** : l'application n'a qu'une signature ad hoc et n'est pas notarisée ; Gatekeeper refuse le premier lancement
  faute de pouvoir vérifier le développeur. Ouvrez *Réglages Système > Confidentialité et sécurité*, puis choisissez
  *Ouvrir quand même*.

Ne le faites que pour un fichier téléchargé depuis ce dépôt. Sinon, [compilez-la vous-même](#développement).

## Mises à jour sur ordinateur

Au démarrage puis toutes les six heures, l’application vérifie la dernière version stable sur GitHub.
Une flèche de téléchargement apparaît à côté du nuage si une version plus récente est disponible.
Confirmez l’installation pour télécharger le paquet correspondant à votre système. L’application
vérifie sa signature et sa version avant l’installation. Sous Linux, le système peut demander
une autorisation pour installer un DEB ou un RPM.

## Confidentialité

- Par défaut, les données restent sur votre ordinateur. Aucune télémétrie.
- La synchronisation est facultative. Utilisez le nuage pour ouvrir le portail privé, activez la double
  authentification puis créez un code différent pour chaque PC. Seul l’administrateur crée les comptes.
  Le suivi des profils Nexus, leur historique public et la fréquence sont partagés. Un seul PC assure
  les relevés automatiques. Si tous les PC associés sont hors ligne, le serveur prend le relais.
- L'application contacte Nexus Mods : son API publique (`api.nexusmods.com`) pour les chiffres et son CDN pour
  les images. Comme l'exige la politique de l'API, les requêtes indiquent le nom et la version de l'application.
- Par défaut, le trousseau du système conserve les accès YouTube et TikTok. L’administrateur peut
  autoriser leur partage lors de l’association. Associez d’abord le PC déjà connecté. Le serveur
  vérifie la chaîne et chiffre le jeton de renouvellement. Seuls les PC autorisés reçoivent un
  accès temporaire. Ces PC partagent aussi les vidéos suivies, leurs chiffres, leurs liens avec les
  mods et les notifications lues. Dans le résumé du jour, passez de **Mods** à **Vidéos** pour
  consulter les résultats par mod et par plateforme.
- Les liens cliqués s'ouvrent dans votre navigateur.

Ce qui est enregistré, où, et comment l'effacer : [PRIVACY.md](PRIVACY.md) (en anglais).

## Développement

Prérequis : Rust stable (1.95 ou plus), Node.js 22.22.2 ou plus, npm (version fixée dans `package.json`) et les
[prérequis Tauri](https://v2.tauri.app/start/prerequisites/) de votre système.

```sh
npm ci
npm run app:dev    # application de bureau avec rechargement à chaud, sur ses propres données
npm start          # interface seule dans un navigateur, avec des données fictives
npx tauri build    # installeurs
```

Tests et conventions : [CONTRIBUTING.md](CONTRIBUTING.md) (en anglais).

## Architecture

Une crate Rust (`crates/core`) porte le métier : client Nexus Mods, stockage SQLite, synchronisation et règles
d'alerte. Une coque Tauri 2 (`src-tauri`) ajoute la planification, la zone de notification et les notifications ;
l'interface (`src`) est en Angular 22 et Ionic 9 et passe par un pont typé. Détails :
[docs/architecture.md](docs/architecture.md).

## Limites connues

- Les versions macOS et Linux sont compilées automatiquement mais n'ont pas encore été essayées sur un vrai bureau. Vos
  retours sont les bienvenus.
- Les mods masqués, non publiés ou modérés sont invisibles sans authentification : ils ne sont pas suivis.
- Les téléchargements uniques ne sont publiés que pour le compte entier, pas par mod.
- Les posts ne sont pas suivis :aucune des deux API de Nexus Mods ne donne leur nombre, même connecté.
  [Pourquoi](docs/adr/0008-hide-the-posts.md) (en anglais).
- L'API ne fournit pas d'historique des téléchargements : le vôtre commence quand vous utilisez l'application. Après
  plusieurs jours d'arrêt, le gain est compté sur le jour du retour.
  [Pourquoi ne pas le lire sur le site](docs/adr/0003-stay-within-the-api.md) (en anglais).
- La première synchronisation charge les 30 derniers jours d'endorsements. Les plus anciens suivent, par petits lots.
- Nexus Mods actualise ses compteurs par lots : un téléchargement peut mettre du temps à apparaître.
- Sur les bureaux Linux sans zone de notification (GNOME sans extension), fermer la fenêtre quitte l'application au lieu
  de la garder en arrière-plan.
- L'API publique n'est pas versionnée : un changement côté Nexus Mods peut casser l'application jusqu'à sa mise à jour.

## Android

Téléchargez l’[APK Android 64 bits](https://github.com/LINDECKER-Charles/nexus-stats-desktop/releases/latest) sur votre téléphone (ARM64 ou x86-64).
Ouvrez le fichier pour l’installer. Pour les mises à jour, installez le nouvel APK par-dessus l’ancien.

Si votre PC est déjà associé, touchez le nuage sur l’écran d’accueil, puis **Ouvrir le site**.
Créez un nouveau code dans le même compte et collez-le sous cinq minutes dans **Associer cet appareil**.
Laissez l’application ouverte pendant le premier échange. Android peut suspendre les échanges en arrière-plan.

## Documentation et communauté

Le guide d'utilisation existe en français ; le reste est en anglais.

- **Utiliser** : [guide d'utilisation](docs/user-guide.fr.md) · [confidentialité](PRIVACY.md) · [aide](SUPPORT.md)
- **Participer** : [contribuer](CONTRIBUTING.md) · [guide de développement](docs/development.md) ·
  [code de conduite](CODE_OF_CONDUCT.md) · [gouvernance](GOVERNANCE.md)
- **Suivre** : [feuille de route](ROADMAP.md) · [journal des changements](CHANGELOG.md) ·
  [politique de sécurité](SECURITY.md)

Tout le reste est dans le [sommaire de la documentation](docs/README.md).

## Licence

[MIT](LICENSE). Les installeurs contiennent les mentions des logiciels tiers qu'ils embarquent.
