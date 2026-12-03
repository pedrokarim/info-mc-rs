<script lang="ts">
  import CopyButton from '$lib/components/ui/CopyButton.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import { captureToolUsed } from '$lib/analytics';
  import {
    DYE_COLORS, PATTERNS, renderBanner, toGiveCommand,
    type BannerState, type BannerLayer,
  } from '$lib/utils/banner';

  const MAX_LAYERS = 6;

  /** Couleurs du dessin sur canevas (aperçu des motifs, contour de la bannière), en dehors des
      teintures du jeu qui viennent de DYE_COLORS. */
  const CANVAS_COLORS = {
    outline: 'rgba(0, 0, 0, 0.35)',
    patternBackground: '#e0e0e0',
    patternInk: '#333333',
  };

  let baseColor = $state(0); // white
  let layers = $state<BannerLayer[]>([]);
  let selectedPattern = $state(PATTERNS[0].id);
  let selectedColor = $state(15); // black

  let canvasEl: HTMLCanvasElement | undefined = $state();

  let bannerState: BannerState = $derived({ baseColor, layers });
  let command = $derived(toGiveCommand(bannerState));

  function addLayer() {
    if (layers.length >= MAX_LAYERS) return;
    layers = [...layers, { pattern: selectedPattern, color: selectedColor }];
  }

  function removeLayer(index: number) {
    layers = layers.filter((_, i) => i !== index);
  }

  function moveLayer(index: number, dir: -1 | 1) {
    const newIdx = index + dir;
    if (newIdx < 0 || newIdx >= layers.length) return;
    const copy = [...layers];
    [copy[index], copy[newIdx]] = [copy[newIdx], copy[index]];
    layers = copy;
  }

  function clearLayers() { layers = []; }

  /** Mesure d'usage, appelée par CopyButton une fois la commande copiée. */
  function trackCopy() {
    captureToolUsed('banner-designer', { layers: layers.length });
  }

  // Canvas rendering
  $effect(() => {
    if (!canvasEl) return;
    const ctx = canvasEl.getContext('2d');
    if (!ctx) return;
    const dpr = window.devicePixelRatio || 1;
    const w = canvasEl.clientWidth, h = canvasEl.clientHeight;
    canvasEl.width = w * dpr;
    canvasEl.height = h * dpr;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

    // Fond transparent : la zone creusée (.sunken) qui porte le canevas suit le thème.
    ctx.clearRect(0, 0, w, h);

    // Center the banner
    const bw = Math.min(w * 0.6, h * 0.45);
    const bh = bw * 2;
    const bx = (w - bw) / 2;
    const by = (h - bh) / 2;

    renderBanner(ctx, bannerState, bx, by, bw, bh);

    // Border
    ctx.strokeStyle = CANVAS_COLORS.outline;
    ctx.lineWidth = 1;
    ctx.strokeRect(bx, by, bw, bh);
  });

  // Pattern mini-preview for selector
  function renderPatternPreview(canvas: HTMLCanvasElement, patternId: string) {
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    const w = canvas.width, h = canvas.height;
    ctx.fillStyle = CANVAS_COLORS.patternBackground;
    ctx.fillRect(0, 0, w, h);
    const pattern = PATTERNS.find(p => p.id === patternId);
    if (!pattern) return;
    ctx.fillStyle = CANVAS_COLORS.patternInk;
    const pw = 20, ph = 40;
    for (let py = 0; py < ph; py++) {
      for (let px = 0; px < pw; px++) {
        if (pattern.mask(px, py, pw, ph)) {
          ctx.fillRect(px * w / pw, py * h / ph, Math.ceil(w / pw), Math.ceil(h / ph));
        }
      }
    }
  }
</script>

