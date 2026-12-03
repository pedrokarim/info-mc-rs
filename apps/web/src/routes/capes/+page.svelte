<script lang="ts">
  import { onMount } from 'svelte';
  import CapeCard from '$lib/components/ui/CapeCard.svelte';
  import CapeDetailModal from '$lib/components/ui/CapeDetailModal.svelte';
  import PageHeader from '$lib/components/ui/PageHeader.svelte';
  import SEO from '$lib/components/SEO.svelte';
  import {
    CAPES_CATALOG,
    CAPES_SYNCED_AT,
    CATEGORIES,
    SORTS,
    formatReleaseDate,
    sortCapes,
  } from '$lib/data/capes-catalog';
  import type { CapeInfo, CapeSort } from '$lib/data/capes-catalog';

  type View = 'flat' | '3d';
  const VIEW_STORAGE_KEY = 'capes-view';

  let activeCategory = $state<string>('all');
  let sort = $state<CapeSort>('newest');
  let view = $state<View>('flat');
  let selectedCape = $state<CapeInfo | null>(null);

  const counts = $derived(
    Object.fromEntries(
      CATEGORIES.map((cat) => [
        cat.id,
        cat.id === 'all' ? CAPES_CATALOG.length : CAPES_CATALOG.filter((c) => c.category === cat.id).length,
      ]),
    ),
  );

  const visible = $derived(
    sortCapes(
      activeCategory === 'all' ? CAPES_CATALOG : CAPES_CATALOG.filter((c) => c.category === activeCategory),
      sort,
    ),
  );

  const newest = sortCapes(CAPES_CATALOG, 'newest')[0];
  const oldest = sortCapes(CAPES_CATALOG, 'oldest')[0];

  onMount(() => {
    const saved = localStorage.getItem(VIEW_STORAGE_KEY);
    if (saved === 'flat' || saved === '3d') view = saved;
  });

  function setView(next: View) {
    view = next;
    localStorage.setItem(VIEW_STORAGE_KEY, next);
  }
</script>

<SEO
  title="Les {CAPES_CATALOG.length} capes officielles de Minecraft"
  description="Les {CAPES_CATALOG.length} capes officielles de Minecraft, de la cape Mojang de 2010 aux dernières sorties : date, façon de l’obtenir, nombre de joueurs qui la portent et aperçu 3D."
  canonical="/capes"
  breadcrumbs={[
    { name: 'Accueil', href: '/' },
    { name: 'Capes', href: '/capes' },
  ]}
/>

<main class="page">
  <PageHeader title="Capes officielles" crumbs={[{ name: 'Accueil', href: '/' }, { name: 'Capes' }]}>
    {#snippet intro()}
      <p>
        Les {CAPES_CATALOG.length} capes de Minecraft, sorties entre {formatReleaseDate(oldest.releasedAt.slice(0, 7))} et
        {formatReleaseDate(newest.releasedAt.slice(0, 7))}. Nombre de joueurs relevé sur NameMC le {formatReleaseDate(CAPES_SYNCED_AT)}.
      </p>
    {/snippet}
  </PageHeader>

  <div class="toolbar">
    <div class="seg filters" role="group" aria-label="Catégorie">
      {#each CATEGORIES as cat}
        <button class="btn btn-sm" type="button" aria-pressed={activeCategory === cat.id} onclick={() => (activeCategory = cat.id)}>
          {cat.label}<span class="count">{counts[cat.id]}</span>
        </button>
      {/each}
    </div>

    <div class="toolbar-end">
      <label class="sort">
        <span class="muted">Trier par</span>
        <select class="select" bind:value={sort}>
          {#each SORTS as option}
            <option value={option.id}>{option.label}</option>
          {/each}
        </select>
      </label>

      <div class="seg" role="group" aria-label="Affichage des capes">
        <button class="btn btn-sm" type="button" aria-pressed={view === 'flat'} onclick={() => setView('flat')}>Texture</button>
        <button class="btn btn-sm" type="button" aria-pressed={view === '3d'} onclick={() => setView('3d')}>Portée</button>
      </div>
    </div>
  </div>

  {#if visible.length === 0}
    <p class="empty">Aucune cape dans cette catégorie.</p>
  {:else}
    <ul class="grid">
      {#each visible as cape (cape.id)}
        <li><CapeCard {cape} {view} onclick={() => (selectedCape = cape)} /></li>
      {/each}
    </ul>
  {/if}
</main>

<CapeDetailModal bind:cape={selectedCape} />

<style>
  .toolbar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--s3);
    margin-bottom: var(--s4);
  }

  /* Six catégories : sur un écran étroit, la rangée défile plutôt que de passer à la ligne. */
  .filters {
    max-width: 100%;
    overflow-x: auto;
    overflow-y: hidden;
    padding-bottom: 2px;
  }

  .filters .btn {
    flex: none;
    gap: var(--s2);
  }

  .count {
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }

  .toolbar-end {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--s3);
  }

  .sort {
    display: flex;
    align-items: center;
    gap: var(--s2);
    font-size: 0.9rem;
  }

  .sort .select {
    width: auto;
    min-height: 32px;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 210px), 1fr));
    gap: var(--s3);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .grid li {
    display: grid;
    min-width: 0;
  }
</style>
