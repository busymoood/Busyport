# Reprise du portage de BusyGo vers Rust

**Prochaine action : ouvrir l’atelier de conception en français.** Vérifier
l’environnement, puis poser les premières questions sur les usages et les
priorités. Attendre la validation du plan avant de créer une crate Rust ou de
déplacer les fichiers du dépôt.

## Point de départ

Sur `dev/jfi`, la référence fonctionnelle est Busyport `v1.4.0` (`0ddee7a`).
L’objectif convenu est de porter la CLI hôte BusyGo en Rust et de rendre le
dépôt plus facile à maintenir. Aucun portage n’a encore été réalisé.

- `275f8f2` : les trois skills BeautifulRust sont disponibles dans
  `.opencode/skills/`. Utiliser `rust-best-practices` pour écrire le code,
  `rust-port` pour préparer les tests de parité et `rust-review` pour la revue.
  Le guide de portage ne traite pas explicitement Bash : tester les effets
  observables de la CLI, y compris les arguments transmis à Docker.
- `e65235d` : le devcontainer du dépôt étend `rust-v1.4.0`, épinglée par
  digest. Les outils supplémentaires sont installés à la construction.
  Les images distribuées aux utilisateurs restent inchangées.

## Recréer et vérifier l’environnement

Après avoir sauvegardé le travail en cours, depuis la racine du dépôt **sur l’hôte** :

```sh
bash .devcontainer/up.sh --remove-existing-container
devcontainer exec --workspace-folder . zsh
```

Le profil Rust utilise `devbox-rust-home` et `devbox-rust-docker`. Les sessions
OpenCode et identifiants Docker du profil standard restent dans `devbox-home`
et `devbox-docker`. Aucun volume n’a été migré. Si la session précédente
n’apparaît pas, ouvrir une nouvelle session et demander :

> Lis `.opencode/busygo-rust.md` et commence l’atelier de conception.

Dans le nouveau conteneur, vérifier `git status -sb`, `rustup show`,
`cargo --version`, `cargo clippy --version`, `docker version` et `docker buildx version`.
Si un ancien volume `devbox-rust-toolchains` masque les outils de couverture,
vérifier `rustup component list --installed` et ajouter `llvm-tools-preview`
avec `rustup component add llvm-tools-preview` si nécessaire.

L’image a été construite et testée sur ARM64 : ShellCheck sur l’installateur,
formatage, Clippy, Nextest et couverture hors ligne sur une crate temporaire.
Le manifeste AMD64 a été vérifié. Le démarrage complet via Dev Containers et
l’exécution native AMD64 restent à vérifier.

## Préparer les questions

Lire `script/busygo.sh`, `script/install.sh`, `script/README.md` et les tests
`script/test-busygo-*.sh`. Vérifier les profils et les tags dans `Dockerfile`
et `.github/workflows/publish.yml` : certaines descriptions de `AGENTS.md`
datent du profil IDE seul.

Utiliser l’outil de questions par petits groupes. Expliquer les compromis,
proposer un choix recommandé et adapter la suite aux réponses. À chaque étape,
résumer les décisions et les points ouverts.

1. **Vision** : qui utilise BusyGo, sur quelles machines et pour quelles tâches ?
   Quels irritants résoudre en premier ? Quelles ruptures sont acceptables ?
2. **CLI** : nom, commandes, raccourcis, sorties pour les scripts, codes de
   retour, interactions sans terminal. Reporter ou inclure `doctor` et `list` ?
3. **Rust** : une crate ou un workspace, dépendances, version minimale, erreurs.
4. **Profils** : IDE, Rust, Notes, profils personnalisés, valeurs par défaut.
5. **Docker** : CLI ou API, contextes, SSH, montages, verrouillage et restauration.
6. **Configuration** : fichiers actuels, variables `DEVBOX_*`, TOML éventuel,
   priorité des paramètres, chemins et secrets.
7. **Migration** : coexistence Bash/Rust, compatibilité, retour arrière,
   préservation des volumes, confirmations de `uninstall --all --purge`.
8. **Dépôt** : examiner `cli/`, `docker/`, `configs/`, `ai/`, `docs/` et
   `tests/`. Préserver les URL publiques d’installation lors des déplacements.
9. **Qualité** : tests communs aux deux CLI, Docker simulé puis isolé,
   Clippy, couverture, audit et revue. Éviter les ressources Docker personnelles.
10. **Distribution** : plateformes Linux, macOS et WSL, architectures,
    binaires précompilés, vérification des téléchargements et mises à jour.
11. **CI et versions** : tests de PR, publication des images et de la CLI,
    calendrier et compatibilité des versions.
12. **Plan** : proposer des lots avec critères d’acceptation, tests et messages
    de commit. Faire valider le périmètre avant l’implémentation.

## Méthode de travail

Conserver des commits atomiques en anglais, au format Conventional Commits.
Séparer les déplacements des changements fonctionnels. Vérifier chaque commit,
garder BusyGo Bash utilisable jusqu’à la validation de la parité et demander
l’accord de l’utilisateur avant tout push.

Piste à discuter : couvrir le comportement existant, réorganiser le dépôt
progressivement, porter les commandes par groupes, puis basculer l’installateur.
Les petits scripts système peuvent rester en Bash, les actions IA en Python et
Neovim en Lua. Le choix de TOML, de l’API Docker, de l’arborescence et d’une
éventuelle version majeure reste ouvert.
