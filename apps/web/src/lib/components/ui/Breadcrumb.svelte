<script lang="ts">
  /** Fil d'Ariane : la classe `.crumbs` de app.css, en liste ordonnée. */
  type Crumb = { label: string; href?: string };

  let {
    items,
    separator = '/',
  }: {
    items: Crumb[];
    separator?: string;
  } = $props();
</script>

<nav class="breadcrumb" aria-label="Fil d’Ariane">
  <ol class="crumbs">
    {#each items as item, i}
      <li>
        {#if item.href && i < items.length - 1}
          <a href={item.href}>{item.label}</a>
        {:else}
          <span class="current" aria-current={i === items.length - 1 ? 'page' : undefined}>{item.label}</span>
        {/if}
      </li>
      {#if i < items.length - 1}
        <li class="sep" aria-hidden="true">{separator}</li>
      {/if}
    {/each}
  </ol>
</nav>

<style>
  .crumbs {
    align-items: center;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .crumbs li {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .current {
    color: var(--ink);
    font-weight: 700;
  }
</style>
