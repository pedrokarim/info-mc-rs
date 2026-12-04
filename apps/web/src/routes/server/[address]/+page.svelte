<script lang="ts">
  import type { PageData } from './$types';
  import SEO from '$lib/components/SEO.svelte';
  import { ACCENT_BAD, ACCENT_OK, field } from '$lib/discord-embed';
  import CopyButton from '$lib/components/ui/CopyButton.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import McServerRow from '$lib/components/ui/McServerRow.svelte';
  import { SITE_URL } from '$lib/site';

  let { data }: { data: PageData } = $props();

  const nf = new Intl.NumberFormat('fr-FR');

  const EDITIONS = [
    { label: 'Auto', value: 'auto' },
    { label: 'Java', value: 'java' },
    { label: 'Bedrock', value: 'bedrock' },
  ] as const;

  const server = $derived(data.server);
  const encoded = $derived(encodeURIComponent(data.address));
  const version = $derived(server?.version?.name?.replace(/§./g, '') ?? '');
  const players = $derived(server?.online ? server.players : null);
  const fill = $derived(players && players.max > 0 ? Math.min(100, (players.online / players.max) * 100) : 0);

  // L'image de statut, et son code à coller sur un site ou un README.
  const cardPath = $derived(`/api/v1/server/${encoded}/card.png${data.edition !== 'auto' ? `?type=${data.edition}` : ''}`);
  const cardUrl = $derived(`${SITE_URL}${cardPath}`);
  const pageUrl = $derived(`${SITE_URL}/server/${encoded}`);
  const embedHtml = $derived(`<a href="${pageUrl}"><img src="${cardUrl}" alt="${data.address}" width="620" height="72"></a>`);
  const embedMarkdown = $derived(`[![${data.address}](${cardUrl})](${pageUrl})`);

  let isLiked = $state(false);
  let likeLoading = $state(false);
  let likeCount = $state(0);
  let viewCount = $state(0);

  $effect(() => {
    likeCount = data.server?.popularity?.likes ?? 0;
    viewCount = data.server?.popularity?.views ?? 0;
    if (!data.server?.online) return;
    const addr = data.server.address.hostname;
    fetch(`${data.apiBase}/api/v1/server/${encodeURIComponent(addr)}/like`)
      .then((r) => r.json())
      .then((d) => (isLiked = d.liked === true))
      .catch(() => (isLiked = false));
  });

  async function toggleLike() {
    if (!data.server?.online || likeLoading) return;
    const addr = data.server.address.hostname;
    likeLoading = true;
    const was = isLiked;
    isLiked = !was;
    likeCount += was ? -1 : 1;
    try {
      const res = await fetch(`${data.apiBase}/api/v1/server/${encodeURIComponent(addr)}/like`, {
        method: was ? 'DELETE' : 'POST',
      });
      if (!res.ok) throw new Error(String(res.status));
    } catch {
      isLiked = was;
      likeCount += was ? 1 : -1;
    } finally {
      likeLoading = false;
    }
  }

  const seoDescription = $derived(
    server?.online && server.players
      ? `${data.address} est en ligne : ${nf.format(server.players.online)} joueurs sur ${nf.format(server.players.max)}${version ? `, version ${version}` : ''}. MOTD, adresse IP, latence et image de statut à intégrer.`
      : server
        ? `${data.address} ne répond pas pour le moment. Adresse IP, port et image de statut du serveur Minecraft.`
        : `Statut du serveur Minecraft ${data.address} : en ligne ou non, MOTD, version et joueurs.`,
  );

  // Aperçu des liens partagés : la carte du jeu à l'échelle 4 (1240 × 144), nette en grand.
  const shareCardUrl = $derived(`${SITE_URL}/api/v1/server/${encoded}/card.png?scale=4${data.edition !== 'auto' ? `&type=${data.edition}` : ''}`);
  const motdLine = $derived(server?.motd?.clean?.replace(/\s+/g, ' ').trim() ?? '');
  const discordPreview = $derived({
    title: data.address,
    description: server?.online ? motdLine || null : server ? 'Le serveur ne répond pas pour le moment.' : null,
    lines: server?.online && players
      ? [
          [field('Joueurs', `${nf.format(players.online)} / ${nf.format(players.max)}`), version && field('Version', version)].filter(Boolean).join(' · '),
          [field('Édition', server.edition === 'bedrock' ? 'Bedrock' : 'Java'), server.latency_ms != null && field('Latence', `${server.latency_ms} ms`)].filter(Boolean).join(' · '),
        ]
      : [],
    image: server?.online ? shareCardUrl : null,
    imageAlt: `${data.address} dans la liste des serveurs`,
    buttons: [{ label: 'Voir le statut en direct', url: `/server/${encoded}` }],
    accent: server?.online ? ACCENT_OK : ACCENT_BAD,
  });
