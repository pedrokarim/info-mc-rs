<script lang="ts">
  import { mapState } from '$lib/stores/seed-map.svelte';
</script>

{#if mapState.hoverActive && mapState.seedValid && mapState.hoverBiome}
  <div class="tooltip panel">
    <span class="tooltip-biome">{mapState.hoverBiome}</span>
    <span class="tooltip-coords">{mapState.hoverWorldX}, {mapState.hoverWorldZ}</span>
    {#if mapState.hoverIsSlime}
      <span class="status" style="color: var(--ok)">Chunk à slimes</span>
    {/if}
  </div>
{/if}

<style>
  /* Infobulle posée sur la carte : panneau flottant, il prend l'ombre des menus. */
  .tooltip {
    position: absolute;
    top: var(--s2);
    right: var(--s2);
    z-index: 10;
    display: grid;
    gap: var(--s1);
    max-width: calc(100% - var(--s3));
    padding: var(--s2) var(--s3);
    box-shadow: var(--bevel-panel), var(--shadow-pop);
    pointer-events: none;
  }

  .tooltip-biome {
    overflow-wrap: anywhere;
    color: var(--ink-strong);
    font-weight: 700;
  }

  .tooltip-coords {
    color: var(--muted);
    font-size: 0.88rem;
    font-variant-numeric: tabular-nums;
  }

  .status {
    font-size: 0.88rem;
  }
</style>
