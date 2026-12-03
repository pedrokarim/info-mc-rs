<script lang="ts">
  import { browser } from '$app/environment';
  import SEO from '$lib/components/SEO.svelte';
  import { field } from '$lib/discord-embed';
  import CapePreview from '$lib/components/ui/CapePreview.svelte';
  import CopyButton from '$lib/components/ui/CopyButton.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import SkinViewer3D from '$lib/components/ui/SkinViewer3D.svelte';
  import { SITE_URL } from '$lib/site';
  import type { PageData } from './$types';

  let { data }: { data: PageData } = $props();

  const nf = new Intl.NumberFormat('fr-FR');
  const df = new Intl.DateTimeFormat('fr-FR', { dateStyle: 'long' });

  const player = $derived(data.player);
  const encoded = $derived(encodeURIComponent(data.username));
  const isSlim = $derived(player?.skin?.model === 'slim');
  const optifineUrl = $derived(player?.optifine_cape?.url ? `${data.apiBase}${player.optifine_cape.url}` : undefined);
  const capeUrl = $derived(player?.cape?.url ?? optifineUrl);

  function renderPath(type: 'full' | 'face', size: number): string {
    return `/api/v1/render/${encoded}?type=${type}&size=${size}&overlay=true`;
  }
  const render3dPath = $derived(`/api/v1/render3d/${encoded}?width=600&height=600&theta=30&phi=21`);

  const renders = $derived([
    { name: 'Visage', path: renderPath('face', 128), width: 128, height: 128 },
    { name: 'Corps en 2D', path: renderPath('full', 256), width: 128, height: 256 },
    { name: 'Corps en 3D', path: render3dPath, width: 200, height: 200 },
  ]);

  const capeNames = $derived(
    [player?.cape && 'Mojang', player?.optifine_cape && 'OptiFine', player?.labymod_cape && 'LabyMod'].filter(Boolean).join(', ') || 'Aucune',
  );

  let viewMode = $state<'3d' | '2d'>('3d');
  let animPaused = $state(false);
  let backEquipment = $state<'cape' | 'elytra' | 'none'>('cape');
  let isFavorite = $state(false);
  let favoriteLoading = $state(false);
  let isLiked = $state(false);
  let likeLoading = $state(false);
  let likeCount = $state(0);
  let viewCount = $state(0);

  // Un autre joueur : la vue revient à son état de départ.
  $effect(() => {
    data.username;
    viewMode = '3d';
    animPaused = false;
    backEquipment = 'cape';
  });

  $effect(() => {
    likeCount = data.player?.popularity?.likes ?? 0;
    viewCount = data.player?.popularity?.views ?? 0;
    if (!data.player?.uuid) return;
    fetch(`${data.apiBase}/api/v1/favorites/${data.player.uuid}`)
      .then((r) => r.json())
      .then((d) => (isFavorite = d.favorited === true))
      .catch(() => (isFavorite = false));
    fetch(`${data.apiBase}/api/v1/player/${data.player.uuid}/like`)
      .then((r) => r.json())
      .then((d) => (isLiked = d.liked === true))
      .catch(() => (isLiked = false));
  });

  async function toggleFavorite() {
    if (!data.player?.uuid || favoriteLoading) return;
    favoriteLoading = true;
    const was = isFavorite;
    isFavorite = !was;
    try {
      const res = was
        ? await fetch(`${data.apiBase}/api/v1/favorites/${data.player.uuid}`, { method: 'DELETE' })
        : await fetch(`${data.apiBase}/api/v1/favorites/${data.player.uuid}`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ username: data.player.username }),
          });
      if (!res.ok) throw new Error(String(res.status));
    } catch {
      isFavorite = was;
    } finally {
      favoriteLoading = false;
    }
  }

  async function toggleLike() {
    if (!data.player?.uuid || likeLoading) return;
    likeLoading = true;
    const was = isLiked;
    isLiked = !was;
    likeCount += was ? -1 : 1;
    try {
      const res = await fetch(`${data.apiBase}/api/v1/player/${data.player.uuid}/like`, { method: was ? 'DELETE' : 'POST' });
      if (!res.ok) throw new Error(String(res.status));
    } catch {
      isLiked = was;
      likeCount += was ? 1 : -1;
    } finally {
      likeLoading = false;
    }
  }

  // Aperçu des liens partagés : le joueur en 3D en vignette, à droite du texte.
  const discordPreview = $derived(
    player
      ? {
          title: player.username,
          description: `Son skin Minecraft en 3D, à faire tourner et à télécharger.`,
          lines: [[field('Bras', isSlim ? 'fins (Alex)' : 'larges (Steve)'), field('Capes', capeNames)].join(' · ')],
          thumbnail: `/api/v1/render3d/${encoded}?width=240&height=360&theta=30&phi=15`,
          thumbnailAlt: `${player.username} en 3D`,
          buttons: [
            { label: 'Voir le skin en 3D', url: `/player/${encoded}` },
            ...(player.skin?.url ? [{ label: 'Télécharger le skin', url: player.skin.url.replace(/^http:/, 'https:') }] : []),
          ],
        }
      : undefined,
  );
