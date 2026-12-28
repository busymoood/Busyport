# Busyport — Your terminal. Everywhere.

Brief de production · 20 secondes · Texte à l’écran en anglais · Sans voix off

**Objectif :** à 5 secondes, le spectateur sait que Busyport fournit un
environnement de développement dans Docker. À 20 secondes, il sait où trouver
l’installation, quelles commandes lancer et à quoi ressemble son espace de travail.

Ce document prépare la réalisation. Le scénario et les formats sont proposés ;
le rendu Bloodshot reste à tester.

## Reprendre dans un autre worktree

Si ce fichier est déjà présent dans le nouveau worktree, passer directement au
prototype. Sinon, depuis la racine du worktree d’origine, copier le brief dans
le worktree déjà créé en adaptant le chemin :

```sh
dest=../busyport-video
mkdir -p "$dest/video"
cp -i video/storyboard.md "$dest/video/"
```

Un nouveau worktree ne reprend pas automatiquement les fichiers non commités.
Pour démarrer la réalisation avec un agent, lui donner cette consigne :

> Lis `video/storyboard.md`, puis vérifie les commandes dans `README.md`.
> Commence par tester Bloodshot sur la machine de rendu. Réalise le prototype
> de trois secondes décrit dans le brief et vérifie la lisibilité du terminal
> avant de produire le film complet. Documente les commandes de rendu testées.

## Scénario minuté

Le curseur sert de fil conducteur : il écrit l’accroche, devient le soulignement
du logo, puis revient dans le terminal. Chaque pression sur Entrée déclenche
un changement visible. Garder les commandes immobiles pendant leur lecture.

| Temps | Texte à l’écran | Image et mouvement | Son |
| --- | --- | --- | --- |
| 0–2 s | **New machine?** | Un curseur orange clignote sur fond sombre, puis écrit la question en grand. | Quelques frappes sèches. |
| 2–4 s | **Same setup.** | Des fenêtres de configuration se superposent. Sur Entrée, elles se replient en un seul terminal. | Frappes de plus en plus rapprochées, puis un clic. |
| 4–6 s | **Busyport** · **Your dev environment. In Docker.** | Le logo et la phrase apparaissent ensemble dès la coupe. Le curseur souligne « Docker ». | Impact bref, puis silence. |
| 6–9 s | **Ready to code.** | Autour du terminal, faire apparaître les outils par paires : Neovim et tmux, Zsh et Lazygit, OpenCode et Codex CLI. Laisser les noms visibles ensemble. | Trois impulsions légères. |
| 9–13 s | **01. Install BusyGo** · **Docker required** | Zoom sur la section Install du README. Copier la commande, la coller en bloc dans le terminal hôte et valider. Garder le texte lisible. | Clic, collage, Entrée. |
| 13–16 s | **02. Start your workspace** | Afficher `busygo start`, le choix du dossier de projets au premier lancement, puis `busygo shell`. Signaler l’accéléré du téléchargement. | Deux validations distinctes. |
| 16–18 s | **03. Code.** | Depuis `/workspace`, ouvrir un projet dans Neovim. Un volet tmux révèle Lazygit à côté du code. | Claquement discret à l’ouverture du volet. |
| 18–20 s | **Busyport. Your terminal. Everywhere.** | Recul rapide, puis plan fixe sur le logo et `github.com/busymoood/Busyport`. Laisser le lien affiché jusqu’à la dernière image. | Dernier clic, puis silence. |

Si le premier lancement est trop rapide à lire, raccourcir le défilé des outils
de 6–9 s et donner ce temps aux commandes. La démonstration doit rester
compréhensible sans le son.

## Commandes et contenu à montrer

