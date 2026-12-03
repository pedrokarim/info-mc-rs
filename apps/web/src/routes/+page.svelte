<script lang="ts">
  import { goto } from '$app/navigation';
  import SEO from '$lib/components/SEO.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import McServerRow from '$lib/components/ui/McServerRow.svelte';
  import SkinCarousel from '$lib/components/ui/SkinCarousel.svelte';
  import SkinGrid from '$lib/components/ui/SkinGrid.svelte';
  import { CAPES_CATALOG, sortCapes } from '$lib/data/capes-catalog';
  import { TOOLS } from '$lib/data/tools';
  import { lookupTarget } from '$lib/lookup';
  import { SITE_URL } from '$lib/site';
  import type { PageData } from './$types';

  let { data }: { data: PageData } = $props();

  const nf = new Intl.NumberFormat('fr-FR');
  let query = $state('');

  function search(event: SubmitEvent) {
    event.preventDefault();
    const target = lookupTarget(query);
    if (target) goto(target.href);
  }

  const showcase = $derived(data.live[data.showcase]);
  const newestCapes = sortCapes(CAPES_CATALOG, 'newest').slice(0, 8);

</script>

<SEO
  title="Statut des serveurs et skins Minecraft"
  description="Vois si un serveur Minecraft Java ou Bedrock répond, son MOTD, sa version et ses joueurs. Cherche un pseudo pour son skin en 3D et sa cape. API publique et gratuite."
  canonical="/"
  discord={{
    title: 'MCInfo',
    buttons: [
      { label: 'Serveurs', url: '/servers' },
      { label: 'Skins', url: '/skins' },
      { label: 'Capes', url: '/capes' },
      { label: 'Outils', url: '/tools' },
      { label: 'API', url: '/docs' },
    ],
  }}
  jsonLd={{
    '@context': 'https://schema.org',
    '@type': 'WebSite',
    name: 'MCInfo',
    url: SITE_URL,
    description: 'Statut des serveurs Minecraft, skins en 3D, capes officielles et API publique.',
    potentialAction: {
      '@type': 'SearchAction',
      target: `${SITE_URL}/player/{search_term_string}`,
      'query-input': 'required name=search_term_string',
    },
  }}
/>