</script>

<SEO
  title={`${data.username}, skin Minecraft en 3D`}
  description={player
    ? `Le skin Minecraft de ${player.username} en 3D, à faire tourner et à télécharger en PNG. Modèle ${isSlim ? 'à bras fins' : 'à bras larges'}, capes : ${capeNames}. UUID et rendus à intégrer.`
    : `Skin Minecraft de ${data.username} en 3D, ses capes et son UUID.`}
  canonical={`/player/${encoded}`}
  ogImage={player ? render3dPath : undefined}
  ogImageSize={player ? { width: 600, height: 600 } : undefined}
  ogImageAlt={`Le skin Minecraft de ${data.username} en 3D`}
  twitterCard={player ? 'summary' : 'summary_large_image'}
  discord={discordPreview}
  jsonLd={{
    '@context': 'https://schema.org',
    '@type': 'ProfilePage',
    name: `${data.username}, skin Minecraft`,
    url: `${SITE_URL}/player/${encoded}`,
    mainEntity: {
      '@type': 'Person',
      name: data.username,
      ...(player?.uuid ? { identifier: player.uuid } : {}),
    },
  }}
  breadcrumbs={[
    { name: 'Accueil', href: '/' },
    { name: 'Joueurs', href: '/skins' },
    { name: data.username, href: `/player/${encoded}` },
  ]}
/>

