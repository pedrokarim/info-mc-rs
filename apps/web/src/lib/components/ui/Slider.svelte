<script lang="ts">
  /**
   * Curseur : rail creusé rempli d'or jusqu'à la valeur, poignée carrée en relief comme un bouton
   * du jeu. Étiquette et valeur au-dessus.
   */
  let {
    value = $bindable(50),
    min = 0,
    max = 100,
    step = 1,
    label = '',
    showValue = true,
    disabled = false,
    onchange,
  }: {
    value?: number;
    min?: number;
    max?: number;
    step?: number;
    label?: string;
    showValue?: boolean;
    disabled?: boolean;
    onchange?: (value: number) => void;
  } = $props();

  const pct = $derived(((value - min) / (max - min)) * 100);
  const id = $props.id();
</script>

<div class="slider-wrap" class:disabled>
  {#if label || showValue}
    <div class="slider-header">
      {#if label}<label class="label" for={id}>{label}</label>{/if}
      {#if showValue}<span class="slider-value">{value}</span>{/if}
    </div>
  {/if}
  <input
    {id}
    type="range"
    class="slider"
    {min}
    {max}
    {step}
    {disabled}
    bind:value
    oninput={() => onchange?.(value)}
    style="--pct: {pct}%"
  />
</div>

<style>
  .slider-wrap {
    display: grid;
    gap: var(--s2);
    min-width: 0;
  }

  .slider-wrap.disabled {
    opacity: 0.5;
  }

  .slider-header {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--s2);
    min-width: 0;
  }

  /* L'écart étiquette → curseur vient de la grille, pas de la règle `.label + *`. */
  .slider-header .label {
    min-width: 0;
    margin: 0;
  }

  .slider-header .label + * {
    margin-top: 0;
  }

  .slider-value {
    color: var(--ink-strong);
    font-weight: 700;
    font-size: 0.88rem;
    font-variant-numeric: tabular-nums;
  }

  /* Le rail : une zone creusée, remplie jusqu'à la valeur (aplat, sans fondu). */
  .slider {
    -webkit-appearance: none;
    appearance: none;
    display: block;
    width: 100%;
    height: 16px;
    margin: var(--s1) 0;
    border: 2px solid var(--edge);
    background: linear-gradient(to right, var(--accent-btn) var(--pct), var(--field) var(--pct));
    box-shadow: var(--bevel-sunken);
    cursor: pointer;
  }

  .slider:disabled {
    cursor: not-allowed;
  }

  .slider::-webkit-slider-thumb {
    -webkit-appearance: none;
    appearance: none;
    width: 16px;
    height: 24px;
    border: 2px solid var(--edge);
    background: var(--btn);
    box-shadow: var(--bevel-raised);
    cursor: pointer;
    transition: background-color var(--ease);
  }

  .slider::-webkit-slider-thumb:hover {
    background: var(--btn-hover);
  }

  .slider::-moz-range-track {
    height: 100%;
    border: 0;
    background: none;
  }

  /* Firefox arrondit la poignée par défaut : seule déclaration d'angle du fichier, pour la remettre carrée. */
  .slider::-moz-range-thumb {
    width: 16px;
    height: 24px;
    border: 2px solid var(--edge);
    border-radius: 0;
    background: var(--btn);
    box-shadow: var(--bevel-raised);
    cursor: pointer;
  }

  .slider::-moz-range-thumb:hover {
    background: var(--btn-hover);
  }
</style>