<div class="tool-layout">
  <!-- Réglages : teintures et motif de la prochaine couche -->
  <div class="column">
    <section class="tool-panel">
      <h3>Couleur de base</h3>
      <div class="color-grid">
        {#each DYE_COLORS as dye}
          <button
            type="button"
            class="swatch"
            aria-pressed={baseColor === dye.id}
            aria-label={dye.label}
            title={dye.label}
            style="background: {dye.hex}"
            onclick={() => { baseColor = dye.id; }}
          ></button>
        {/each}
      </div>
    </section>

    <section class="tool-panel">
      <h3>Couleur du motif</h3>
      <div class="color-grid">
        {#each DYE_COLORS as dye}
          <button
            type="button"
            class="swatch"
            aria-pressed={selectedColor === dye.id}
            aria-label={dye.label}
            title={dye.label}
            style="background: {dye.hex}"
            onclick={() => { selectedColor = dye.id; }}
          ></button>
        {/each}
      </div>
    </section>

    <section class="tool-panel">
      <h3>Motifs ({PATTERNS.length})</h3>
      <div class="pattern-grid">
        {#each PATTERNS as pat}
          <button
            type="button"
            class="btn pattern-btn"
            aria-pressed={selectedPattern === pat.id}
            aria-label={pat.label}
            title={pat.label}
            onclick={() => { selectedPattern = pat.id; }}
          >
            <canvas
              width="20" height="40"
              class="pattern-preview"
              use:renderPatternPreview={pat.id}
            ></canvas>
          </button>
        {/each}
      </div>

      <button
        type="button"
        class="btn btn-primary"
        onclick={addLayer}
        disabled={layers.length >= MAX_LAYERS}
      >
        <Icon name="plus" size={16} />
        Ajouter la couche ({layers.length}/{MAX_LAYERS})
      </button>
    </section>
  </div>

  <!-- Résultat : aperçu, couches, commande -->
  <div class="column">
    <div class="banner-preview sunken">
      <canvas bind:this={canvasEl} class="banner-canvas"></canvas>
    </div>

    <section class="tool-panel">
      <div class="panel-head">
        <h3>Couches</h3>
        {#if layers.length > 0}
          <button type="button" class="btn btn-sm btn-danger" onclick={clearLayers}>
            <Icon name="trash" size={16} />
            Effacer les couches
          </button>
        {/if}
      </div>

      {#if layers.length === 0}
        <p class="empty">Aucune couche. Choisis un motif et une couleur, puis clique sur « Ajouter la couche ».</p>
      {:else}
        <ol class="layer-list">
          {#each layers as layer, i}
            {@const patternLabel = PATTERNS.find(p => p.id === layer.pattern)?.label ?? layer.pattern}
            <li class="layer-item">
              <span class="layer-num">{i + 1}</span>
              <span class="layer-color" style="background: {DYE_COLORS[layer.color]?.hex}"></span>
              <span class="layer-name" title={patternLabel}>{patternLabel}</span>
              <div class="layer-actions">
                <button
                  type="button"
                  class="btn btn-sm btn-icon"
                  onclick={() => moveLayer(i, -1)}
                  disabled={i === 0}
                  aria-label="Monter la couche {patternLabel}"
                  title="Monter"
                ><span class="flip"><Icon name="chevron-down" size={16} /></span></button>
                <button
                  type="button"
                  class="btn btn-sm btn-icon"
                  onclick={() => moveLayer(i, 1)}
                  disabled={i === layers.length - 1}
                  aria-label="Descendre la couche {patternLabel}"
                  title="Descendre"
                ><Icon name="chevron-down" size={16} /></button>
                <button
                  type="button"
                  class="btn btn-sm btn-icon btn-danger"
                  onclick={() => removeLayer(i)}
                  aria-label="Supprimer la couche {patternLabel}"
                  title="Supprimer"
                ><Icon name="trash" size={16} /></button>
              </div>
            </li>
          {/each}
        </ol>
      {/if}
    </section>

    <section class="tool-panel">
      <div class="panel-head">
        <h3>Commande</h3>
        <CopyButton text={command} label="Copier la commande" oncopied={trackCopy} />
      </div>
      <pre class="code-box">{command}</pre>
    </section>
  </div>
</div>

<style>
  /* Panneau → panneau : --s4. */
  .column {
    display: grid;
    gap: var(--s4);
    align-content: start;
    min-width: 0;
  }

  .color-grid {
    display: grid;
    grid-template-columns: repeat(8, minmax(0, 1fr));
    gap: var(--s1);
  }

  .swatch {
    aspect-ratio: 1;
    width: 100%;
    padding: 0;
    border: 2px solid var(--edge);
    cursor: pointer;
  }

  .swatch[aria-pressed='true'] {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }

  .swatch:focus-visible {
    outline-color: var(--focus);
  }

  .pattern-grid {
    display: grid;
    grid-template-columns: repeat(6, minmax(0, 1fr));
    gap: var(--s1);
    max-height: 260px;
    overflow-y: auto;
  }

  .pattern-btn {
    min-height: 0;
    padding: var(--s1);
  }

  .pattern-preview {
    display: block;
    width: 100%;
    height: auto;
    image-rendering: pixelated;
  }

  .banner-preview {
    height: 440px;
    overflow: hidden;
  }

  .banner-canvas {
    display: block;
    width: 100%;
    height: 100%;
  }

  .panel-head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--s2);
  }

  .empty {
    color: var(--muted);
  }

  .layer-list {
    display: grid;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .layer-item {
    display: flex;
    align-items: center;
    gap: var(--s2);
    min-width: 0;
    padding: var(--s2) 0;
    border-bottom: 2px solid var(--divider);
  }

  .layer-num {
    flex: none;
    width: var(--s3);
    color: var(--muted);
    font-weight: 700;
    text-align: center;
  }

  .layer-color {
    flex: none;
    width: var(--s3);
    height: var(--s3);
    border: 2px solid var(--edge);
  }

  .layer-name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    color: var(--ink-strong);
    font-weight: 700;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .layer-actions {
    display: flex;
    flex: none;
    gap: var(--s1);
  }

  /* Pas de chevron vers le haut dans le jeu d'icônes : on retourne celui du bas. */
  .flip {
    display: inline-flex;
    transform: rotate(180deg);
  }

  @media (max-width: 900px) {
    .banner-preview {
      height: 350px;
    }
  }
</style>
