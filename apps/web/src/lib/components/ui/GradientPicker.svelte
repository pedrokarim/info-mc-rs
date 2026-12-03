<script lang="ts">
  import { hexToRgb, rgbToHex } from '$lib/utils/motd';
  import Icon from './Icon.svelte';

  let {
    stops = $bindable(['#FF5555', '#5555FF']),
    onchange,
    onapply,
    onrainbow,
  }: {
    stops?: string[];
    onchange?: (stops: string[]) => void;
    onapply?: (stops: string[]) => void;
    onrainbow?: () => void;
  } = $props();

  let editingIdx = $state<number | null>(null);

  const gradientCss = $derived(
    `linear-gradient(90deg, ${stops.join(', ')})`,
  );

  function updateStop(idx: number, hex: string) {
    stops[idx] = hex.toUpperCase();
    stops = [...stops];
    onchange?.(stops);
  }

  function addStop() {
    if (stops.length >= 6) return;
    // La nouvelle couleur s'insère entre les deux dernières, à mi-chemin
    const a = hexToRgb(stops[stops.length - 2]);
    const b = hexToRgb(stops[stops.length - 1]);
    const mid = rgbToHex(
      (a[0] + b[0]) / 2,
      (a[1] + b[1]) / 2,
      (a[2] + b[2]) / 2,
    );
    stops = [...stops.slice(0, -1), mid, stops[stops.length - 1]];
    onchange?.(stops);
  }

  function removeStop(idx: number) {
    if (stops.length <= 2) return;
    stops = stops.filter((_, i) => i !== idx);
    if (editingIdx === idx) editingIdx = null;
    onchange?.(stops);
  }
</script>

<div class="gradient-picker">
  <span class="label">Dégradé</span>

  <div class="gradient-stack">
    <!-- Aperçu du dégradé choisi -->
    <div class="gradient-bar" style="background: {gradientCss}"></div>

    <div class="stops-row">
      {#each stops as stop, idx (idx)}
        <div class="stop-item">
          <input
            type="color"
            class="stop-input"
            value={stop}
            oninput={(e) => updateStop(idx, (e.target as HTMLInputElement).value)}
            title="Couleur {idx + 1} du dégradé"
            aria-label="Couleur {idx + 1} du dégradé"
          />
          {#if stops.length > 2}
            <button
              type="button"
              class="btn btn-sm btn-icon"
              onclick={() => removeStop(idx)}
              aria-label="Retirer la couleur {idx + 1}"
              title="Retirer la couleur {idx + 1}"
            >
              <Icon name="close" size={16} />
            </button>
          {/if}
        </div>
      {/each}

      {#if stops.length < 6}
        <button
          type="button"
          class="btn btn-sm btn-icon"
          onclick={addStop}
          aria-label="Ajouter une couleur"
          title="Ajouter une couleur"
        >
          <Icon name="plus" size={16} />
        </button>
      {/if}
    </div>

    <div class="actions-row">
      <button type="button" class="btn btn-sm" onclick={() => onapply?.(stops)}>
        Appliquer le dégradé
      </button>
      <button type="button" class="btn btn-sm" onclick={() => onrainbow?.()}>
        Colorer en arc-en-ciel
      </button>
    </div>
  </div>
</div>

<style>
  .gradient-picker {
    min-width: 0;
  }

  .gradient-stack {
    display: grid;
    gap: var(--s2);
    min-width: 0;
  }

  .gradient-bar {
    height: 24px;
    border: 2px solid var(--edge);
  }

  .stops-row {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-start;
    gap: var(--s1);
  }

  /* Une couleur du dégradé, et dessous le bouton qui la retire. */
  .stop-item {
    display: grid;
    gap: var(--s1);
  }

  .stop-input {
    display: block;
    width: 32px;
    height: 32px;
    padding: 0;
    border: 2px solid var(--edge);
    background: var(--field);
    cursor: pointer;
  }

  .stop-input::-webkit-color-swatch-wrapper {
    padding: 0;
  }

  .stop-input::-webkit-color-swatch {
    border: 0;
  }

  .stop-input::-moz-color-swatch {
    border: 0;
  }

  .actions-row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--s2);
  }

  .actions-row .btn {
    flex: 1 1 auto;
  }
</style>
