<script lang="ts">
  import CapePreview from './CapePreview.svelte';
  import { RARITY_CONFIG, capeRarity, formatReleaseDate } from '$lib/data/capes-catalog';
  import type { CapeInfo } from '$lib/data/capes-catalog';

  let {
    cape,
    view = 'flat',
    onclick,
  }: {
    cape: CapeInfo;
    /** `flat` : la face avant de la texture ; `3d` : le rendu figé de scripts/capes/render-3d.mjs. */
    view?: 'flat' | '3d';
    onclick?: () => void;
  } = $props();

  const rarity = $derived(RARITY_CONFIG[capeRarity(cape)]);
</script>

<button class="cape-card" type="button" {onclick} aria-label="{cape.name}, {rarity.label.toLowerCase()} : voir le détail">
  <span class="preview sunken">
    {#if view === '3d'}
      <img src="/images/skins/capes/3d/{cape.id}.webp" alt="" width="150" height="200" loading="lazy" decoding="async" />
    {:else}
      <CapePreview url="/images/skins/capes/{cape.file}" scale={8} />
    {/if}
  </span>
  <span class="info">
    <span class="name">{cape.name}</span>
    <span class="status" style="color: {rarity.color}">{rarity.label}</span>
    <span class="date">{formatReleaseDate(cape.releasedAt)}</span>
    <span class="desc">{cape.description}</span>
  </span>
</button>

<style>
  .cape-card {
    display: grid;
    grid-template-rows: auto 1fr;
    width: 100%;
    padding: 0;
    border: 2px solid var(--edge);
    background: var(--panel);
    box-shadow: var(--bevel-panel);
    color: var(--ink);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  .cape-card:hover {
    background: var(--raised);
  }

  .cape-card:focus-visible {
    outline: 3px solid var(--focus);
    outline-offset: 2px;
  }

  /* Même hauteur d'aperçu pour la vue plate et la vue 3D : les textes commencent tous au même endroit. */
  .preview {
    display: grid;
    place-items: center;
    height: 200px;
    margin: var(--s3) var(--s3) 0;
  }

  .preview img {
    max-height: 100%;
    width: auto;
  }

  .info {
    display: grid;
    grid-template-rows: auto auto auto 1fr;
    align-content: start;
    gap: var(--s1);
    min-width: 0;
    padding: var(--s3);
  }

  .name {
    overflow: hidden;
    color: var(--ink-strong);
    font-size: 1.05rem;
    font-weight: 700;
    line-height: 1.3;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .status,
  .date {
    font-size: 0.85rem;
    line-height: 1.4;
  }

  .status {
    gap: 6px;
  }

  .status::before {
    width: 8px;
    height: 8px;
  }

  .date {
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }

  .desc {
    display: -webkit-box;
    margin-top: var(--s2);
    overflow: hidden;
    color: var(--muted);
    font-size: 0.88rem;
    line-height: 1.45;
    max-height: calc(3 * 1.45em);
    -webkit-line-clamp: 3;
    line-clamp: 3;
    -webkit-box-orient: vertical;
  }
</style>
