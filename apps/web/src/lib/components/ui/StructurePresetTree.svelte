<script lang="ts">
  import { STRUCTURE_PRESETS } from '$lib/data/structure-presets';
  import Icon from './Icon.svelte';

  let {
    onselect,
  }: {
    onselect?: (path: string) => void;
  } = $props();

  let expandedFolders = $state<Set<string>>(new Set());

  function toggleFolder(name: string) {
    if (expandedFolders.has(name)) {
      expandedFolders.delete(name);
    } else {
      expandedFolders.add(name);
    }
    expandedFolders = new Set(expandedFolders);
  }
</script>

<div class="preset-tree">
  <h3 class="tree-title">Structures du jeu</h3>
  <div class="tree-list">
    {#each STRUCTURE_PRESETS as folder}
      <button
        type="button"
        class="folder-header"
        aria-expanded={expandedFolders.has(folder.name)}
        onclick={() => toggleFolder(folder.name)}
      >
        <span class="folder-arrow" class:open={expandedFolders.has(folder.name)}><Icon name="chevron-right" size={16} /></span>
        <span class="folder-label">{folder.label}</span>
        <span class="folder-count">{folder.files.length}</span>
      </button>

      {#if expandedFolders.has(folder.name)}
        <div class="folder-children">
          {#each folder.files as file}
            <button type="button" class="file-item" title={file.name} onclick={() => onselect?.(`/structures/${file.path}`)}>
              <Icon name="file" size={16} />
              <span class="file-name">{file.name}</span>
            </button>
          {/each}
        </div>
      {/if}
    {/each}
  </div>
</div>

<style>
  .preset-tree {
    display: grid;
    gap: var(--s2);
    min-width: 0;
  }

  .tree-title {
    font-size: 1.05rem;
  }

  .tree-list {
    display: grid;
    max-height: 300px;
    overflow-y: auto;
  }

  .folder-header,
  .file-item {
    display: flex;
    align-items: center;
    gap: var(--s2);
    width: 100%;
    min-width: 0;
    min-height: 32px;
    padding: 0 var(--s2);
    border: 0;
    background: transparent;
    font-family: var(--font-ui);
    text-align: left;
    cursor: pointer;
    transition: background-color var(--ease);
  }

  .folder-header {
    color: var(--ink-strong);
    font-size: 0.92rem;
    font-weight: 700;
  }

  .folder-header:hover,
  .file-item:hover {
    background: var(--hover);
  }

  .folder-arrow {
    display: inline-flex;
    flex: none;
    color: var(--muted);
  }

  .folder-arrow.open {
    transform: rotate(90deg);
  }

  .folder-label {
    flex: 1;
    min-width: 0;
  }

  .folder-count {
    color: var(--muted);
    font-weight: 400;
    font-variant-numeric: tabular-nums;
  }

  .folder-children {
    display: grid;
    margin-left: var(--s3);
    padding-left: var(--s2);
    border-left: 2px solid var(--divider);
  }

  .file-item {
    color: var(--ink);
    font-size: 0.88rem;
  }

  .file-item :global(.icon) {
    color: var(--muted);
  }

  .file-name {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