<main>
  <section class="hero">
    <div class="scene" aria-hidden="true"></div>
    <div class="hero-inner">
      <div class="intro">
        <h1>Statut des serveurs et skins Minecraft</h1>
        <p class="lead">
          Entre l’adresse d’un serveur Java ou Bedrock : tu vois s’il répond, son MOTD, sa version et ses joueurs.
          Entre un pseudo : son skin en 3D et sa cape.
        </p>
        <form class="search-form search" role="search" onsubmit={search}>
          <label class="field">
            <Icon name="search" />
            <span class="sr-only">Adresse de serveur ou pseudo</span>
            <input bind:value={query} placeholder="play.hypixel.net ou Notch" autocomplete="off" spellcheck="false" />
          </label>
          <button class="btn btn-primary btn-lg" type="submit">Rechercher</button>
        </form>
        <p class="examples">
          Exemples :
          <a href="/server/play.hypixel.net">play.hypixel.net</a>
          <a href="/player/PedroKarim64">PedroKarim64</a>
          <a href="/server/2b2t.org">2b2t.org</a>
        </p>
        {#if showcase?.online && showcase.players}
          <p class="live">
            <span class="status online">Hypixel</span>
            {nf.format(showcase.players.online)} joueurs en ligne à l’instant
          </p>
        {/if}
      </div>
      <SkinCarousel players={data.popularPlayers} apiBase={data.apiBase} />
    </div>
  </section>

<div class="page">
  {#if data.popularServers.length}
    <section class="page-section">
      <div class="section-head">
        <h2>Serveurs les plus consultés</h2>
        <a class="link" href="/servers">Tous les serveurs</a>
      </div>
      <div class="mp-list">
        {#each data.popularServers as server}
          {@const live = data.live[server.address.toLowerCase()]}
          <McServerRow
            name={server.address}
            href="/server/{encodeURIComponent(server.address)}"
            favicon={live?.favicon ?? server.favicon}
            motdHtml={live?.motd?.html ?? server.motd_html}
            online={live?.online ? live.players?.online : null}
            max={live?.online ? live.players?.max : null}
            side={server.version_name?.replace(/§./g, '')}
            latency={live ? (live.online ? (live.latency_ms ?? null) : false) : null}
          />
        {/each}
      </div>
    </section>
  {/if}

  {#if data.recentPlayers.length}
    <section class="page-section">
      <div class="section-head">
        <h2>Vus récemment</h2>
        <a class="link" href="/skins">Tous les joueurs</a>
      </div>
      <SkinGrid players={data.recentPlayers} apiBase={data.apiBase} />
    </section>
  {/if}

  <section class="page-section panel capes">
    <div>
      <h2>Les {CAPES_CATALOG.length} capes officielles</h2>
      <p class="muted">De la cape Mojang de 2010 aux capes des dernières mises à jour, avec leur date de sortie et le nombre de joueurs qui les portent.</p>
      <a class="btn" href="/capes"><Icon name="flag" />Voir les capes</a>
    </div>
    <ul class="cape-strip">
      {#each newestCapes as cape}
        <li>
          <img src="/images/skins/capes/3d/{cape.id}.webp" alt="" width="150" height="200" loading="lazy" />
          <span>{cape.name}</span>
        </li>
      {/each}
    </ul>
  </section>

  <section class="page-section">
    <div class="section-head">
      <div>
        <h2>{TOOLS.length} outils pour Minecraft</h2>
        <p>Dans le navigateur, sans compte. Ce que tu crées s’exporte en commande, en image ou en fichier.</p>
      </div>
      <a class="link" href="/tools">Tous les outils</a>
    </div>
    <ul class="tools">
      {#each TOOLS as tool}
        <li>
          <a href={tool.href}>
            <img src={tool.image} alt="" width="48" height="48" loading="lazy" />
            <span><b>{tool.name}</b><span>{tool.description}</span></span>
          </a>
        </li>
      {/each}
    </ul>
  </section>

  <section class="page-section api">
    <div>
      <h2>API publique</h2>
      <p class="muted">
        Les mêmes données en JSON, sans clé : statut d’un serveur, profil d’un joueur, rendus 2D et 3D des skins,
        image de statut à intégrer.
      </p>
      <a class="btn" href="/docs"><Icon name="code" />Lire la documentation</a>
    </div>
    <pre class="sunken"><code><span class="faint">$</span> curl {SITE_URL}/api/v1/server/{data.showcase}
{#if showcase?.online}
{`{
  "online": true,
  "players": { "online": ${showcase.players?.online ?? 0}, "max": ${showcase.players?.max ?? 0} },
  "latency_ms": ${showcase.latency_ms ?? 0},
  …
}`}{/if}</code></pre>
  </section>

  <section class="page-section">
    <div class="section-head">
      <div>
        <h2>Nos autres projets Minecraft</h2>
        <p>Faits par la même équipe, libres et gratuits.</p>
      </div>
    </div>
    <div class="projects">
      <article class="panel project">
        <img class="shot" src="/images/projects/menu-forge.webp" alt="L’éditeur de Menu Forge, avec un inventaire de boutique en cours de dessin" width="1280" height="800" loading="lazy" />
        <h3>Menu Forge</h3>
        <p class="muted">
          Un studio pour dessiner des inventaires Minecraft custom au pixel près, puis les ouvrir en jeu, sur Java
          (plugin Paper) comme sur Bedrock. 22 exemples pour démarrer.
        </p>
        <div class="row">
          <a class="btn btn-primary" href="https://pedrokarim.github.io/menu-forge/">Voir Menu Forge</a>
          <a class="btn" href="https://github.com/pedrokarim/menu-forge"><Icon name="github" />Code source</a>
        </div>
      </article>
      <article class="panel project">
        <img class="mcrs" src="/images/projects/mc-rs.webp" alt="MC-RS" width="536" height="184" loading="lazy" />
        <h3>MC-RS</h3>
        <p class="muted">
          Un serveur Minecraft Bedrock écrit en Rust : génération de monde, survie complète, créatures, 65 commandes
          et plugins en Lua.
        </p>
        <p class="facts-line">
          <span>Protocole <b>2169</b> (Bedrock 1.26.45)</span>
          <span><b>1 165</b> tests</span>
          <span>Licence <b>MIT</b></span>
        </p>
        <div class="row">
          <a class="btn" href="https://pedrokarim.github.io/mc-rs/">Voir MC-RS</a>
          <a class="btn" href="https://github.com/pedrokarim/mc-rs"><Icon name="github" />Code source</a>
        </div>
      </article>
    </div>
  </section>
</div>
</main>

<style>
  /* Le décor du jeu derrière le haut de page : coucher de soleil en sombre, plein jour en clair.
     Le texte reste sur le fond plein du site ; le décor ne se montre qu'à droite, derrière le
     carrousel, et zoome lentement (Ken Burns). */
  .hero {
    --intro: 540px;
    --intro-end: calc((100% - var(--page)) / 2 + var(--intro));
    position: relative;
    isolation: isolate;
    overflow: hidden;
  }

  .scene {
    position: absolute;
    inset: 0;
    z-index: -2;
    background: url('/images/hero/home-dusk.webp') 50% 62% / cover no-repeat;
    transform-origin: 72% 58%;
    animation: drift 48s ease-in-out infinite alternate;
  }

  :global([data-theme='light']) .scene {
    background-image: url('/images/hero/home-day.webp');
  }

  .hero::before {
    content: '';
    position: absolute;
    inset: 0;
    z-index: -1;
    background:
      linear-gradient(
        90deg,
        var(--bg) 0,
        var(--bg) calc(var(--intro-end) + 24px),
        color-mix(in srgb, var(--bg) 70%, transparent) calc(var(--intro-end) + 140px),
        transparent calc(var(--intro-end) + 400px)
      ),
      linear-gradient(180deg, transparent 0, transparent 72%, var(--bg) 100%);
  }

  @keyframes drift {
    from {
      transform: scale(1.04) translate3d(0, 0, 0);
    }
    to {
      transform: scale(1.14) translate3d(-2%, -1.5%, 0);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .scene {
      animation: none;
    }
  }

  .hero-inner {
    display: grid;
    grid-template-columns: minmax(0, var(--intro)) minmax(0, 1fr);
    gap: var(--s6);
    align-items: center;
    width: var(--page);
    min-height: 600px;
    margin: 0 auto;
    padding: var(--s5) 0 var(--s6);
  }

  .live {
    display: flex;
    flex-wrap: wrap;
    gap: 4px var(--s2);
    margin-top: var(--s4);
    color: var(--muted);
    font-size: 0.95rem;
  }

  .lead {
    margin-top: var(--s3);
  }

  .search {
    margin-top: var(--s5);
  }

  .search .field {
    min-height: 52px;
    font-size: 1.05rem;
  }

  .examples {
    display: flex;
    flex-wrap: wrap;
    gap: 4px var(--s3);
    margin-top: var(--s3);
    color: var(--faint);
    font-size: 0.95rem;
  }

  .examples a {
    color: var(--muted);
  }

  .cape-strip,
  .tools {
    list-style: none;
    margin: 0;
    padding: 0;
  }

  .capes {
    display: grid;
    grid-template-columns: minmax(0, 300px) minmax(0, 1fr);
    gap: var(--s5);
    align-items: center;
    padding: var(--s4);
  }

  .capes p {
    margin: var(--s2) 0 var(--s3);
  }

  .cape-strip {
    display: grid;
    grid-template-columns: repeat(8, minmax(0, 1fr));
    gap: var(--s2);
  }

  .cape-strip li {
    min-width: 0;
    text-align: center;
  }

  .cape-strip img {
    display: block;
    width: 100%;
    height: auto;
  }

  /* Le nom passe à la ligne plutôt que d'être coupé : pas d'infobulle au doigt. */
  .cape-strip span {
    display: block;
    color: var(--muted);
    font-size: 0.82rem;
    line-height: 1.3;
    overflow-wrap: anywhere;
  }

  .tools {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 2px var(--s4);
  }

  .tools a {
    display: grid;
    grid-template-columns: 48px minmax(0, 1fr);
    gap: 12px;
    /* En haut : les titres d’une même rangée restent alignés quel que soit le texte. */
    align-items: start;
    padding: 10px 8px;
    border: 2px solid transparent;
    text-decoration: none;
  }

  .tools a:hover {
    background: var(--panel);
    border-color: var(--edge);
    box-shadow: var(--bevel-panel);
  }

  .tools img {
    width: 48px;
    height: 48px;
    object-fit: contain;
  }

  .tools b {
    display: block;
    color: var(--ink-strong);
  }

  .tools span span {
    display: block;
    color: var(--faint);
    font-size: 0.9rem;
    line-height: 1.35;
  }

  .api {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.3fr);
    gap: var(--s5);
    align-items: start;
  }

  .api p {
    margin: var(--s2) 0 var(--s3);
  }

  .api pre {
    margin: 0;
    padding: var(--s3);
    overflow-x: auto;
    overflow-y: hidden;
    color: var(--ink);
    font-size: 0.85rem;
    line-height: 1.6;
  }

  .projects {
    display: grid;
    grid-template-columns: minmax(0, 1.4fr) minmax(0, 1fr);
    gap: var(--s4);
    align-items: start;
  }

  .project {
    display: grid;
    gap: var(--s3);
    padding: var(--s4);
  }

  .project .shot {
    display: block;
    width: 100%;
    height: auto;
    border: 2px solid var(--edge);
  }

  .project .mcrs {
    width: auto;
    height: 88px;
    justify-self: start;
  }

  .facts-line {
    display: flex;
    flex-wrap: wrap;
    gap: 4px var(--s4);
    color: var(--muted);
    font-size: 0.9rem;
  }

  .facts-line b {
    color: var(--ink-strong);
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--s2);
  }

  @media (max-width: 1000px) {
    .cape-strip {
      grid-template-columns: repeat(4, minmax(0, 1fr));
    }

    .tools {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }

  @media (max-width: 900px) {
    .hero-inner {
      grid-template-columns: minmax(0, 1fr);
      min-height: 0;
      gap: var(--s4);
      padding-top: var(--s4);
    }

    /* En une colonne, le texte garde le fond plein ; le décor n'apparaît que sous lui. */
    .hero::before {
      background: linear-gradient(
        180deg,
        var(--bg) 0,
        var(--bg) calc(100% - 520px),
        color-mix(in srgb, var(--bg) 55%, transparent) calc(100% - 430px),
        transparent calc(100% - 340px),
        transparent 86%,
        var(--bg) 100%
      );
    }

    .scene {
      background-position: 60% 100%;
    }
  }

  @media (max-width: 760px) {
    .capes,
    .api,
    .projects {
      grid-template-columns: minmax(0, 1fr);
    }

    .tools {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
