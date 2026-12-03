/**
 * Recherche commune de l'en-tête et de l'accueil : une seule saisie, serveur ou joueur.
 * Un pseudo Minecraft (3 à 16 caractères, lettres, chiffres, _) ou un UUID mène à la fiche
 * joueur ; tout le reste (point, deux-points, adresse IP) mène à la fiche serveur.
 */
const USERNAME = /^[A-Za-z0-9_]{1,16}$/;
const UUID = /^[0-9a-f]{8}-?[0-9a-f]{4}-?[0-9a-f]{4}-?[0-9a-f]{4}-?[0-9a-f]{12}$/i;

export type LookupTarget = { kind: 'server' | 'player'; value: string; href: string };

export function lookupTarget(input: string): LookupTarget | null {
  const value = input.trim().replace(/^https?:\/\//, '').replace(/\/+$/, '');
  if (!value) return null;
  if (UUID.test(value) || (USERNAME.test(value) && !/^\d+$/.test(value))) {
    return { kind: 'player', value, href: `/player/${encodeURIComponent(value)}` };
  }
  return { kind: 'server', value: value.toLowerCase(), href: `/server/${encodeURIComponent(value.toLowerCase())}` };
}
