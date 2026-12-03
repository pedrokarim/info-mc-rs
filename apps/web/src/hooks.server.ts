import type { Handle, RequestEvent } from '@sveltejs/kit';
import { env } from '$env/dynamic/private';
import { env as publicEnv } from '$env/dynamic/public';

const API_UPSTREAM = env.API_BASE_INTERNAL || publicEnv.PUBLIC_API_BASE || 'http://127.0.0.1:3001';

/** Robots qui ouvrent un lien pour en faire l'aperçu (Discord, réseaux, moteurs) : pas des visites. */
const BOT_USER_AGENT = /bot|crawl|spider|slurp|preview|facebookexternalhit|embedly/i;

/**
 * Signale à l'API une page ouverte avec `?ref=` (lien du bot Discord, par exemple),
 * sans faire attendre la page. L'API valide et normalise la valeur.
 */
function countReferral(event: RequestEvent) {
  const ref = event.url.searchParams.get('ref');
  if (!ref || event.request.method !== 'GET' || event.isDataRequest) return;
  if (BOT_USER_AGENT.test(event.request.headers.get('user-agent') ?? '')) return;

  fetch(`${API_UPSTREAM}/api/v1/internal/ref-visit`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ ref }),
  }).catch(() => {
    // Un compteur de provenance perdu ne doit jamais casser la page.
  });
}

export const handle: Handle = async ({ event, resolve }) => {
  // Routes internes de l'API : réservées au serveur web, jamais relayées depuis le navigateur.
  if (event.url.pathname.startsWith('/api/v1/internal/')) {
    return new Response(JSON.stringify({ error: 'not_found' }), {
      status: 404,
      headers: { 'content-type': 'application/json' },
    });
  }

  // Proxy /api/* requests to the Rust API
  //
  // `/health` est servi à la racine de l'API, pas sous `/api`, et le proxy ne
  // réécrit pas les chemins : sans cette exception la route est injoignable
  // depuis le navigateur. La sonde de `AppHeader` interrogeait donc l'origine
  // web, recevait le 404 de SvelteKit et affichait « API DOWN » en permanence,
  // alors que l'API répondait 200 — d'où aussi la version absente du tooltip.
  const isApiPath = event.url.pathname.startsWith('/api') || event.url.pathname === '/health';

  if (isApiPath) {
    const upstream = `${API_UPSTREAM}${event.url.pathname}${event.url.search}`;

    const headers = new Headers();
    // Transmet les en-têtes utiles, dont le cookie de session et l'origine CSRF.
    for (const key of ['content-type', 'accept', 'cookie', 'origin', 'x-forwarded-for', 'x-mcinfo-key']) {
      const val = event.request.headers.get(key);
      if (val) headers.set(key, val);
    }
    // Pass real client IP
    const clientIp = event.getClientAddress();
    headers.set('x-forwarded-for', clientIp);

    try {
      const res = await fetch(upstream, {
        method: event.request.method,
        headers,
        body: event.request.method !== 'GET' && event.request.method !== 'HEAD'
          ? event.request.body
          : undefined,
        // @ts-expect-error -- Node fetch supports duplex for streaming body
        duplex: 'half',
      });

      return new Response(res.body, {
        status: res.status,
        statusText: res.statusText,
        headers: res.headers,
      });
    } catch {
      return new Response(JSON.stringify({ error: 'API unreachable' }), {
        status: 502,
        headers: { 'content-type': 'application/json' },
      });
    }
  }

  countReferral(event);
  return resolve(event);
};