Vérifier le [README](../README.md#install) et le [guide d’installation](../docs/installation.md)
avant la capture. Busyport est l’environnement ; BusyGo est la commande qui le
pilote depuis la machine hôte. Démarrer Docker au préalable.

**Sur l’hôte**, copier la commande officielle depuis le README :

```sh
curl -fsSL https://github.com/busymoood/Busyport/releases/latest/download/install.sh | sh
```

Si l’installateur le demande, ajouter `~/.local/bin` au `PATH` en suivant
ses indications. Puis, toujours sur l’hôte :

```sh
busygo start
busygo shell
```

Au premier `busygo start`, choisir un dossier de projets de démonstration.
Après `busygo shell`, ce dossier est accessible sous `/workspace`. Les
modifications y affectent les fichiers de l’hôte. Utiliser un projet fictif,
sans identifiants, historique de commandes personnel ni secrets.

Présenter l’ouverture de Neovim, tmux et Lazygit comme des actions de
l’utilisateur. Reprendre les invites et sorties d’une session vérifiée.
Le script de rendu doit pouvoir rejouer la scène sans installer BusyGo ni
lancer Docker à chaque export.

**Description à publier avec la vidéo :**

> Busyport brings Neovim, tmux, Zsh, Lazygit, OpenCode and Codex CLI into one
> Docker workspace. Start Docker, install BusyGo, then run `busygo start`
> and `busygo shell`. Copy the install command here:
> https://github.com/busymoood/Busyport#install

## Direction artistique

- Utiliser le [logo du dépôt](../assets/img/logo.png) et la palette de
  [site/styles.css](../site/styles.css) : fond `#130a15`, terminal `#1d1121`,
  surface surélevée `#26162b`, texte `#fff2ec`, curseur `#ff984b`,
  accent `#ff573f`.
- Typographie sans sérif pour les accroches, monospace pour les commandes.
  Vérifier les polices disponibles et leurs licences sur la machine de rendu.
- Références de rythme : présentations produit de Linear, Vercel et Raycast.
  Privilégier les coupes franches, les mouvements courts et les pauses de lecture.
- Garder le terminal de face pendant les commandes. Pour le format vertical,
  adapter la composition et laisser la ligne se replier visuellement sans
  modifier la commande. Montrer clairement où la copier.
- Bruitages courts et synchronisés. Pas de musique ni de voix off prévues
  pour la première version.

## Réalisation avec Bloodshot

Outil visé : [anomalyco/bloodshot](https://github.com/anomalyco/bloodshot),
studio d’animation programmable en Blood. Utiliser ses fonctions 2D pour les
titres, les fenêtres, les masques, les mouvements de caméra et le montage.
Consulter les [exemples de films](https://github.com/anomalyco/bloodshot/blob/dev/docs/films.md),
en particulier `copper_relay` pour la synchronisation image/son.

### 1. Valider la machine de rendu

Lors de la préparation du brief, l’environnement était sous Linux ARM64,
sans `bloodshot`, `blood` ni `ffmpeg` dans le `PATH`. La documentation
consultée ciblait surtout macOS Apple Silicon et Linux x86_64. Vérifier
le support actuel, les dépendances et les pilotes avant toute installation.
Si Linux ARM64 reste incompatible, prévoir une machine compatible pour le rendu.

```sh
uname -sm
command -v bloodshot
command -v blood
command -v ffmpeg
```

Choisir une révision de Bloodshot, relever la version de Blood associée et
suivre les instructions de cette révision pour compiler et rendre un exemple.
Consigner les versions et les commandes qui fonctionnent dans `video/README.md`.

### 2. Prototype de trois secondes

Animer le logo pendant une seconde, puis le transformer en terminal affichant
la longue commande d’installation pendant deux secondes. Ajouter un bruit de
validation. Exporter un court MP4 et vérifier à taille réelle :

- le logo reste net et les caractères de l’URL sont intacts ;
- le texte tient dans le cadre horizontal et dans un essai vertical ;
- le clic tombe sur la validation et le fichier se lit correctement.

### 3. Film complet

Construire les scènes sur une chronologie commune. Centraliser les textes,
commandes, couleurs et durées pour faciliter les mises à jour. Préparer des
images fixes aux changements de scène, puis visionner un premier montage
sans son avant de finaliser les bruitages.

Organisation proposée, à adapter aux conventions de la version de Bloodshot :

```text
video/
├── storyboard.md
├── README.md           # versions et procédure de rendu vérifiée
├── assets/             # captures et ressources propres à la vidéo
├── src/
│   ├── main.blood      # chronologie, formats et paramètres communs
│   ├── intro.blood
│   ├── install.blood
│   ├── workspace.blood
│   └── outro.blood
└── render.sh           # point d’entrée reproductible
```

Réutiliser le logo existant. Garder les rendus intermédiaires hors de Git.

### 4. Livrables et validation

| Priorité | Format | Destination |
| --- | --- | --- |
| 1 | MP4 H.264, 1920 × 1080, 60 i/s, 20 s | Site et YouTube |
| 2 | MP4 H.264, 1080 × 1920, 60 i/s, 20 s | Shorts, Reels, TikTok |
| 3 | GIF court, muet, en boucle | README GitHub |

- [ ] Montrer les cinq premières secondes à une personne qui découvre Busyport : peut-elle expliquer son rôle ?
- [ ] Vérifier les commandes caractère par caractère avec le README à jour.
- [ ] Vérifier que le prérequis Docker, le choix du dossier et l’accéléré sont visibles.
- [ ] Relire le lien final sur téléphone et sur ordinateur.
- [ ] Visionner chaque MP4 en entier, avec et sans son, puis vérifier la boucle du GIF.
- [ ] Confirmer qu’un autre worktree peut reproduire le rendu avec les instructions fournies.
