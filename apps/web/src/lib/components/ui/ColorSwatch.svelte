<script lang="ts">
  let {
    color = { r: 0, g: 0, b: 0, a: 255 },
    selected = false,
    size = 'md',
    onclick,
  }: {
    color?: { r: number; g: number; b: number; a: number };
    selected?: boolean;
    size?: 'sm' | 'md' | 'lg';
    onclick?: () => void;
  } = $props();

  const cssColor = $derived(
    `rgba(${color.r}, ${color.g}, ${color.b}, ${color.a / 255})`
  );
</script>

<button
  type="button"
  class="swatch swatch--{size}"
  aria-pressed={selected}
  style="--swatch-color: {cssColor}"
  onclick={onclick}
  title="R {color.r}, V {color.g}, B {color.b}, A {color.a}"
  aria-label="Couleur R {color.r}, V {color.g}, B {color.b}"
>
  <span class="swatch-fill"></span>
</button>

<style>
  /* La couleur posée sur un damier qui montre sa transparence. */
  .swatch {
    position: relative;
    padding: 0;
    border: 2px solid var(--edge);
    background: repeating-conic-gradient(var(--divider) 0% 25%, var(--field) 0% 50%) 0 0 / 8px 8px;
    cursor: pointer;
  }

  .swatch--sm { width: 24px; height: 24px; }
  .swatch--md { width: 32px; height: 32px; }
  .swatch--lg { width: 40px; height: 40px; }

  .swatch-fill {
    display: block;
    width: 100%;
    height: 100%;
    background: var(--swatch-color);
  }

  .swatch:hover {
    border-color: var(--ink-strong);
  }

  /* Couleur choisie : un cadre or, par-dessus les voisines. */
  .swatch[aria-pressed='true'] {
    z-index: 1;
    border-color: var(--accent);
    outline: 2px solid var(--accent);
    outline-offset: 0;
  }

  .swatch:focus-visible {
    z-index: 2;
    outline: 2px solid var(--focus);
    outline-offset: 2px;
  }
</style>
