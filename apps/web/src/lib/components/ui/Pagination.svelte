<script lang="ts">
  /** Pagination : des `.btn-sm`, la page courante enfoncée, flèches pixel aux extrémités. */
  import Icon from './Icon.svelte';

  let {
    current = $bindable(1),
    total,
    perPage = 20,
    onchange,
  }: {
    current?: number;
    total: number;
    perPage?: number;
    onchange?: (page: number) => void;
  } = $props();

  const totalPages = $derived(Math.max(1, Math.ceil(total / perPage)));

  const pages = $derived.by(() => {
    const p: (number | '...')[] = [];
    const tp = totalPages;
    const c = current;
    if (tp <= 7) {
      for (let i = 1; i <= tp; i++) p.push(i);
    } else {
      p.push(1);
      if (c > 3) p.push('...');
      const start = Math.max(2, c - 1);
      const end = Math.min(tp - 1, c + 1);
      for (let i = start; i <= end; i++) p.push(i);
      if (c < tp - 2) p.push('...');
      p.push(tp);
    }
    return p;
  });

  function go(page: number) {
    if (page < 1 || page > totalPages || page === current) return;
    current = page;
    onchange?.(page);
  }
</script>

<nav class="pagination" aria-label="Pagination">
  <button class="btn btn-sm btn-icon" type="button" disabled={current <= 1} onclick={() => go(current - 1)} aria-label="Page précédente">
    <Icon name="chevron-left" size={16} />
  </button>

  {#each pages as p}
    {#if p === '...'}
      <span class="pg-dots" aria-hidden="true">…</span>
    {:else}
      <button
        class="btn btn-sm pg-num"
        class:active={p === current}
        type="button"
        onclick={() => go(p)}
        aria-current={p === current ? 'page' : undefined}
      >{p}</button>
    {/if}
  {/each}

  <button class="btn btn-sm btn-icon" type="button" disabled={current >= totalPages} onclick={() => go(current + 1)} aria-label="Page suivante">
    <Icon name="chevron-right" size={16} />
  </button>
</nav>

<style>
  .pagination {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--s1);
    min-width: 0;
  }

  .pg-num {
    min-width: 32px;
  }

  .pg-dots {
    padding: 0 var(--s1);
    color: var(--muted);
  }
</style>
