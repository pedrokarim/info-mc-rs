<script lang="ts">
  import { goto } from '$app/navigation';
  import SEO from '$lib/components/SEO.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import McServerRow from '$lib/components/ui/McServerRow.svelte';
  import PageHeader from '$lib/components/ui/PageHeader.svelte';
  import { SERVER_GROUPS } from '$lib/data/servers';
  import type { LiveServer } from '$lib/types';
  import type { PageData } from './$types';

  let { data }: { data: PageData } = $props();

  let query = $state('');

  function submitSearch(event: SubmitEvent) {
    event.preventDefault();
    const clean = query.trim().replace(/^https?:\/\//i, '').replace(/\/+$/, '');
    if (clean) goto(`/server/${encodeURIComponent(clean.toLowerCase())}`);
  }

  function liveOf(address: string): LiveServer | undefined {
    return data.live[address.toLowerCase()];
  }

  function latencyOf(live: LiveServer | undefined): number | null | false {
    if (!live) return null;
    return live.online ? (live.latency_ms ?? null) : false;
  }
</script>

<SEO
  title="Statut des serveurs Minecraft"
  description="Entre l’adresse d’un serveur Minecraft Java ou Bedrock : en ligne ou non, joueurs connectés, version, MOTD et latence. Les serveurs les plus consultés, relevés à chaque visite."
  canonical="/servers"
  breadcrumbs={[
    { name: 'Accueil', href: '/' },
    { name: 'Serveurs', href: '/servers' },
  ]}
/>

<main class="page">
  <PageHeader
    title="Serveurs Minecraft"
    crumbs={[{ name: 'Accueil', href: '/' }, { name: 'Serveurs' }]}
    lead="Entre l’adresse d’un serveur Java ou Bedrock pour voir s’il répond, ses joueurs, sa version et son MOTD. Les listes ci-dessous sont relevées à l’ouverture de la page."
  />

  <form class="search-form" role="search" onsubmit={submitSearch}>
    <label class="field">
      <Icon name="server" />
      <span class="sr-only">Adresse du serveur</span>
      <input bind:value={query} placeholder="play.hypixel.net ou mc.monserveur.fr:25566" autocomplete="off" spellcheck="false" />
    </label>
    <button class="btn btn-primary" type="submit">Voir le statut</button>
  </form>

  {#if data.popularServers.length}
    <section class="page-section">
      <h2>Les plus consultés sur MCInfo</h2>
      <div class="mp-list">
        {#each data.popularServers as server (server.address)}
          {@const live = liveOf(server.address)}
          <McServerRow
            name={server.address}
            href="/server/{encodeURIComponent(server.address)}"
            favicon={live?.favicon ?? server.favicon}
            motdHtml={live?.motd?.html ?? server.motd_html}
            online={live?.online ? live.players?.online : null}
            max={live?.online ? live.players?.max : null}
            side={server.version_name?.replace(/§./g, '')}
            latency={latencyOf(live)}
          />
        {/each}
      </div>
    </section>
  {/if}

  {#each SERVER_GROUPS as group (group.title)}
    <section class="page-section">
      <h2>{group.title}</h2>
      <div class="mp-list">
        {#each group.servers as server (server.address)}
          {@const live = liveOf(server.address)}
          <McServerRow
            name="{server.name} ({server.address})"
            href="/server/{encodeURIComponent(server.address)}"
            favicon={live?.favicon}
            motdHtml={live?.motd?.html}
            online={live?.online ? live.players?.online : null}
            max={live?.online ? live.players?.max : null}
            side={live ? (live.online ? null : 'Hors ligne') : 'Pas de réponse'}
            latency={latencyOf(live)}
          />
        {/each}
      </div>
    </section>
  {/each}

  <section class="page-section prose">
    <h2>Comment le statut est relevé</h2>
    <p>
      MCInfo interroge le serveur comme le ferait ton jeu dans la liste multijoueur : il suit l’enregistrement SRV de
      l’adresse s’il y en a un, puis demande au serveur son MOTD, sa version et son nombre de joueurs. Pour un serveur
      Bedrock, la question passe par le protocole de Bedrock. La latence affichée est celle mesurée depuis le serveur de
      MCInfo, pas depuis chez toi.
    </p>
    <p>
      Chaque fiche serveur donne aussi une image de statut à poser sur un site ou un README. Les mêmes données sont dans
      l’<a class="link" href="/docs">API publique</a>.
    </p>
  </section>
</main>

