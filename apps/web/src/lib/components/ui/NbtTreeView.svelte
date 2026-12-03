<script lang="ts">
  import type { NbtTag } from '$lib/utils/nbt-parser';
  import NbtTreeView from './NbtTreeView.svelte';
  import Icon from './Icon.svelte';

  let {
    tag,
    depth = 0,
  }: {
    tag: NbtTag;
    depth?: number;
  } = $props();

  let expanded = $state(depth < 2);

  const hasChildren = $derived(tag.children && tag.children.length > 0);

  const typeIcon: Record<string, string> = {
    compound: '{}',
    list: '[]',
    byte: 'b',
    short: 's',
    int: '#',
    long: 'L',
    float: 'f',
    double: 'd',
    string: '"',
    byteArray: '[B]',
    intArray: '[I]',
    longArray: '[L]',
  };

  /* Une couleur par famille de type, prise dans les jetons pour rester lisible dans les deux
     thèmes : petits entiers, grands entiers, décimaux, textes, conteneurs. */
  const typeColor: Record<string, string> = {
    compound: 'var(--muted)',
    list: 'var(--muted)',
    byte: 'var(--warn)',
    short: 'var(--warn)',
    int: 'var(--info)',
    long: 'var(--info)',
    float: 'var(--accent)',
    double: 'var(--accent)',
    string: 'var(--ok)',
    byteArray: 'var(--warn)',
    intArray: 'var(--info)',
    longArray: 'var(--info)',
  };
</script>

<div class="nbt-node" style="padding-left: calc({depth} * var(--s3))">
  <button
    type="button"
    class="node-header"
    class:expandable={hasChildren}
    aria-expanded={hasChildren ? expanded : undefined}
    onclick={() => { if (hasChildren) expanded = !expanded; }}
  >
    {#if hasChildren}
      <span class="arrow" class:open={expanded}><Icon name="chevron-right" size={16} /></span>
    {:else}
      <span class="arrow"></span>
    {/if}

    <span class="type-badge" style="color: {typeColor[tag.type] ?? 'var(--muted)'}">
      {typeIcon[tag.type] ?? '?'}
    </span>

    <span class="node-name">{tag.name}</span>

    {#if !hasChildren}
      {@const shown = tag.type === 'string' ? `"${tag.value}"` : String(tag.value)}
      <span class="node-value" style="color: {typeColor[tag.type] ?? 'var(--ink)'}" title={shown}>{shown}</span>
    {:else}
      <span class="node-count">{tag.value}</span>
    {/if}
  </button>

  {#if expanded && hasChildren}
    <div class="node-children">
      {#each tag.children! as child (child.name)}
        <NbtTreeView tag={child} depth={depth + 1} />
      {/each}
    </div>
  {/if}
</div>

<style>
  /* L'arbre montre le contenu brut du fichier : il garde la police du code. */
  .nbt-node {
    min-width: 0;
    font-size: 0.85rem;
  }

  .node-header {
    display: flex;
    align-items: center;
    gap: var(--s1);
    width: 100%;
    min-width: 0;
    min-height: 24px;
    padding: 0 var(--s1);
    border: 0;
    background: transparent;
    color: var(--ink);
    font-family: var(--font-code);
    font-size: inherit;
    text-align: left;
    cursor: default;
    transition: background-color var(--ease);
  }

  .node-header.expandable {
    cursor: pointer;
  }

  .node-header.expandable:hover {
    background: var(--hover);
  }

  .arrow {
    display: inline-flex;
    flex: none;
    width: 16px;
    color: var(--muted);
  }

  .arrow.open {
    transform: rotate(90deg);
  }

  .type-badge {
    flex: none;
    min-width: var(--s4);
    font-weight: 700;
    text-align: center;
  }

  .node-name {
    flex: none;
    color: var(--ink-strong);
    font-weight: 700;
    white-space: nowrap;
  }

  .node-value {
    flex: 1 1 auto;
    min-width: 0;
    margin-left: var(--s1);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .node-count {
    margin-left: var(--s1);
    color: var(--muted);
  }

  .node-children {
    margin-left: var(--s2);
    border-left: 2px solid var(--divider);
  }
</style>
