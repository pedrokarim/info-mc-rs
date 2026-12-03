<script lang="ts">
  import { onMount } from 'svelte';
  import CapeCard from '$lib/components/ui/CapeCard.svelte';
  import CapeDetailModal from '$lib/components/ui/CapeDetailModal.svelte';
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

<svelte:head>
  <title>Capes Minecraft : les {CAPES_CATALOG.length} capes officielles — MCInfo</title>
  <meta
    name="description"
    content="Les {CAPES_CATALOG.length} capes officielles de Minecraft, de la cape Mojang de 2010 aux capes de 2026 : date de sortie, façon de l’obtenir, nombre de joueurs qui la portent et aperçu 3D."
  />
</svelte:head>

<main class="capes-page">
  <header class="page-header">
    <h1 class="page-title">Capes Minecraft</h1>
    <p class="page-subtitle">
      Les {CAPES_CATALOG.length} capes officielles de Minecraft, sorties entre
      {formatReleaseDate(oldest.releasedAt.slice(0, 7))} et {formatReleaseDate(newest.releasedAt.slice(0, 7))}.
      Nombre de joueurs relevé sur NameMC le {formatReleaseDate(CAPES_SYNCED_AT)}.
    </p>
  </header>

  <div class="toolbar">
    <div class="filters" role="group" aria-label="Catégorie">
      {#each CATEGORIES as cat}
        <button
          class="filter-btn"
          class:active={activeCategory === cat.id}
          aria-pressed={activeCategory === cat.id}
          onclick={() => (activeCategory = cat.id)}
        >
          {cat.label} <span class="filter-count">{counts[cat.id]}</span>
        </button>
      {/each}
    </div>

    <div class="toolbar-end">
      <label class="sort">
        <span>Trier</span>
        <select bind:value={sort}>
          {#each SORTS as option}
            <option value={option.id}>{option.label}</option>
          {/each}
        </select>
      </label>

      <div class="view-toggle" role="group" aria-label="Affichage des capes">
        <button class:active={view === 'flat'} aria-pressed={view === 'flat'} onclick={() => setView('flat')}>Plat</button>
        <button class:active={view === '3d'} aria-pressed={view === '3d'} onclick={() => setView('3d')}>3D</button>
      </div>
    </div>
  </div>

  <div class="capes-grid">
    {#each visible as cape (cape.id)}
      <CapeCard {cape} {view} onclick={() => (selectedCape = cape)} />
    {/each}
  </div>

  {#if visible.length === 0}
    <p class="empty-state">Aucune cape dans cette catégorie.</p>
  {/if}
</main>

<CapeDetailModal bind:cape={selectedCape} />

<style>
  .capes-page {
    width: var(--layout-width, min(1160px, calc(100% - 2rem)));
    margin: 0 auto;
    padding-top: 2rem;
    padding-bottom: 3rem;
  }

  .page-header { margin-bottom: 1.5rem; }

  .page-title {
    font-family: 'Teko', sans-serif;
    font-size: 2.6rem;
    font-weight: 600;
    color: var(--ink-0, #0f253a);
    margin: 0;
    line-height: 1;
  }

  .page-subtitle {
    max-width: 62ch;
    font-size: 0.95rem;
    line-height: 1.5;
    color: var(--ink-2, #5a7894);
    margin: 0.4rem 0 0;
  }

  .toolbar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 12px 24px;
    margin-bottom: 1.5rem;
  }

  .filters {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
    min-width: 0;
  }

  .filter-btn {
    padding: 6px 14px;
    border: 2px solid var(--line-0, rgba(46, 94, 143, 0.34));
    border-radius: 999px;
    background: transparent;
    color: var(--ink-1, #2d4a65);
    font-family: 'Chakra Petch', sans-serif;
    font-size: 0.78rem;
    font-weight: 600;
    cursor: pointer;
    transition: background var(--ease, 160ms ease), border-color var(--ease, 160ms ease), color var(--ease, 160ms ease);
  }
  .filter-btn:hover { border-color: var(--blue-0, #5e90ff); color: var(--blue-0, #5e90ff); }
  .filter-btn.active { background: var(--blue-0, #5e90ff); border-color: var(--blue-0, #5e90ff); color: #fff; }

  .filter-count {
    font-variant-numeric: tabular-nums;
    font-weight: 500;
    opacity: 0.7;
  }

  .toolbar-end {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .sort {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 0.8rem;
    font-weight: 600;
    color: var(--ink-2, #5a7894);
  }

  .sort select {
    padding: 5px 8px;
    border: 2px solid var(--line-0, rgba(46, 94, 143, 0.34));
    border-radius: var(--radius-sm, 8px);
    background: var(--surface-1, #edf5fa);
    color: var(--ink-0, #0f253a);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }

  .view-toggle {
    display: flex;
    border: 2px solid var(--line-0, rgba(46, 94, 143, 0.34));
    border-radius: var(--radius-sm, 8px);
    overflow: hidden;
  }
  .view-toggle button {
    padding: 5px 14px;
    border: none;
    background: transparent;
    color: var(--ink-1, #2d4a65);
    font-family: 'Chakra Petch', sans-serif;
    font-size: 0.78rem;
    font-weight: 600;
    cursor: pointer;
    transition: background 160ms ease, color 160ms ease;
  }
  .view-toggle button:hover { background: rgba(94, 144, 255, 0.08); }
  .view-toggle button.active { background: var(--blue-0, #5e90ff); color: #fff; }

  .capes-grid {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 16px;
  }

  .empty-state {
    text-align: center;
    color: var(--ink-2, #5a7894);
    padding: 3rem 0;
    font-size: 0.9rem;
  }

  @media (max-width: 980px) { .capes-grid { grid-template-columns: repeat(3, minmax(0, 1fr)); } }
  @media (max-width: 700px) { .capes-grid { grid-template-columns: repeat(2, minmax(0, 1fr)); } }
  @media (max-width: 460px) { .capes-grid { grid-template-columns: minmax(0, 1fr); } }
</style>
