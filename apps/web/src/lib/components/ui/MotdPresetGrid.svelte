<script lang="ts">
  import type { Edition, MotdPreset } from '$lib/utils/motd';
  import { MOTD_PRESETS, toPreviewHtml, parseLegacyString } from '$lib/utils/motd';
  import '$lib/components/editor/mc-text.css';

  let {
    edition = 'java',
    onselect,
  }: {
    edition?: Edition;
    onselect?: (preset: MotdPreset) => void;
  } = $props();

  const filteredPresets = $derived(
    MOTD_PRESETS.filter(
      (p) => p.edition === 'both' || p.edition === edition,
    ),
  );

  function presetToHtml(motd: string): string {
    const lines = motd.split('\n');
    return lines
      .map((line) => toPreviewHtml(parseLegacyString(line)))
      .join('<br>');
  }
</script>

<!-- Chaque modèle s'affiche comme une ligne de la liste multijoueur du jeu (.mp-list d'app.css). -->
<div class="mp-list presets">
  {#each filteredPresets as preset (preset.name)}
    <button
      type="button"
      class="mp-row preset"
      onclick={() => onselect?.(preset)}
      title={preset.description}
    >
      <span class="mp-name mc-shadow">{preset.name}</span>
      <span class="mp-motd mc-shadow">{@html presetToHtml(preset.motd)}</span>
    </button>
  {/each}
</div>

<style>
  .presets {
    display: grid;
    min-width: 0;
  }

  .preset {
    grid-template-columns: minmax(0, 1fr);
    gap: 0;
    width: 100%;
    min-width: 0;
    background: none;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }


  .preset:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: 0;
  }

  .mp-name,
  .mp-motd {
    display: block;
  }
</style>
