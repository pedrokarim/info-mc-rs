import { env as publicEnv } from '$env/dynamic/public';
import { env as privateEnv } from '$env/dynamic/private';

import type { ApiErrorResponse, LiveServer, PlayerApiResponse, PopularPlayerEntry, PopularServerEntry, ServerApiResponse, ServerEdition } from '$lib/types';

const FALLBACK_API_BASE = 'http://127.0.0.1:3001';

/** Internal API base for SSR fetch (Docker network or localhost) */
export function getApiBase(): string {
  return privateEnv.API_BASE_INTERNAL || publicEnv.PUBLIC_API_BASE || FALLBACK_API_BASE;
}

/** Public API base for browser-side URLs (empty = relative, proxied via hooks) */
export function getPublicApiBase(): string {
  return publicEnv.PUBLIC_API_BASE || '';
}

function extractError(payload: unknown, fallback: string): string {
  if (!payload || typeof payload !== 'object') {
    return fallback;
  }

  const typed = payload as ApiErrorResponse;
  return typed.message || typed.error || fallback;
}

/**
 * Rend `fallback` si la promesse n'a pas répondu avant `ms`. La requête continue et remplit le
 * cache de l'API pour la visite suivante : un serveur mort ne bloque plus le rendu de la page
 * pendant tout le délai de ping.
 */
export function withDeadline<T>(promise: Promise<T>, ms: number, fallback: T): Promise<T> {
  return Promise.race([promise, new Promise<T>((resolve) => setTimeout(() => resolve(fallback), ms))]);
}

export async function fetchServerSnapshot(
  fetchFn: typeof fetch,
  address: string,
  edition: ServerEdition
): Promise<{ data: ServerApiResponse | null; error: string | null; apiBase: string }> {
  const apiBase = getApiBase();
  const endpoint = `${apiBase}/api/v1/server/${encodeURIComponent(address)}?type=${encodeURIComponent(edition)}`;

  try {
    const response = await fetchFn(endpoint);
    const payload = await response.json().catch(() => null);

    if (!response.ok) {
      return {
        data: null,
        error: extractError(payload, `API server error (${response.status})`),
        apiBase
      };
    }

    return {
      data: payload as ServerApiResponse,
      error: null,
      apiBase
    };
  } catch (error) {
    const message = error instanceof Error ? error.message : 'Unable to reach API server';
    return { data: null, error: message, apiBase };
  }
}

/**
 * Message du profil introuvable ou indisponible, à afficher tel quel : l'API répond en anglais
 * et ses messages techniques n'ont rien à faire dans la page.
 */
function playerErrorMessage(status: number, username: string): string {
  if (status === 400 || status === 404) return `Aucun compte Minecraft ne porte le pseudo « ${username} ».`;
  if (status === 429) return 'Trop de recherches à la suite. Réessaie dans une minute.';
  if (status === 503) return 'Mojang limite nos requêtes pour le moment. Réessaie dans une minute.';
  return `Le profil n'a pas pu être chargé (erreur ${status}).`;
}

export async function fetchPlayerSnapshot(
  fetchFn: typeof fetch,
  username: string
): Promise<{ data: PlayerApiResponse | null; error: string | null; notFound: boolean; apiBase: string }> {
  const apiBase = getApiBase();
  const endpoint = `${apiBase}/api/v1/player/${encodeURIComponent(username)}`;

  try {
    const response = await fetchFn(endpoint);

    if (!response.ok) {
      return {
        data: null,
        error: playerErrorMessage(response.status, username),
        notFound: response.status === 400 || response.status === 404,
        apiBase
      };
    }

    return {
      data: (await response.json()) as PlayerApiResponse,
      error: null,
      notFound: false,
      apiBase
    };
  } catch {
    return { data: null, error: 'MC Info ne répond pas pour le moment.', notFound: false, apiBase };
  }
}

export async function fetchPopularPlayers(
  fetchFn: typeof fetch,
  sort: 'views' | 'likes' = 'views',
  limit = 20
): Promise<PopularPlayerEntry[]> {
  const apiBase = getApiBase();
  try {
    const res = await fetchFn(`${apiBase}/api/v1/popular/players?sort=${sort}&limit=${limit}`);
    if (!res.ok) return [];
    return (await res.json()) as PopularPlayerEntry[];
  } catch {
    return [];
  }
}

export async function fetchPopularServers(
  fetchFn: typeof fetch,
  sort: 'views' | 'likes' = 'views',
  limit = 20
): Promise<PopularServerEntry[]> {
  const apiBase = getApiBase();
  try {
    const res = await fetchFn(`${apiBase}/api/v1/popular/servers?sort=${sort}&limit=${limit}`);
    if (!res.ok) return [];
    return (await res.json()) as PopularServerEntry[];
  } catch {
    return [];
  }
}

export async function fetchRecentPlayers(
  fetchFn: typeof fetch,
  limit = 8
): Promise<PopularPlayerEntry[]> {
  const apiBase = getApiBase();
  try {
    const res = await fetchFn(`${apiBase}/api/v1/recent/players?limit=${limit}`);
    if (!res.ok) return [];
    return (await res.json()) as PopularPlayerEntry[];
  } catch {
    return [];
  }
}

export async function fetchRecentServers(
  fetchFn: typeof fetch,
  limit = 8
): Promise<PopularServerEntry[]> {
  const apiBase = getApiBase();
  try {
    const res = await fetchFn(`${apiBase}/api/v1/recent/servers?limit=${limit}`);
    if (!res.ok) return [];
    return (await res.json()) as PopularServerEntry[];
  } catch {
    return [];
  }
}

/**
 * Relève plusieurs serveurs à la fois, chacun borné à `budgetMs`. Les clés sont les adresses en
 * minuscules ; un serveur qui n'a pas répondu à temps n'y figure pas.
 */
export async function fetchLiveServers(
  fetchFn: typeof fetch,
  addresses: string[],
  budgetMs = 1500
): Promise<Record<string, LiveServer>> {
  const unique = [...new Set(addresses.map((a) => a.toLowerCase()))];
  const noSnapshot = { data: null, error: 'timeout', apiBase: '' };
  const results = await Promise.all(
    unique.map((address) => withDeadline(fetchServerSnapshot(fetchFn, address, 'auto'), budgetMs, noSnapshot))
  );

  const live: Record<string, LiveServer> = {};
  unique.forEach((address, i) => {
    const data = results[i].data;
    if (data) {
      live[address] = {
        online: data.online,
        players: data.players,
        latency_ms: data.latency_ms,
        favicon: data.favicon,
        motd: data.motd,
      };
    }
  });
  return live;
}
