/**
 * Lien direct vers la carte d'une graine : `/tools/seed-map?seed=123&edition=bedrock`.
 * Le bot Discord et les liens partagés ouvrent la carte avec ces paramètres ; l'état complet
 * de la carte (position, zoom, calques) reste, lui, dans le fragment `#…`.
 */

export type SeedMapEdition = 'java' | 'bedrock';

export interface SeedMapLink {
	seed: string;
	edition: SeedMapEdition | null;
}

/** Paramètres de l'adresse consommés par la carte. `ed` est l'alias court du fragment. */
const LINK_PARAMS = ['seed', 'edition', 'ed'] as const;

/** Au-delà, ce n'est pas une graine : un nombre sur 64 bits tient en 20 chiffres. */
const MAX_SEED_LENGTH = 64;

function parseEdition(raw: string | null): SeedMapEdition | null {
	const value = raw?.trim().toLowerCase();
	return value === 'java' || value === 'bedrock' ? value : null;
}

/** Lit `?seed=` et `?edition=` (ou `?ed=`). Renvoie null sans graine exploitable. */
export function readSeedMapLink(search: string): SeedMapLink | null {
	const params = new URLSearchParams(search);
	const seed = params.get('seed')?.trim() ?? '';
	if (!seed || seed.length > MAX_SEED_LENGTH) return null;
	return {
		seed,
		edition: parseEdition(params.get('edition') ?? params.get('ed')),
	};
}

/**
 * Retire de la chaîne de requête les paramètres lus par la carte et garde les autres
 * (`ref`, par exemple). Sans ça, un rechargement rouvrirait la graine du lien au lieu de
 * celle que le visiteur a tapée depuis.
 */
export function stripSeedMapLink(search: string): string {
	const params = new URLSearchParams(search);
	for (const key of LINK_PARAMS) params.delete(key);
	const rest = params.toString();
	return rest ? `?${rest}` : '';
}
