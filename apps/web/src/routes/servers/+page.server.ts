import type { PageServerLoad } from './$types';
import { fetchLiveServers, fetchPopularServers } from '$lib/server/mc-api';
import { SERVER_GROUPS } from '$lib/data/servers';

export const load: PageServerLoad = async ({ fetch }) => {
  const popularServers = await fetchPopularServers(fetch, 'views', 12);
  const curated = SERVER_GROUPS.flatMap((group) => group.servers.map((s) => s.address));
  const live = await fetchLiveServers(fetch, [...popularServers.map((s) => s.address), ...curated]);

  return { popularServers, live };
};
