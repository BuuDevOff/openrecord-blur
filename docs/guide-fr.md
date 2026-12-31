# OR Blur : guide

Ajoutez l'effet à n'importe quelle source : un écran, une fenêtre, un jeu, une
caméra, une image. Prenez un préréglage, ou choisissez les réglages vous-même.

## Les sortes de flou

| Type | Sorte | Ce qu'elle fait |
|---|---|---|
| Flou ou pixels | Gaussien | Le flou doux habituel. |
| | Boîte | Chaque point est la moyenne d'un carré. Plus dur que le gaussien. |
| | Dual Kawase | Un flou doux fait de quelques points à plusieurs tailles. Proche du gaussien, et le même que lui sous 5 pixels. Il n'est pas plus rapide ici. |
| | Pixels | Des blocs d'une seule couleur. Un bloc est deux fois plus large que l'intensité. |
| Mouvement | Dans une direction | Comme si l'image défilait. L'angle tourne la direction : 0 est horizontal, 90 vertical. |
| | Zoom | Comme si l'image venait vers vous, autour du centre. |
| | Radial (rotation) | Comme si l'image tournait autour du centre. |

**Intensité** va de 0 à 100. C'est la largeur du flou en pixels, pour une image
de 1080 lignes au plus. Une image plus grande en reçoit plus, en proportion : 60 a
le même aspect en 1080p et en 4K. Une même intensité donne à peu près la même
douceur avec chaque sorte.

**Centre** est le milieu du zoom et de la rotation, et le milieu de la zone.

## Flouter une partie seulement

Activez **Seulement une zone**, puis réglez son centre, sa largeur et sa hauteur,
en parties de la source.

- **Forme** va du rectangle (0) à la pilule (50), puis à l'ellipse (100).
- **Bord doux** efface le flou peu à peu *autour* de la zone. Ce qui est dans la
  zone reste entièrement flouté.
- **Flouter hors de la zone ou du masque** garde la zone nette et floute le reste.

**Masque** prend une image à vous, étirée sur la source : le blanc est flouté, le
noir ne l'est pas, le gris est entre les deux. Avec une zone en plus, seul ce qui
est dans les deux est flouté.

## Au-delà des bords

Les bords de la source restent droits par défaut. **Au-delà des bords** ajoute de
la place transparente autour de la source, où le flou peut aller. Environ deux
fois et demie l'intensité suffit pour un flou gaussien en 1080p.

## Teinte

Une couleur posée sur le flou. Sa transparence dit combien. Du blanc à 20 % sur
un flou donne du verre dépoli.

## Cacher vraiment quelque chose

Un flou n'est pas un cadenas. Certains flous se défont, à l'œil ou avec un
programme :

| Sorte | Pour cacher du texte |
|---|---|
| Gaussien, avec une intensité d'au moins deux fois et demie la hauteur des lettres | Oui. Le préréglage **Confidentialité** est un flou gaussien de 100 : utilisez-le pour des lettres de 40 pixels de haut au plus en 1080p. |
| Gaussien, plus faible | Pas contre un programme. Vers la hauteur des lettres, personne ne peut les lire, mais un programme qui connaît la police peut encore comparer ses essais. Bien plus faible, les lettres elles-mêmes peuvent être retrouvées. |
| Boîte ou dual Kawase | Pas pour un secret. Ils cachent un texte à l'œil, mais en laissent plus que le gaussien. |
| Pixels | Non. Un programme peut essayer tous les textes jusqu'à obtenir les mêmes blocs, et une image qui bouge en dit plus. |
| Dans une direction, zoom, rotation | Non. Chacun garde ce qui est le long de son mouvement. |

Et gardez en tête :

- Réglez la **Teinte** comme vous voulez, mais gardez la zone plus grande que ce
  que vous cachez. La longueur d'un texte et ses couleurs se devinent encore.
- Ne cachez rien avec un masque qui contient du gris : le gris laisse passer une
  partie de la source.
- Si le flou ne peut pas tourner, OpenRecord ne montre pas la source du tout, plutôt
  que de la montrer nette. C'est le cas là où OpenRecord ne fait pas tourner les
  effets, comme sous Linux et macOS pour l'instant, pendant que l'effet se prépare,
  quand il est trop lent pour la carte graphique, et quand le plugin est arrêté. Il en
  va ainsi de tous les flous, même de ceux qui ne cachent rien. Une source dont vous
  retirez ou coupez le filtre est montrée nette. Regardez votre image avant de passer
  en direct.
- Pour un mot de passe, un numéro de carte ou une clé, ne floutez pas : couvrez
  avec une image ou une couleur opaque, ou ne montrez pas la fenêtre du tout.