<main class="page">
  <nav class="crumbs" aria-label="Fil d’Ariane">
    <a href="/">Accueil</a><span aria-hidden="true">/</span><a href="/skins">Joueurs</a><span aria-hidden="true">/</span><span>{data.username}</span>
  </nav>

  {#if !player}
    <header class="head">
      <img class="face" src="/images/ui/player-not-found-v01.png" alt="" width="64" height="64" />
      <div class="title">
        <h1>{data.username}</h1>
        <p class="meta"><span class="status offline">{data.notFound ? 'Joueur introuvable' : 'Profil indisponible'}</span></p>
      </div>
    </header>
    <section class="panel notice">
      <p>{data.error}</p>
      <p class="muted">
        {data.notFound
          ? 'Aucun compte Minecraft Java ne porte ce pseudo. Vérifie l’orthographe : les majuscules ne comptent pas, les espaces et les accents ne sont pas permis.'
          : 'Réessaie dans un instant.'}
      </p>
    </section>
  {:else}
    <header class="head">
      <img class="face" src="{data.apiBase}{renderPath('face', 64)}" alt="" width="64" height="64" />
      <div class="title">
        <h1>{player.username}</h1>
        <p class="meta">
          <span>{isSlim ? 'Bras fins (Alex)' : 'Bras larges (Steve)'}</span>
          <span>Capes : {capeNames}</span>
        </p>
      </div>
      <div class="actions">
        {#if player.skin?.url}
          <a class="btn btn-primary" href={player.skin.url} download="{player.username}.png"><Icon name="download" size={16} />Télécharger le skin</a>
        {/if}
        <button class="btn" type="button" aria-pressed={isLiked} onclick={toggleLike} disabled={likeLoading}>
          <Icon name="heart" size={16} />{isLiked ? 'Aimé' : 'J’aime'}<span class="count">{nf.format(likeCount)}</span>
        </button>
        <button class="btn" type="button" aria-pressed={isFavorite} onclick={toggleFavorite} disabled={favoriteLoading}>
          <Icon name="flag" size={16} />{isFavorite ? 'En favori' : 'Favori'}
        </button>
      </div>
    </header>

    <div class="layout">
      <section class="viewer" aria-label="Aperçu du skin">
        <div class="stage sunken">
          {#if !player.skin?.url}
            <img src="/images/skins/skin-placeholder-full-v01.png" alt="Skin indisponible" width="240" height="360" />
          {:else if viewMode === '3d' && browser}
            {#key `${data.username}-${player.skin.url}`}
              <SkinViewer3D skinUrl={player.skin.url} {capeUrl} slim={isSlim} paused={animPaused} {backEquipment} width={260} height={380} />
            {/key}
          {:else}
            <img class="render-2d" src="{data.apiBase}{renderPath('full', 512)}" alt="Skin de {player.username} de face" width="190" height="380" />
          {/if}
        </div>

        {#if player.skin?.url}
          <div class="toolbar">
            <div class="seg" role="group" aria-label="Vue">
              <button class="btn btn-sm" type="button" aria-pressed={viewMode === '3d'} onclick={() => (viewMode = '3d')}>3D</button>
              <button class="btn btn-sm" type="button" aria-pressed={viewMode === '2d'} onclick={() => (viewMode = '2d')}>2D</button>
            </div>
            {#if capeUrl && viewMode === '3d'}
              <div class="seg" role="group" aria-label="Dans le dos">
                <button class="btn btn-sm" type="button" aria-pressed={backEquipment === 'cape'} onclick={() => (backEquipment = 'cape')}>Cape</button>
                <button class="btn btn-sm" type="button" aria-pressed={backEquipment === 'elytra'} onclick={() => (backEquipment = 'elytra')}>Élytres</button>
                <button class="btn btn-sm" type="button" aria-pressed={backEquipment === 'none'} onclick={() => (backEquipment = 'none')}>Rien</button>
              </div>
            {/if}
            {#if viewMode === '3d'}
              <button class="btn btn-sm btn-icon" type="button" onclick={() => (animPaused = !animPaused)} aria-label={animPaused ? 'Reprendre l’animation' : 'Mettre l’animation en pause'}>
                <Icon name={animPaused ? 'play' : 'pause'} size={16} />
              </button>
            {/if}
          </div>
          {#if viewMode === '3d'}<p class="hint faint">Fais glisser pour tourner autour du joueur.</p>{/if}
        {/if}
      </section>

      <div class="info">
        <section>
          <h2>Profil</h2>
          <dl class="facts">
            <dt>Pseudo</dt>
            <dd>{player.username}</dd>
            <dt>UUID</dt>
            <dd><code>{player.uuid}</code><CopyButton text={player.uuid} label="" ariaLabel="Copier l’UUID" class="btn btn-sm btn-icon" /></dd>
            <dt>Modèle</dt>
            <dd>{isSlim ? 'Bras fins (Alex)' : 'Bras larges (Steve)'}</dd>
            {#if player.popularity}
              <dt>Consultations</dt>
              <dd>{nf.format(viewCount)}</dd>
              <dt>Première visite</dt>
              <dd>{df.format(new Date(player.popularity.first_seen_at))}</dd>
            {/if}
          </dl>
        </section>

        {#if player.cape?.url || optifineUrl}
          <section>
            <h2>Capes</h2>
            <ul class="capes">
              {#if player.cape?.url}
                <li>
                  <span class="slot"><CapePreview url={player.cape.url} scale={6} /></span>
                  <span><b>Mojang</b><a class="link" href={player.cape.url} target="_blank" rel="noreferrer">Fichier PNG</a></span>
                </li>
              {/if}
              {#if optifineUrl}
                <li>
                  <span class="slot"><CapePreview url={optifineUrl} scale={6} /></span>
                  <span>
                    <b>OptiFine{player.optifine_cape?.active === false ? ', désactivée' : ''}</b>
                    <a class="link" href={optifineUrl} target="_blank" rel="noreferrer">Fichier PNG</a>
                  </span>
                </li>
              {/if}
            </ul>
            <p class="faint more"><a class="link" href="/capes">Toutes les capes officielles</a></p>
          </section>
        {/if}
      </div>
    </div>

    <section class="page-section">
      <div class="section-head">
        <div>
          <h2>Rendus pour ton site</h2>
          <p>Des images toujours à jour : si {player.username} change de skin, elles suivent.</p>
        </div>
        <a class="link" href="/docs">Tous les paramètres</a>
      </div>
      <ul class="renders">
        {#each renders as render}
          <li>
            <span class="slot"><img src="{data.apiBase}{render.path}" alt="{render.name} de {player.username}" width={render.width} height={render.height} loading="lazy" /></span>
            <div class="render-head"><h3>{render.name}</h3><CopyButton text="{SITE_URL}{render.path}" label="Copier l’URL" /></div>
            <code class="url">{SITE_URL}{render.path}</code>
          </li>
        {/each}
      </ul>
    </section>
  {/if}
</main>

<style>
  .head {
    display: grid;
    grid-template-columns: 64px minmax(0, 1fr) auto;
    gap: var(--s3);
    align-items: center;
  }

  .face {
    width: 64px;
    height: 64px;
    image-rendering: pixelated;
    border: 2px solid var(--edge);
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

  .notice {
    margin-top: var(--s4);
    padding: var(--s4);
  }

  .notice p + p {
    margin-top: var(--s2);
  }

  .layout {
    display: grid;
    grid-template-columns: minmax(0, 360px) minmax(0, 1fr);
    gap: var(--s6);
    margin-top: var(--s5);
    align-items: start;
  }

  .viewer {
    display: grid;
    gap: var(--s3);
    justify-items: center;
  }

  .stage {
    display: grid;
    place-items: center;
    width: 100%;
    min-height: 420px;
  }

  .stage img {
    max-width: 100%;
    height: auto;
    image-rendering: pixelated;
  }

  .toolbar {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: var(--s2);
  }

  .hint {
    font-size: 0.88rem;
  }

  .info {
    display: grid;
    gap: var(--s5);
    min-width: 0;
  }

  .info h2 {
    margin-bottom: var(--s2);
  }

  .facts code {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .capes,
  .renders {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .capes {
    display: flex;
    flex-wrap: wrap;
    gap: var(--s4);
  }

  .capes li {
    display: flex;
    gap: var(--s3);
    align-items: center;
  }

  .capes .slot {
    padding: 8px;
  }

  .capes b {
    display: block;
    color: var(--ink-strong);
  }

  .more {
    margin-top: var(--s3);
  }

  .renders {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--s4);
  }

  .renders li {
    display: grid;
    gap: var(--s2);
    min-width: 0;
  }

  .renders .slot {
    display: grid;
    place-items: center;
    height: 280px;
  }

  .renders .slot img {
    max-width: 100%;
    max-height: 256px;
    width: auto;
    height: auto;
    image-rendering: pixelated;
  }

  .render-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s2);
  }

  .render-head h3 {
    font-size: 1rem;
  }

  .url {
    color: var(--muted);
    font-size: 0.82rem;
    overflow-wrap: anywhere;
  }

  @media (max-width: 860px) {
    .layout {
      grid-template-columns: minmax(0, 1fr);
    }

    .renders {
      grid-template-columns: minmax(0, 1fr);
    }
  }

  @media (max-width: 760px) {
    .head {
      grid-template-columns: 48px minmax(0, 1fr);
    }

    .face {
      width: 48px;
      height: 48px;
    }

    .actions {
      grid-column: 1 / -1;
      justify-content: flex-start;
    }
  }
</style>