</script>

<SEO
  title={`${data.address}, statut du serveur Minecraft`}
  description={seoDescription}
  canonical={`/server/${encoded}`}
  ogImage={server?.online ? shareCardUrl : undefined}
  ogImageSize={server?.online ? { width: 1240, height: 144 } : undefined}
  ogImageAlt={`${data.address} dans la liste des serveurs Minecraft`}
  discord={discordPreview}
  jsonLd={{
    '@context': 'https://schema.org',
    '@type': 'WebPage',
    name: `${data.address}, statut du serveur Minecraft`,
    url: pageUrl,
  }}
  breadcrumbs={[
    { name: 'Accueil', href: '/' },
    { name: 'Serveurs', href: '/servers' },
    { name: data.address, href: `/server/${encoded}` },
  ]}
/>

<main class="page">
  <nav class="crumbs" aria-label="Fil d’Ariane">
    <a href="/">Accueil</a><span aria-hidden="true">/</span><a href="/servers">Serveurs</a><span aria-hidden="true">/</span><span>{data.address}</span>
  </nav>

  <header class="head">
    <img class="favicon" src={server?.favicon || (data.error ? '/images/ui/server-not-found-v01.png' : '/images/ui/server-offline-v01.png')} alt="" width="64" height="64" />
    <div class="title">
      <h1>{data.address}</h1>
      <p class="meta">
        {#if server?.online}
          <span class="status online">En ligne</span>
        {:else if server}
          <span class="status offline">Hors ligne</span>
        {:else}
          <span class="status offline">Introuvable</span>
        {/if}
        {#if server}<span>{server.edition === 'bedrock' ? 'Bedrock' : 'Java'}</span>{/if}
        {#if version}<span>{version}</span>{/if}
      </p>
    </div>
    <div class="actions">
      <CopyButton text={data.address} label="Copier l’adresse" class="btn" />
      {#if server?.online}
        <button class="btn" type="button" aria-pressed={isLiked} onclick={toggleLike} disabled={likeLoading}>
          <Icon name="heart" size={16} />
          {isLiked ? 'Aimé' : 'J’aime'}
          <span class="count">{nf.format(likeCount)}</span>
        </button>
      {/if}
    </div>
  </header>

  <div class="edition">
    <span id="edition-label" class="muted">Édition</span>
    <div class="seg" role="group" aria-labelledby="edition-label">
      {#each EDITIONS as item}
        <a
          class="btn btn-sm"
          class:active={data.edition === item.value}
          aria-current={data.edition === item.value ? 'true' : undefined}
          href={item.value === 'auto' ? `/server/${encoded}` : `/server/${encoded}?type=${item.value}`}
          data-sveltekit-noscroll>{item.label}</a
        >
      {/each}
    </div>
  </div>

  {#if data.error}
    <section class="panel notice">
      <img src="/images/ui/server-not-found-v01.png" alt="" width="96" height="96" />
      <div>
        <h2>Serveur introuvable</h2>
        <p class="muted">{data.error}</p>
        <p class="muted">Vérifie l’orthographe de l’adresse, ou essaie l’édition Java ou Bedrock ci-dessus.</p>
      </div>
    </section>
  {:else if server}
    <div class="mp-list">
      <McServerRow
        name={data.address}
        favicon={server.favicon}
        motdHtml={server.motd?.html}
        online={players?.online}
        max={players?.max}
        latency={server.online ? (server.latency_ms ?? null) : false}
        side={server.online ? null : 'Hors ligne'}
      />
    </div>

    {#if !server.online}
      <p class="offline-note muted">
        Le serveur ne répond pas pour le moment. Il est peut-être éteint, en maintenance, ou derrière une autre adresse.
      </p>
    {/if}

    <div class="grid">
      <section class="page-section">
        <h2>Connexion</h2>
        <dl class="facts">
          <dt>Adresse</dt>
          <dd><span>{server.address.hostname}{server.address.port !== 25565 && server.address.port !== 19132 ? `:${server.address.port}` : ''}</span></dd>
          <dt>IP</dt>
          <dd><span>{server.address.ip ?? 'Inconnue'}</span>{#if server.address.ip}<CopyButton text={server.address.ip} label="" ariaLabel="Copier l’IP" class="btn btn-sm btn-icon" />{/if}</dd>
          <dt>Port</dt>
          <dd>{server.address.port}</dd>
          <dt>Enregistrement SRV</dt>
          <dd>{server.address.srv_record ? 'Oui' : 'Non'}</dd>
          <dt>Édition</dt>
          <dd>{server.edition === 'bedrock' ? 'Bedrock' : 'Java'}</dd>
          {#if version}
            <dt>Version</dt>
            <dd>{version}</dd>
          {/if}
          {#if server.version?.protocol}
            <dt>Protocole</dt>
            <dd>{server.version.protocol}</dd>
          {/if}
          {#if server.online && server.latency_ms != null}
            <dt>Latence</dt>
            <dd>{server.latency_ms} ms</dd>
          {/if}
        </dl>
      </section>

      <div class="side">
        {#if players}
          <section class="page-section">
            <h2>Joueurs</h2>
            <p class="big"><b>{nf.format(players.online)}</b> <span class="muted">sur {nf.format(players.max)}</span></p>
            <div class="meter" role="img" aria-label="{Math.round(fill)} % des places occupées"><i style="width: {fill}%"></i></div>
            {#if players.sample?.length}
              <h3>Connectés en ce moment</h3>
              <ul class="sample">
                {#each players.sample.slice(0, 12) as player}
                  <li><a class="chip" href="/player/{encodeURIComponent(player.name)}">{player.name}</a></li>
                {/each}
              </ul>
            {/if}
          </section>
        {/if}

        {#if server.popularity}
          <section class="page-section">
            <h2>Sur MCInfo</h2>
            <dl class="facts">
              <dt>Consultations</dt>
              <dd>{nf.format(viewCount)}</dd>
              <dt>J’aime</dt>
              <dd>{nf.format(likeCount)}</dd>
            </dl>
          </section>
        {/if}
      </div>
    </div>

    {#if server.online}
      <section class="page-section">
        <div class="section-head">
          <div>
            <h2>Image de statut</h2>
            <p>Mise à jour à chaque minute, à poser sur ton site, ton forum ou le README de ton serveur.</p>
          </div>
        </div>
        <img class="status-card" src="{data.apiBase}{cardPath}" alt="Statut de {data.address}" width="620" height="72" loading="lazy" />
        <div class="embeds">
          <div class="embed">
            <div class="embed-head"><h3>HTML</h3><CopyButton text={embedHtml} /></div>
            <pre class="sunken"><code>{embedHtml}</code></pre>
          </div>
          <div class="embed">
            <div class="embed-head"><h3>Markdown</h3><CopyButton text={embedMarkdown} /></div>
            <pre class="sunken"><code>{embedMarkdown}</code></pre>
          </div>
        </div>
      </section>
    {/if}
  {/if}
</main>

<style>
  .head {
    display: grid;
    grid-template-columns: 64px minmax(0, 1fr) auto;
    gap: var(--s3);
    align-items: center;
  }

  .favicon {
    width: 64px;
    height: 64px;
    image-rendering: pixelated;
  }

  .title {
    min-width: 0;
  }

  h1 {
    overflow-wrap: anywhere;
  }

  .meta {
    display: flex;
    flex-wrap: wrap;
    gap: 4px var(--s3);
    margin-top: 6px;
    color: var(--muted);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--s2);
    justify-content: flex-end;
  }

  .count {
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }

  .edition {
    display: flex;
    align-items: center;
    gap: var(--s3);
    margin: var(--s4) 0 var(--s3);
  }

  .notice {
    display: flex;
    gap: var(--s4);
    align-items: center;
    padding: var(--s4);
  }

  .notice img {
    image-rendering: pixelated;
    flex: none;
  }

  .notice p {
    margin-top: var(--s2);
  }

  .offline-note {
    margin-top: var(--s2);
  }

  .grid {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    gap: var(--s6);
    margin-top: var(--s6);
  }

  .grid .page-section {
    margin-top: 0;
  }

  .grid h2 {
    margin-bottom: var(--s2);
  }

  .side {
    display: grid;
    gap: var(--s5);
    align-content: start;
  }

  .big {
    font-size: 1.1rem;
  }

  .big b {
    font: 600 2rem/1 var(--font-display);
    color: var(--ink-strong);
  }

  h3 {
    margin: var(--s4) 0 var(--s2);
    font-size: 1rem;
  }

  .sample {
    display: flex;
    flex-wrap: wrap;
    gap: var(--s2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .status-card {
    display: block;
    max-width: 100%;
    height: auto;
    image-rendering: pixelated;
  }

  .embeds {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    gap: var(--s4);
    margin-top: var(--s4);
  }

  .embed {
    min-width: 0;
  }

  .embed-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s2);
    margin-bottom: var(--s2);
  }

  .embed-head h3 {
    margin: 0;
  }

  .embed pre {
    margin: 0;
    padding: var(--s3);
    font-size: 0.85rem;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  @media (max-width: 760px) {
    .head {
      grid-template-columns: 48px minmax(0, 1fr);
    }

    .favicon {
      width: 48px;
      height: 48px;
    }

    .actions {
      grid-column: 1 / -1;
      justify-content: flex-start;
    }

    .grid,
    .embeds {
      grid-template-columns: minmax(0, 1fr);
      gap: var(--s5);
    }
  }
</style>
