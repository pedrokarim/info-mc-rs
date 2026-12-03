/** Les outils du site, dans l'ordre de la page Outils. L'accueil en reprend la liste. */
export interface ToolEntry {
  id: string;
  href: string;
  name: string;
  description: string;
  image: string;
  /** Titre de l'onglet et des aperçus de lien (sans « | MCInfo », ajouté par SEO). */
  seoTitle: string;
  seoDescription: string;
}

export const TOOLS: ToolEntry[] = [
  {
    id: 'motd-editor',
    href: '/tools/motd-editor',
    name: 'Éditeur de MOTD',
    description: 'Couleurs, dégradés et styles du message de ton serveur, exporté en codes §, en codes &, en JSON ou en MiniMessage.',
    image: '/images/ui/tool-motd-editor-v01.png',
    seoTitle: 'Éditeur de MOTD Minecraft',
    seoDescription: 'Écris le MOTD de ton serveur Minecraft Java ou Bedrock avec couleurs, dégradés et styles, vois-le comme dans la liste du jeu, puis copie-le en codes §, codes &, JSON ou MiniMessage.',
  },
  {
    id: 'skin-editor',
    href: '/tools/skin-editor',
    name: 'Éditeur de skin',
    description: 'Dessine ton skin pixel par pixel, avec l’aperçu 3D à côté. Import et export en PNG.',
    image: '/images/ui/tool-skin-editor-v01.png',
    seoTitle: 'Éditeur de skin Minecraft en ligne',
    seoDescription: 'Dessine ou retouche un skin Minecraft pixel par pixel, avec l’aperçu 3D à côté. Pars d’un fichier PNG, du skin d’un joueur ou d’une page blanche, et exporte le résultat en PNG.',
  },
  {
    id: 'cape-editor',
    href: '/tools/cape-editor',
    name: 'Éditeur de cape',
    description: 'Une cape au format OptiFine, à partir d’une cape officielle ou d’une page blanche, vue aussi en élytres.',
    image: '/images/ui/tool-cape-editor-v01.png',
    seoTitle: 'Éditeur de cape Minecraft',
    seoDescription: 'Dessine une cape au format OptiFine, à partir d’une cape officielle ou d’une page blanche, et vois-la en 3D sur le joueur, en cape ou en élytres.',
  },
  {
    id: 'cape-gallery',
    href: '/capes',
    name: 'Capes officielles',
    description: 'Les capes de Minecraft triées par date de sortie, avec le nombre de joueurs qui les portent.',
    image: '/images/ui/tool-cape-gallery-v01.png',
    seoTitle: 'Les capes officielles de Minecraft',
    seoDescription: 'Les capes officielles de Minecraft, avec leur date de sortie, la façon de les obtenir et le nombre de joueurs qui les portent.',
  },
  {
    id: 'nbt-viewer',
    href: '/tools/nbt-viewer',
    name: 'Lecteur NBT',
    description: 'Ouvre un fichier NBT : l’arbre de ses tags, et la structure en 3D quand c’en est une.',
    image: '/images/ui/tool-nbt-viewer-v01.png',
    seoTitle: 'Lecteur de fichiers NBT Minecraft',
    seoDescription: 'Ouvre un fichier .nbt, .schematic ou .dat de Minecraft : l’arbre de ses tags, et la structure en 3D quand le fichier en contient une.',
  },
  {
    id: 'seed-map',
    href: '/tools/seed-map',
    name: 'Carte de seed',
    description: 'Les biomes, les structures et les slime chunks d’un monde à partir de sa seed.',
    image: '/images/ui/tool-seed-map-v01.png',
    seoTitle: 'Carte de seed Minecraft',
    seoDescription: 'Entre la seed d’un monde Minecraft : biomes, structures et slime chunks sur une carte que tu peux parcourir et zoomer.',
  },
  {
    id: 'coordinate-calculator',
    href: '/tools/coordinate-calculator',
    name: 'Coordonnées',
    description: 'Overworld vers Nether et retour, numéro de chunk et de région, distance entre deux points.',
    image: '/images/ui/tool-coordinate-calculator-v01.png',
    seoTitle: 'Convertisseur de coordonnées Minecraft',
    seoDescription: 'Convertis des coordonnées de l’Overworld au Nether et retour, trouve le chunk et la région d’un bloc, et calcule la distance entre deux points.',
  },
  {
    id: 'tellraw-generator',
    href: '/tools/tellraw-generator',
    name: 'Générateur tellraw',
    description: 'Messages /tellraw, /title et /actionbar avec couleurs, dégradés et styles, pour un joueur ou tout le serveur.',
    image: '/images/ui/tool-tellraw-generator-v01.png',
    seoTitle: 'Générateur de commandes tellraw',
    seoDescription: 'Compose un message /tellraw, /title ou /actionbar avec couleurs, dégradés et styles, et copie la commande ou le JSON prêts pour le jeu.',
  },
  {
    id: 'banner-designer',
    href: '/tools/banner-designer',
    name: 'Bannières',
    description: 'Une bannière couche par couche, avec 37 motifs et 16 couleurs, puis sa commande /give.',
    image: '/images/ui/tool-banner-designer-v01.png',
    seoTitle: 'Créateur de bannières Minecraft',
    seoDescription: 'Compose une bannière Minecraft couche par couche, avec 37 motifs et 16 couleurs, et copie sa commande /give.',
  },
  {
    id: 'firework-designer',
    href: '/tools/firework-designer',
    name: 'Feux d’artifice',
    description: 'Forme, couleurs et effets d’une fusée, avec l’explosion animée et la commande /give.',
    image: '/images/ui/tool-firework-designer-v01.png',
    seoTitle: 'Créateur de feux d’artifice Minecraft',
    seoDescription: 'Choisis la forme, les couleurs et les effets d’une fusée Minecraft, regarde l’explosion animée et copie la commande /give.',
  },
  {
    id: 'enchantment-calculator',
    href: '/tools/enchantment-calculator',
    name: 'Enchantements',
    description: 'L’ordre d’enclume qui coûte le moins de niveaux, et l’alerte quand le jeu refuserait la fusion.',
    image: '/images/ui/tool-enchantment-calculator-v01.png',
    seoTitle: 'Calculateur d’enchantements Minecraft',
    seoDescription: 'Trouve l’ordre d’enclume qui coûte le moins de niveaux pour combiner tes enchantements, et vois quand le jeu refuserait la fusion.',
  },
  {
    id: 'command-generator',
    href: '/tools/command-generator',
    name: 'Générateur de commandes',
    description: '/give, /summon, /fill, /effect et d’autres, avec complétion des identifiants.',
    image: '/images/ui/tool-command-generator-v01.png',
    seoTitle: 'Générateur de commandes Minecraft',
    seoDescription: 'Construis des commandes /give, /summon, /fill, /effect et d’autres avec complétion des identifiants, puis copie-les.',
  },
];

export function toolById(id: string): ToolEntry {
  const tool = TOOLS.find((t) => t.id === id);
  if (!tool) throw new Error(`Outil inconnu : ${id}`);
  return tool;
}
