<script lang="ts">
  import { onMount } from 'svelte';
  import { PRESETS, loadPreset } from '$lib/stores/cape-editor.svelte';

  let canvasRefs: Record<string, HTMLCanvasElement> = {};

  function capeScale(h: number): number {
    if (h % 22 === 0) return h / 22;
    if (h % 17 === 0) return h / 17;
    if (h >= 32 && (h & (h - 1)) === 0) return h / 32;
    return Math.max(1, Math.floor(h / 22));
  }

  function renderThumb(preset: { id: string; file: string }) {
    if (!preset.file) return;
    const canvas = canvasRefs[preset.id];
    if (!canvas) return;

    const img = new Image();
    img.onload = () => {
      const cs = capeScale(img.naturalHeight);
      const ctx = canvas.getContext('2d')!;
      ctx.imageSmoothingEnabled = false;
      ctx.clearRect(0, 0, canvas.width, canvas.height);
      // Crop front face: (cs, cs), 10*cs by 16*cs
      ctx.drawImage(img, cs, cs, 10 * cs, 16 * cs, 0, 0, canvas.width, canvas.height);
    };
    img.src = `/images/skins/capes/${preset.file}`;
  }

  onMount(() => {
    for (const preset of PRESETS) {
      if (preset.file) renderThumb(preset);
    }
  });
</script>

<section class="tool-panel">
  <h3>Modèles <span class="count">{PRESETS.length}</span></h3>
  <div class="preset-grid">
    {#each PRESETS as preset (preset.id)}
      <button type="button" class="btn preset" onclick={() => loadPreset(preset.id)} title="Charger {preset.label}">
        {#if preset.file}
          <canvas
            bind:this={canvasRefs[preset.id]}
            width={50}
            height={80}
            class="preset-thumb"
          ></canvas>
        {:else}
          <span class="preset-thumb"></span>
        {/if}
        <span class="preset-name">{preset.label}</span>
      </button>
    {/each}
  </div>
</section>

<style>
  .count {
    color: var(--muted);
    font-weight: 400;
    font-variant-numeric: tabular-nums;
  }

  .preset-grid {
    /* Damier de transparence derrière les vignettes : couleurs de dessin, claires dans les deux
       thèmes pour que les pixels de la cape gardent leur vraie couleur. */
    --checker-a: #e0e0e0;
    --checker-b: #ffffff;

    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    grid-auto-rows: max-content;
    gap: var(--s2);
    max-height: 360px;
    overflow-x: hidden;
    overflow-y: auto;
  }

  /* Un .btn en colonne : vignette au-dessus, nom dessous. */
  .preset {
    display: grid;
    grid-template-rows: 80px auto;
    align-content: start;
    justify-items: center;
    gap: var(--s1);
    min-width: 0;
    padding: var(--s2) var(--s1);
    white-space: normal;
  }

  .preset-thumb {
    display: block;
    width: 50px;
    height: 80px;
    image-rendering: pixelated;
    background: repeating-conic-gradient(var(--checker-a) 0% 25%, var(--checker-b) 0% 50%) 0 0 / 8px 8px;
  }

  .preset-name {
    width: 100%;
    overflow: hidden;
    font-size: 0.75rem;
    font-weight: 700;
    line-height: 1.3;
    text-align: center;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
