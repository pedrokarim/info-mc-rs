import type { PageServerLoad } from './$types';
import { fetchPopularPlayers, fetchRecentPlayers, getPublicApiBase } from '$lib/server/mc-api';

export const load: PageServerLoad = async ({ fetch }) => {
  const [popularPlayers, recentPlayers] = await Promise.all([
    fetchPopularPlayers(fetch, 'views', 24),
    fetchRecentPlayers(fetch, 36),
  ]);

  // Un joueur déjà dans les plus consultés ne revient pas dans les récents.
  const popular = new Set(popularPlayers.map((p) => p.username.toLowerCase()));

  return {
    popularPlayers,
    recentPlayers: recentPlayers.filter((p) => !popular.has(p.username.toLowerCase())).slice(0, 24),
    apiBase: getPublicApiBase(),
  };
};
