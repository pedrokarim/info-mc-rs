<script lang="ts">
  import { env } from '$env/dynamic/public';

  const apiBase = env.PUBLIC_API_BASE || '';

  // État de l'API, relu toutes les 30 s (il était dans l'en-tête, en bouton « API LIVE »).
  let apiStatus: 'checking' | 'online' | 'offline' = $state('checking');
  let apiPing = $state(0);
  let apiVersion = $state('');

  async function checkHealth() {
    const t0 = performance.now();
    try {
      const res = await fetch(`${apiBase}/health`, { signal: AbortSignal.timeout(5000) });
      apiPing = Math.round(performance.now() - t0);
      if (res.ok) {
        const data = await res.json().catch(() => ({}));
        apiVersion = data.version || '';
        apiStatus = 'online';
      } else {
        apiStatus = 'offline';
      }
    } catch {
      apiStatus = 'offline';
    }
  }

  $effect(() => {
    checkHealth();
    const timer = setInterval(checkHealth, 30_000);
    return () => clearInterval(timer);
  });
</script>

<footer class="site-footer">
  <div class="inner">
    <div class="about">
      <a class="brand" href="/">
        <img src="/images/logo/logo-mark.png" alt="" width="32" height="32" />
        <span class="wordmark">MCInfo</span>
      </a>
      <p>Statut des serveurs, skins et capes Minecraft, avec une API publique. Site non officiel, sans lien avec Mojang ni Microsoft.</p>
      <p class="api">
        {#if apiStatus === 'checking'}
          <span class="status loading">API : vérification</span>
        {:else if apiStatus === 'online'}
          <span class="status online">API en ligne</span>
          <span class="faint">réponse en {apiPing} ms{apiVersion ? `, version ${apiVersion}` : ''}</span>
        {:else}
          <span class="status offline">API injoignable</span>
        {/if}
      </p>
    </div>

    <nav aria-label="Rubriques du site">
      <h2>Rubriques</h2>
      <ul>
        <li><a href="/servers">Serveurs</a></li>
        <li><a href="/skins">Joueurs</a></li>
        <li><a href="/capes">Capes</a></li>
        <li><a href="/tools">Outils</a></li>
        <li><a href="/docs">API</a></li>
      </ul>
    </nav>

    <nav aria-label="Nos autres projets">
      <h2>Nos projets</h2>
      <ul>
        <li><a href="https://pedrokarim.github.io/menu-forge/">Menu Forge</a></li>
        <li><a href="https://pedrokarim.github.io/mc-rs/">MC-RS</a></li>
      </ul>
    </nav>

    <nav aria-label="Informations">
      <h2>Le site</h2>
      <ul>
        <li><a href="/contact">Contact</a></li>
        <li><a href="/mentions-legales">Mentions légales</a></li>
        <li><a href="/confidentialite">Confidentialité</a></li>
      </ul>
    </nav>
  </div>
  <div class="bottom">
    <p>© {new Date().getFullYear()} <a href="https://ascencia.re/" rel="noreferrer">Ascencia</a>, fait par PedroKarim.</p>
  </div>
</footer>

<style>
  .site-footer {
    margin-top: auto;
    background: var(--sunken);
    border-top: 2px solid var(--edge);
    font-size: 0.95rem;
  }

  .inner {
    width: var(--page);
    margin: 0 auto;
    padding: var(--s5) 0;
    display: grid;
    grid-template-columns: minmax(0, 1.6fr) repeat(3, minmax(0, 1fr));
    gap: var(--s4);
  }

  .brand {
    display: inline-flex;
    align-items: center;
    gap: 10px;
    text-decoration: none;
  }

  .about p {
    margin-top: var(--s2);
    color: var(--muted);
    max-width: 44ch;
  }

  .about .api {
    display: flex;
    flex-wrap: wrap;
    gap: 4px var(--s2);
    margin-top: var(--s3);
    font-size: 0.9rem;
  }

  h2 {
    font-family: var(--font-ui);
    font-weight: 700;
    letter-spacing: 0;
    font-size: 1rem;
    margin-bottom: var(--s2);
  }

  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 4px;
  }

  a {
    color: var(--muted);
    text-decoration: none;
  }

  a:hover {
    color: var(--ink-strong);
    text-decoration: underline;
  }

  .bottom {
    width: var(--page);
    margin: 0 auto;
    padding: var(--s3) 0 var(--s4);
    border-top: 2px solid var(--divider);
    color: var(--faint);
    font-size: 0.9rem;
  }

  @media (max-width: 760px) {
    .inner {
      grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    }

    .about {
      grid-column: 1 / -1;
    }
  }
</style>
