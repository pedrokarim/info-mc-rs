/** Les serveurs proposés sur la page Serveurs, par genre. Leur état est relevé à chaque visite. */
export interface ServerGroup {
  title: string;
  servers: { name: string; address: string }[];
}

export const SERVER_GROUPS: ServerGroup[] = [
  {
    title: 'Réseaux de mini-jeux',
    servers: [
      { name: 'Hypixel', address: 'play.hypixel.net' },
      { name: 'CubeCraft', address: 'play.cubecraft.net' },
      { name: 'Mineplex', address: 'us.mineplex.com' },
      { name: 'The Hive (Bedrock)', address: 'geo.hivebedrock.network' },
    ],
  },
  {
    title: 'Survie et aventure',
    servers: [
      { name: 'Wynncraft', address: 'play.wynncraft.com' },
      { name: 'EarthMC', address: 'play.earthmc.net' },
      { name: '2b2t', address: '2b2t.org' },
      { name: 'Minehut', address: 'minehut.com' },
    ],
  },
  {
    title: 'Serveurs français',
    servers: [
      { name: 'Epicube', address: 'play.epicube.fr' },
      { name: 'FunCraft', address: 'play.funcraft.net' },
      { name: 'Minestrator', address: 'play.minestrator.com' },
      { name: 'Minefight', address: 'minefight.fr' },
    ],
  },
];
