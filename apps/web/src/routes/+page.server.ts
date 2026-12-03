import type { PageServerLoad } from './$types';
import { fetchLiveServers, fetchPopularPlayers, fetchPopularServers, fetchRecentPlayers, getPublicApiBase } from '$lib/server/mc-api';

/** Serveur interrogé en direct pour l'exemple d'appel à l'API. */
const SHOWCASE_ADDRESS = 'play.hypixel.net';

export const load: PageServerLoad = async ({ fetch }) => {
  const [popularPlayers, recentPlayers, popularServers] = await Promise.all([
    fetchPopularPlayers(fetch, 'views', 8),
    fetchRecentPlayers(fetch, 16),
    fetchPopularServers(fetch, 'views', 6),
  ]);

  const live = await fetchLiveServers(fetch, [SHOWCASE_ADDRESS, ...popularServers.map((s) => s.address)]);

  // Le carrousel montre déjà les plus consultés : la grille montre les autres, les plus récents.
  const featured = new Set(popularPlayers.map((p) => p.username.toLowerCase()));
  const otherPlayers = recentPlayers.filter((p) => !featured.has(p.username.toLowerCase())).slice(0, 8);

  return {
    popularPlayers,
    recentPlayers: otherPlayers,
    popularServers,
    live,
    showcase: SHOWCASE_ADDRESS,
    apiBase: getPublicApiBase(),
  };
};
