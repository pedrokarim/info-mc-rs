<script lang="ts">
  import CopyButton from '$lib/components/ui/CopyButton.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import { mapState, setCenter } from '$lib/stores/seed-map.svelte';

  function close() {
    mapState.selectedMarker = null;
  }

  function teleport() {
    if (!mapState.selectedMarker) return;
    setCenter(mapState.selectedMarker.x, mapState.selectedMarker.z);
  }
</script>

{#if mapState.selectedMarker}
  {@const marker = mapState.selectedMarker}
  <div class="marker-info panel">
    <div class="header">
      <span class="name">{marker.name}</span>
      <button type="button" class="btn btn-sm btn-icon" onclick={close} aria-label="Fermer" title="Fermer">
        <Icon name="close" size={16} />
      </button>
    </div>
    <dl class="facts">
      <dt>Bloc</dt>
      <dd>{marker.x}, {marker.z}</dd>
      <dt>Chunk</dt>
      <dd>{Math.floor(marker.x / 16)}, {Math.floor(marker.z / 16)}</dd>
      {#if marker.biome}
        <dt>Biome</dt>
        <dd>{marker.biome}</dd>
      {/if}
    </dl>
    <div class="actions">
      <CopyButton text="{marker.x} {marker.z}" label="Copier les coordonnées" />
      <button type="button" class="btn btn-sm" onclick={teleport}>Centrer la carte</button>
    </div>
  </div>
{/if}

<style>
  /* Fiche posée sur la carte : panneau flottant, il prend l'ombre des menus. */
  .marker-info {
    position: absolute;
    top: var(--s3);
    right: var(--s3);
    z-index: 20;
    display: grid;
    gap: var(--s3);
    width: min(320px, calc(100% - var(--s5)));
    padding: var(--s3);
    box-shadow: var(--bevel-panel), var(--shadow-pop);
  }

  .header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s2);
    min-width: 0;
  }

  .name {
    min-width: 0;
    overflow-wrap: anywhere;
    color: var(--ink-strong);
    font-weight: 700;
  }

  .header .btn {
    flex: none;
  }

  .facts dt,
  .facts dd {
    padding: var(--s1) 0;
    font-size: 0.9rem;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--s2);
  }
</style>
