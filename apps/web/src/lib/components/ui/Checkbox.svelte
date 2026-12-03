<script lang="ts">
  /** Case à cocher : une case creusée, or avec une coche quand elle est cochée. */
  import Icon from './Icon.svelte';

  let {
    checked = $bindable(false),
    label = '',
    disabled = false,
    onchange,
  }: {
    checked?: boolean;
    label?: string;
    disabled?: boolean;
    onchange?: (checked: boolean) => void;
  } = $props();

  function toggle() {
    if (disabled) return;
    checked = !checked;
    onchange?.(checked);
  }
</script>

<label class="checkbox" class:disabled>
  <input type="checkbox" bind:checked class="checkbox-input" {disabled} onchange={() => onchange?.(checked)} />
  <span class="checkbox-box" class:checked>
    {#if checked}
      <Icon name="check" size={16} />
    {/if}
  </span>
  {#if label}
    <span class="checkbox-label">{label}</span>
  {/if}
</label>

<style>
  .checkbox {
    display: inline-flex;
    align-items: center;
    gap: var(--s2);
    min-width: 0;
    cursor: pointer;
    user-select: none;
  }

  .checkbox.disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .checkbox-input {
    position: absolute;
    opacity: 0;
    width: 0;
    height: 0;
  }

  .checkbox-box {
    display: grid;
    place-items: center;
    flex: none;
    width: 20px;
    height: 20px;
    border: 2px solid var(--edge);
    background: var(--field);
    box-shadow: var(--bevel-sunken);
    transition: background-color var(--ease);
  }

  .checkbox-box.checked {
    background: var(--accent-btn);
    box-shadow: none;
    color: var(--accent-ink);
  }

  .checkbox-label {
    min-width: 0;
    color: var(--ink);
  }

  .checkbox-input:focus-visible + .checkbox-box {
    outline: 2px solid var(--focus);
    outline-offset: 2px;
  }
</style>
