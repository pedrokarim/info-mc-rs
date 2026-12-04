# DA MCInfo : Anthracite et or

Direction visuelle du site depuis décembre 2026. Elle reprend l’interface du jeu (boutons en
relief, cases d’inventaire, liste multijoueur) sur un fond anthracite, avec l’or pour seul
accent. Les jetons vivent dans `src/app.css` ; ce fichier dit comment s’en servir.

## Thèmes

Deux thèmes, sombre par défaut, clair au choix. Le bouton de l’en-tête bascule
`data-theme` sur `<html>` et garde le choix dans le navigateur. Chaque couleur passe par un jeton
défini dans les deux thèmes : aucune valeur écrite en dur dans un composant, sauf ce qui imite le
jeu (`--mc-list`, `--mc-slot`), identique dans les deux thèmes.

## Couleurs

| Rôle | Jetons |
|---|---|
| Fond de page et quadrillage | `--bg`, `--grid-line` |
| Surfaces | `--panel`, `--raised`, `--sunken`, `--field`, `--hover` |
| Bords et séparateurs | `--edge`, `--divider` |
| Texte | `--ink-strong` (titres), `--ink`, `--muted`, `--faint` |
| Boutons | `--btn`, `--btn-hover`, `--btn-ink`, reliefs `--btn-hi` et `--btn-lo` |
| Accent or | `--accent` (texte), `--accent-btn` et `--accent-btn-hover` (bouton principal), `--selected` |
| États | `--ok`, `--warn`, `--bad`, `--info` |
| Raretés des capes | `--rarity-common`, `--rarity-uncommon`, `--rarity-rare`, `--rarity-epic` |

L’or ne sert qu’aux actions principales, à l’élément actif d’un groupe et aux liens qu’on doit
voir. En thème clair, `--accent` est un brun doré : l’or vif n’atteint pas le contraste sur fond
clair.

## Fond

Aucune page n’a de fond uni.

- Tout le site porte le quadrillage de 32 px du canevas de Menu Forge (`body`, jeton
  `--grid-line`).
- Les pages intérieures ont en plus, sous l’en-tête, une scène du jeu fondue vers la gauche et
  vers le bas, avec une lueur dorée (`.page-scene`, posé par `+layout.svelte`). Crépuscule en
  sombre, jour en clair (`--backdrop-scene`, `--backdrop-opacity`, `--backdrop-glow`). La scène
  disparaît sous 760 px, la lueur reste.
- Pas de scène sur l’accueil, qui a sa propre image en tête, ni sur l’admin et les pages
  d’erreur.

Le texte ne se pose jamais directement sur la grille ou la scène : il vit dans un `.panel` ou
dans la colonne de la page, dont le fond est plein là où il le faut.

## Relief

Les volumes imitent les blocs du jeu, par des ombres internes de 2 px :
`--bevel-raised` (bouton), `--bevel-pressed` (bouton enfoncé ou actif), `--bevel-panel`
(panneau), `--bevel-sunken` (champ, zone creuse), `--bevel-accent` (bouton or), `--bevel-slot`
(case d’inventaire). Pas d’ombre floue, pas de coins arrondis, pas de barre colorée décorative
autour d’un bloc.

## Typographie

- `--font-ui` (Atkinson Hyperlegible) pour tout le texte.
- `--font-display` (Pixelify Sans) pour les titres de page et de section.
- `--font-mc` (police Minecraft) seulement pour ce qui s’affiche dans le jeu : MOTD, noms,
  aperçus de commandes.
- `--font-code` seulement pour du vrai code : URL d’API, exemples curl, commandes à copier.

Étiquettes en casse normale, jamais en capitales espacées. Typographie française dans tous les
textes : guillemets « », espace insécable avant `: ; ! ? %`, apostrophe ’.

## Espacement et mise en page

Une seule échelle : `--s1` 4 px, `--s2` 8 px, `--s3` 16 px, `--s4` 24 px, `--s5` 32 px,
`--s6` 48 px, `--s7` 72 px. La colonne de page fait `--page` (1 180 px au plus). Grilles en
`minmax(0, 1fr)`, `min-width: 0` sur les enfants de flex et de grille qui tronquent du texte.

Largeurs vérifiées : 390, 1 024 et 1 440 px, dans les deux thèmes.

## Composants de base

Classes globales de `app.css` :

- `.page`, `.page-section` : colonne et rythme vertical d’une page.
- `.panel`, `.sunken` : surfaces en relief et en creux.
- `.btn`, `.btn-primary`, `.btn-sm`, `.btn-icon`, `.seg` (groupe de boutons dont un est actif,
  `aria-pressed`).
- `.input`, `.label`, `.tool-panel` (bloc de réglages d’un outil).
- `.crumbs` : fil d’Ariane.

Composants Svelte : `PageHeader` (titre, fil d’Ariane et chapeau de chaque page intérieure),
`McServerRow` (ligne de serveur de la liste multijoueur), `SkinGrid`, `CapeCard`, `Modal`,
`CopyButton`, `Icon`, et `Select`, la liste déroulante à utiliser partout à la place d’un
`<select>` natif (bouton aux hauteurs de `.btn`, liste dessinée comme un panneau, clavier complet).

## Icônes et images

- Les icônes viennent de Pixelarticons, par `Icon.svelte`, et jamais de Lucide.
- Les images d’outils et les scènes viennent du jeu ou sont dessinées en pixel art au même
  grain ; aucune image générée posée telle quelle.

## Pages

- Accueil : scène en tête avec la recherche, serveurs les plus consultés, joueurs vus
  récemment, capes, outils, API, puis Menu Forge et MC-RS.
- Pages de liste (serveurs, joueurs, capes, outils) : `PageHeader`, puis le contenu.
- Pages de détail (serveur, joueur) : pas de grande image en tête ; l’en-tête montre l’objet
  lui-même (icône et MOTD du serveur, rendu du skin).
- Outils : réglages à gauche, résultat au centre, sorties à copier ou à télécharger à droite.
