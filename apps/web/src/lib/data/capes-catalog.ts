import catalog from './capes.json';

export type CapeCategory = 'event' | 'ownership' | 'staff' | 'community' | 'personal';
export type CapeRarity = 'legendary' | 'rare' | 'uncommon' | 'common';

export interface CapeInfo {
  id: string;
  name: string;
  /** Identifiant de la cape sur NameMC (namemc.com/cape/<namemcId>). */
  namemcId: string;
  /** Texture 64×32, relative à /images/skins/capes/. */
  file: string;
  /** Première sortie, toutes éditions confondues : AAAA, AAAA-MM ou AAAA-MM-JJ. */
  releasedAt: string;
  category: CapeCategory;
  /** Comptes qui portent la cape d'après NameMC, au jour de `CAPES_SYNCED_AT`. */
  users: number;
  description: string;
  descriptionLong: string;
}

/** Le catalogue est tenu à jour par la commande /update-capes (scripts/capes/). */
export const CAPES_CATALOG = catalog.capes as CapeInfo[];
export const CAPES_SYNCED_AT: string = catalog.syncedAt;

export const CATEGORIES: { id: CapeCategory | 'all'; label: string }[] = [
  { id: 'all', label: 'Toutes' },
  { id: 'event', label: 'Événements' },
  { id: 'ownership', label: 'Possession du jeu' },
  { id: 'staff', label: 'Mojang' },
  { id: 'community', label: 'Communauté' },
  { id: 'personal', label: 'Personnelles' },
];

export const CATEGORY_LABELS = Object.fromEntries(CATEGORIES.map((c) => [c.id, c.label])) as Record<
  CapeCategory | 'all',
  string
>;

/** `color` : le jeton de rareté du jeu (épique, rare, peu commun, commun), défini pour les deux thèmes. */
export const RARITY_CONFIG = {
  legendary: { label: 'Légendaire', variant: 'danger' as const, color: 'var(--rarity-epic)' },
  rare: { label: 'Rare', variant: 'warning' as const, color: 'var(--rarity-rare)' },
  uncommon: { label: 'Peu courante', variant: 'info' as const, color: 'var(--rarity-uncommon)' },
  common: { label: 'Courante', variant: 'default' as const, color: 'var(--rarity-common)' },
};

/** Rareté tirée du nombre de porteurs sur NameMC, pour qu'elle suive les synchronisations. */
export function capeRarity(cape: CapeInfo): CapeRarity {
  if (cape.users < 1_000) return 'legendary';
  if (cape.users < 20_000) return 'rare';
  if (cape.users < 500_000) return 'uncommon';
  return 'common';
}

export const SORTS = [
  { id: 'newest', label: 'Plus récentes' },
  { id: 'oldest', label: 'Plus anciennes' },
  { id: 'rarest', label: 'Plus rares' },
  { id: 'name', label: 'Nom' },
] as const;

export type CapeSort = (typeof SORTS)[number]['id'];

// Les dates partielles (« 2015 », « 2016-02 ») se comparent comme des chaînes : elles passent
// avant les dates complètes du même mois ou de la même année.
const byDate = (a: CapeInfo, b: CapeInfo) => a.releasedAt.localeCompare(b.releasedAt) || a.name.localeCompare(b.name);

export function sortCapes(capes: CapeInfo[], sort: CapeSort): CapeInfo[] {
  const list = [...capes];
  switch (sort) {
    case 'newest':
      return list.sort((a, b) => byDate(b, a));
    case 'oldest':
      return list.sort(byDate);
    case 'rarest':
      return list.sort((a, b) => a.users - b.users || byDate(a, b));
    case 'name':
      return list.sort((a, b) => a.name.localeCompare(b.name, 'fr'));
  }
}

const MONTHS = ['janvier', 'février', 'mars', 'avril', 'mai', 'juin', 'juillet', 'août', 'septembre', 'octobre', 'novembre', 'décembre'];

/** « 12 janvier 2011 », « février 2016 » ou « 2015 », selon la précision connue. */
export function formatReleaseDate(releasedAt: string): string {
  const [year, month, day] = releasedAt.split('-');
  if (!month) return year;
  const monthName = MONTHS[Number(month) - 1];
  if (!day) return `${monthName} ${year}`;
  return `${Number(day) === 1 ? '1er' : Number(day)} ${monthName} ${year}`;
}

const numberFormat = new Intl.NumberFormat('fr-FR');

/** « 6 173 505 joueurs », « 1 joueur ». */
export function formatUsers(users: number): string {
  return `${numberFormat.format(users)} ${users > 1 ? 'joueurs' : 'joueur'}`;
}
