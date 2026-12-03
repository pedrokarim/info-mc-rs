<script lang="ts">
  /** Boutons radio : une case creusée carrée, un carré or au centre pour le choix retenu. */
  type RadioItem = { label: string; value: string; disabled?: boolean };

  let {
    items,
    name,
    selected = $bindable(''),
    direction = 'vertical',
    onchange,
  }: {
    items: RadioItem[];
    name: string;
    selected?: string;
    direction?: 'vertical' | 'horizontal';
    onchange?: (value: string) => void;
  } = $props();

  function select(value: string) {
    selected = value;
    onchange?.(value);
  }
</script>

<div class="radio-group radio-group--{direction}" role="radiogroup">
  {#each items as item}
    <label class="radio" class:disabled={item.disabled}>
      <input
        type="radio"
        class="radio-input"
        {name}
        value={item.value}
        checked={selected === item.value}
        disabled={item.disabled}
        onchange={() => select(item.value)}
      />
      <span class="radio-box" class:checked={selected === item.value}></span>
      <span class="radio-label">{item.label}</span>
    </label>
  {/each}
</div>

<style>
  .radio-group {
    display: flex;
    gap: var(--s2);
    min-width: 0;
  }

  .radio-group--vertical {
    flex-direction: column;
    align-items: flex-start;
  }

  .radio-group--horizontal {
    flex-direction: row;
    flex-wrap: wrap;
    gap: var(--s2) var(--s3);
  }

  .radio {
    display: inline-flex;
    align-items: center;
    gap: var(--s2);
    min-width: 0;
    cursor: pointer;
    user-select: none;
  }

  .radio.disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .radio-input {
    position: absolute;
    opacity: 0;
    width: 0;
    height: 0;
  }

  .radio-box {
    display: grid;
    place-items: center;
    flex: none;
    width: 20px;
    height: 20px;
    border: 2px solid var(--edge);
    background: var(--field);
    box-shadow: var(--bevel-sunken);
  }

  .radio-box.checked::after {
    content: '';
    width: 8px;
    height: 8px;
    background: var(--accent);
  }

  .radio-label {
    min-width: 0;
    color: var(--ink);
  }

  .radio-input:focus-visible + .radio-box {
    outline: 2px solid var(--focus);
    outline-offset: 2px;
  }
</style>
