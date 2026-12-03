<script lang="ts">
  import { goto } from '$app/navigation';
  import SEO from '$lib/components/SEO.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import PageHeader from '$lib/components/ui/PageHeader.svelte';
  import SkinGrid from '$lib/components/ui/SkinGrid.svelte';
  import type { PageData } from './$types';

  let { data }: { data: PageData } = $props();

  let query = $state('');

  function submitSearch(event: SubmitEvent) {
    event.preventDefault();
    const clean = query.trim();
    if (clean) goto(`/player/${encodeURIComponent(clean)}`);
  }
</script>

<SEO
  title="Skins Minecraft en 3D, cherche un joueur"
  description="Entre un pseudo Minecraft pour voir son skin en 3D, ses capes Mojang et OptiFine et son UUID, et télécharger le skin en PNG. Les skins les plus consultés et les derniers vus."
  canonical="/skins"
  breadcrumbs={[
    { name: 'Accueil', href: '/' },
    { name: 'Joueurs', href: '/skins' },
  ]}
/>

<main class="page">
  <PageHeader
    title="Joueurs et skins"
    crumbs={[{ name: 'Accueil', href: '/' }, { name: 'Joueurs' }]}
    lead="Entre un pseudo Minecraft Java : son skin en 3D, ses capes, son UUID et le fichier PNG à télécharger."
  />

  <form class="search-form" role="search" onsubmit={submitSearch}>
    <label class="field">
      <Icon name="search" />
      <span class="sr-only">Pseudo Minecraft</span>
      <input bind:value={query} placeholder="Notch, Dream, PedroKarim64" autocomplete="off" spellcheck="false" maxlength="36" />
    </label>
    <button class="btn btn-primary" type="submit">Voir le skin</button>
  </form>

  {#if data.popularPlayers.length}
    <section class="page-section">
      <h2>Les plus consultés</h2>
      <SkinGrid players={data.popularPlayers} apiBase={data.apiBase} />
    </section>
  {/if}

  {#if data.recentPlayers.length}
    <section class="page-section">
      <h2>Vus récemment</h2>
      <SkinGrid players={data.recentPlayers} apiBase={data.apiBase} />
    </section>
  {/if}

  {#if !data.popularPlayers.length && !data.recentPlayers.length}
    <p class="empty page-section">La liste des joueurs ne répond pas pour le moment. La recherche ci-dessus marche toujours.</p>
  {/if}

  <section class="page-section prose">
    <h2>D’où viennent les skins</h2>
    <p>
      MCInfo demande le profil du joueur aux serveurs de Mojang : son UUID, son skin, son modèle (bras larges ou bras
      fins) et sa cape officielle. Les capes OptiFine et LabyMod viennent de leurs propres serveurs. Le rendu 3D est
      calculé par l’API de MCInfo, que tu peux appeler toi aussi : la
      <a class="link" href="/docs">documentation</a> donne les adresses et les paramètres.
    </p>
  </section>
</main>

