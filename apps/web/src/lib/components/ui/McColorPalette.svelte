<script lang="ts">
  import type { Edition } from '$lib/utils/motd';
  import { JAVA_COLORS, BEDROCK_MATERIAL_COLORS } from '$lib/utils/motd';

  let {
    edition = 'java',
    selected = null,
    onselect,
  }: {
    edition?: Edition;
    selected?: string | null;
    onselect?: (hex: string, code: string) => void;
  } = $props();

  const bedrockColors = $derived(
    edition === 'bedrock'
      ? [...JAVA_COLORS, ...BEDROCK_MATERIAL_COLORS]
      : JAVA_COLORS,
  );

  // Le code de chaque case s'écrit en noir (§0) ou en blanc (§f) du jeu, selon la clarté de la
  // couleur du jeu qu'il recouvre : ces deux valeurs ne suivent pas le thème du site.
  const GAME_BLACK = '#000000';
  const GAME_WHITE = '#FFFFFF';

  function inkFor(hex: string): string {
    const n = parseInt(hex.slice(1, 7), 16);
    const luma = 0.299 * ((n >> 16) & 255) + 0.587 * ((n >> 8) & 255) + 0.114 * (n & 255);
    return luma > 150 ? GAME_BLACK : GAME_WHITE;
  }

  function isSelected(hex: string): boolean {
    return selected?.toUpperCase() === hex.toUpperCase();
  }
</script>

<div class="mc-palette">
  <span class="label">Couleurs du jeu</span>

  <div class="palette-grid" role="group" aria-label="Couleurs du jeu">
    {#each bedrockColors as color (color.code)}
      <button
        type="button"
        class="mc-swatch"
        aria-pressed={isSelected(color.hex)}
        style="--c: {color.hex}; --code-ink: {inkFor(color.hex)}"
        onclick={() => onselect?.(color.hex, color.code)}
        title="{color.name} (§{color.code})"
        aria-label="{color.name}, §{color.code}"
      >
        <span class="code-label" aria-hidden="true">{color.code}</span>
      </button>
    {/each}
  </div>
</div>

<style>
  .mc-palette {
    min-width: 0;
  }

  .palette-grid {
    display: grid;
    grid-template-columns: repeat(8, minmax(0, 1fr));
    gap: var(--s1);
  }

  .mc-swatch {
    position: relative;
    display: grid;
    place-items: center;
    width: 100%;
    min-width: 0;
    aspect-ratio: 1;
    padding: 0;
    border: 2px solid var(--edge);
    background: var(--c);
    cursor: pointer;
  }

  .code-label {
    color: var(--code-ink);
    font: 700 0.75rem/1 var(--font-ui);
    pointer-events: none;
  }

  .mc-swatch:hover {
    border-color: var(--ink-strong);
  }

  /* Couleur choisie : un cadre or, par-dessus les voisines. */
  .mc-swatch[aria-pressed='true'] {
    z-index: 1;
    border-color: var(--accent);
    outline: 2px solid var(--accent);
    outline-offset: 0;
  }

  .mc-swatch:focus-visible {
    z-index: 2;
    outline: 2px solid var(--focus);
    outline-offset: 2px;
  }
</style>
