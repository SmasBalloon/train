# Rainhill

Jeu incrémental de réseau ferroviaire **dans le terminal**, de 1825 à demain.

Tu démarres avec une ligne, une locomotive et 50 €, à l'aube du chemin de fer :
choisis ton pays (la Stockton & Darlington au Royaume-Uni, Saint-Étienne –
Andrézieux en France, Nuremberg – Fürth en Allemagne, Barcelone – Mataró en
Espagne ou Saint-Pétersbourg – Tsarskoïe Selo en Russie). Recrute un conducteur, transporte des voyageurs,
finance la recherche, construis de nouvelles lignes à travers le monde et
traverse les époques, de la vapeur jusqu'aux trains du futur.

## Installation

| Système                | Commande                                        |
|------------------------|-------------------------------------------------|
| macOS, Linux (Homebrew) | `brew tap smasballoon/rainhill https://github.com/SmasBalloon/train`<br>`brew install smasballoon/rainhill/rainhill` |
| Windows (Scoop)        | `scoop bucket add rainhill https://github.com/SmasBalloon/train`<br>`scoop install rainhill/rainhill` |
| Arch Linux (AUR)       | `yay -S rainhill-bin`                           |
| Toute plateforme, avec Rust | `cargo install rainhill`                   |

On peut aussi télécharger l'archive de son système sur la page des
[releases](https://github.com/SmasBalloon/train/releases), la décompresser et
lancer `rail`. Sous macOS, une archive téléchargée par le navigateur est
bloquée par Gatekeeper : `xattr -d com.apple.quarantine rail` la débloque.

Le jeu se lance avec la commande `rail`.

Depuis les sources (Rust 1.89 ou plus récent) : `cargo install --path .`, ou
`cargo run --release` pour jouer sans installer.

## Lancer une partie

```sh
rail              # interface interactive (carte du réseau)
rail --new        # recommence une partie (l'ancienne est gardée en save.dat.bak)
```

| Commande        | Effet                                                        |
|-----------------|--------------------------------------------------------------|
| `rail map`      | carte du réseau en direct, trains animés                     |
| `rail board`    | tableau des départs et arrivées, façon gare                  |
| `rail fleet`    | ouvre directement la flotte                                  |
| `rail research` | ouvre directement la liste des recherches                    |
| `rail upgrade`  | ouvre directement les améliorations du réseau                |
| `rail status`   | une ligne d'état (argent, trains en route, revenu) pour un prompt ou tmux |

Options d'affichage : `--ascii` (sans caractères Unicode), `--no-color`
(la variable `NO_COLOR` est aussi respectée), `--colorblind` (palette adaptée
au daltonisme), `--no-anim` (pas d'animation de transition, pour cette fois).

### Animation de transition

Quand tu ouvres une fenêtre depuis la carte ou que tu changes d'écran, la
locomotive D51 de [`sl`](https://github.com/mtoyoda/sl) traverse le terminal en
crachant sa fumée. N'importe quelle touche l'interrompt (et agit normalement).
`S` (majuscule) l'active ou la coupe ; le choix est retenu dans
`settings.json`, à côté de la sauvegarde.

Si la partie est déjà ouverte dans une autre fenêtre, `rail` l'ouvre en
**lecture seule**.

### Absence

Le jeu avance aussi quand il est fermé : à la réouverture, l'absence est
rattrapée (jusqu'à 8 h réelles, à 30 % d'efficacité par défaut) et un résumé
s'affiche. Une seconde réelle vaut une minute de jeu.

Une partie laissée ouverte sans y toucher (ni clavier ni souris) pendant
30 minutes passe **inactive** : les recettes des trajets tombent à 30 %
jusqu'à la prochaine action.

## Commandes

| Touche                    | Action                                                    |
|---------------------------|-----------------------------------------------------------|
| `d`, Entrée               | donner le départ au train sélectionné                     |
| Espace                    | donner le départ à tous les trains prêts                  |
| Tab                       | sélectionner le train suivant                             |
| `a`                       | dépôt : acheter des locomotives (gauche/droite : quantité) |
| `v`                       | flotte : revendre, remplacer une machine                  |
| `s`                       | équipages : recruter, affecter au train sélectionné       |
| `i`                       | formations : programmer une session, inscrire des équipiers |
| `r`                       | bureau d'études : les recherches faites sont groupées en bas |
| `n`                       | réseau : concessions, lignes à construire                 |
| `e`                       | époques : conditions pour passer à la suivante            |
| `u`                       | améliorations du réseau entier (rails, caténaire…)       |
| `/`                       | dans une fenêtre à liste : filtrer par nom (Échap efface) |
| `c`                       | combustibles : stocks et cours du jour                    |
| `t`                       | tarifs et horaires, satisfaction des clientèles           |
| `a` (dans `t` ou `u`)     | appliquer le réglage choisi, ou tout poser, sur le réseau |
| `g`                       | services : automatiser réparations, achats, horaires      |
| `o`                       | compagnie : nationaliser, bonus permanents                |
| `m`                       | remettre la voie à neuf                                   |
| `b`                       | tableau des départs et arrivées                           |
| `f`                       | suivre le train sélectionné                               |
| `+` / `-`, molette        | zoomer, dézoomer                                          |
| Flèches, `hjkl`, glisser  | déplacer la carte                                         |
| `0`                       | recadrer la ligne courante                                |
| `1` / `2` / `3`           | vue gare, pays, continent                                 |
| `p`                       | pause                                                     |
| `S`                       | activer ou couper l'animation de la locomotive            |
| `?`                       | aide                                                      |
| `q`, Échap                | quitter (la partie est sauvegardée)                       |

## Mécaniques

### Équipages

Un train **ne part jamais sans conducteur**, et n'a **jamais plus d'un**
conducteur ni plus d'un contrôleur.
Ouvre les équipages (`s`) et embauche dans l'onglet Recrutement : conducteur
comme contrôleur, la recrue prend aussitôt un train qui n'a personne à ce
poste (le train sélectionné d'abord), ou attend en réserve si tous sont
pourvus. Les trains neufs reçoivent les conducteurs et les contrôleurs de la
réserve, et l'équipage d'un train revendu reprend un poste vide ailleurs. La
prime du tout premier conducteur est offerte, pour pouvoir démarrer. Si aucun
candidat ne convient, `r` en fait venir de nouveaux aussitôt contre 20 % de la
trésorerie, et relance le compte à rebours.

Pour changer d'équipier, sélectionne le train, puis Entrée sur un employé
dans l'onglet Employés : le titulaire du poste retourne en réserve. Entrée une
seconde fois renvoie l'équipier en réserve.

- **Conducteur** : conduite (accélération et freinage), économie (consommation),
  douceur (usure de la voie).
- **Contrôleur** (facultatif, mais un train sans contrôleur désigné roule sans
  bonus) : accueil (confort), contrôle (recettes), embarquement (vitesse de
  montée des voyageurs).

Les compétences, notées sur cinq étoiles, progressent avec les kilomètres
parcourus. Un équipier mieux noté demande un meilleur salaire, payé même en
réserve.

### Formations

Dans la fenêtre des formations (`i`, ou `f` depuis les équipages) :

1. `n` **programme** une session : un métier, une compétence. Elle commence
   6 h de jeu plus tard et dure 8 h.
2. Entrée sur la session ouvre les **inscriptions** : jusqu'à **5 équipiers**,
   payés à l'inscription (plus le niveau est haut, plus c'est cher). On peut
   se désinscrire ou annuler (`x`) jusqu'au début : tout est remboursé.
3. À la fin, chaque inscrit gagne +10 % dans la compétence, avec **10 % de
   risque de ne rien retenir**.

Les inscrits sont absents pendant la session : un conducteur en formation
laisse son train à quai.

### Tarifs et horaires

`t` règle, sur la **ligne courante**, le prix des billets (de -50 % à +100 %)
et l'arrêt prévu en gare, avec la satisfaction de chaque clientèle en face.

`a` **applique le réglage choisi à tout le réseau** : toutes les lignes
construites prennent la valeur de la ligne courante, et les lignes encore en
projet aussi, pour qu'une ligne ouverte plus tard démarre au tarif de la
maison. La fenêtre indique combien de lignes en service sont déjà à ce
réglage, pour savoir s'il reste du réseau à aligner.

### Flotte

- `x` revend un train. À quai, la vente est immédiate. En route, elle est
  **programmée pour son arrivée** ; appuyer de nouveau sur `x` l'annule.
- `r` **remplace la machine** sans passer par la revente : le train garde sa
  ligne, son numéro et son équipage, et on paie le prix de la nouvelle machine
  moins la reprise de l'ancienne. Si le train roule, le remplacement se fait à
  son arrivée (payé à la commande, remboursé en cas d'annulation).

### Nationalisation et prestige

La fenêtre Compagnie (`o`) propose de **nationaliser** : l'État rachète le
réseau, la partie repart de 1825, et les points de prestige comme les bonus
permanents restent pour toujours.

La nationalisation n'est possible qu'une fois **tout l'arbre de recherche
terminé** — c'est le seul objectif obligatoire, et il vaut 1 point. Quatre
autres objectifs vérifient que la partie a été menée au bout et ajoutent
chacun 1 point, à condition d'être atteints **au moment** de la
nationalisation :

| Objectif                           | Condition                                                             |
| ---------------------------------- | --------------------------------------------------------------------- |
| Arbre de recherche terminé         | toutes les recherches (**obligatoire**)                               |
| Réseau entièrement amélioré        | chaque amélioration posée sur toutes les lignes construites           |
| Concessions dans tous les pays     | une concession dans chacun des pays de la carte                       |
| Tous les services engagés          | tout le personnel d'automatisation au service de la compagnie         |
| Collection complète de machines    | chaque modèle du catalogue a figuré au moins une fois dans la flotte  |

La fenêtre liste l'avancement de chaque objectif (`✓` ou le compte en cours) et
le total gagné sur le maximum possible ; la confirmation rappelle les points
qui seraient laissés derrière. Nationaliser trop tôt ne fait perdre que les
points des objectifs non atteints : la porte reste ouverte pour les aller
chercher d'abord.

### Et aussi

Recherche, époques historiques, concessions dans plusieurs pays (écartements
différents), améliorations de voie, marché des combustibles, catégories de
voyageurs et satisfaction, événements historiques à trancher et services
d'automatisation.

## Sauvegarde et mods

La partie est enregistrée dans le dossier de données de l'utilisateur
(`~/.local/share/rainhill/save.dat` sous Linux). La variable
`RAINHILL_DATA_DIR` permet d'en choisir un autre.

La sauvegarde est chiffrée (ChaCha20-Poly1305) : elle ne se lit pas et ne se
retouche pas à la main, et un fichier modifié est refusé au chargement. La clé
étant dans le programme, c'est une protection contre la triche ordinaire, pas
contre quelqu'un qui lit le code source.

Les parties de la version de développement (`save.json`) ne sont pas reprises :
la première version officielle repart de zéro.

Toutes les règles du jeu sont dans les fichiers TOML de [`data/`](data/),
embarqués dans le binaire. Pour les modifier sans recompiler, place des
fichiers du même nom dans le sous-dossier `mods/` du dossier de données :

- `balance.toml` et `crew.toml` se surchargent **clé par clé** ;
- les listes (locomotives, recherches, pays…) **remplacent ou ajoutent** les
  entrées qui portent le même identifiant ;
- `world.txt` (le fond de carte) se remplace **en entier**.

Les positions sont géographiques : une gare a des coordonnées
`coord = [longitude, latitude]`, et un pays un `iso` (code ADM0_A3 de Natural
Earth : `GBR`, `FRA`…) qui colore son territoire. Pour un pays hors de l'Europe
fournie, régénère le fond de carte avec `tools/world.py` en élargissant sa zone.

Les données sont validées au chargement : une erreur indique le fichier et la
valeur en cause.

## Développement

```sh
cargo test
cargo clippy --all-targets
cargo fmt
```

La simulation (`src/sim/`) est pure et déterministe : elle ne touche ni au
terminal, ni au disque, ni à l'horloge. L'interface (`src/ui/`) repose sur
[ratatui](https://ratatui.rs).

Pour proposer une amélioration, lis [`CONTRIBUTING.md`](CONTRIBUTING.md) :
vérifications à lancer, format des commits, et signature `git commit -s`.

## Licence

Rainhill est distribué sous la **Rainhill Terminal License 1.0** (voir
[`LICENSE`](LICENSE)). En résumé :

- tu peux utiliser, copier, modifier et redistribuer le jeu, gratuitement ;
- le jeu et toute version dérivée doivent **rester des applications terminal** :
  pas de version graphique, web ou mobile, et pas de réutilisation du code ou
  des données dans un programme qui en a une, sans accord écrit de l'auteur ;
- la mention de copyright et la licence doivent accompagner toute copie.

Ce résumé n'a pas de valeur juridique : seul le texte de `LICENSE` fait foi.

La carte est dessinée à partir des données de
[Natural Earth](https://www.naturalearthdata.com) (domaine public), converties
par `tools/world.py`.

L'animation de transition reprend les dessins et le mouvement de la fumée de
`sl` : Copyright 1993,1998,2014 Toyoda Masashi (mtoyoda@acm.org). « Everyone
is permitted to do anything on this program including copying, modifying, and
improving, unless you try to pretend that you wrote it. »
