<script lang="ts">
  /** Liste déroulante : `.label` au-dessus, `.select` de app.css avec un chevron pixel. */
  import Icon from './Icon.svelte';

  type Option = { label: string; value: string; disabled?: boolean };

  let {
    options,
    value = $bindable(''),
    label = '',
    placeholder = '',
    disabled = false,
    onchange,
  }: {
    options: Option[];
    value?: string;
    label?: string;
    placeholder?: string;
    disabled?: boolean;
    onchange?: (value: string) => void;
  } = $props();

  const id = $props.id();
</script>

<div class="select-wrap">
  {#if label}
    <label class="label" for={id}>{label}</label>
  {/if}
  <div class="select-container">
    <select
      {id}
      class="select"
      bind:value
      {disabled}
      onchange={() => onchange?.(value)}
    >
      {#if placeholder}
        <option value="" disabled>{placeholder}</option>
      {/if}
      {#each options as opt}
        <option value={opt.value} disabled={opt.disabled}>{opt.label}</option>
      {/each}
    </select>
    <span class="arrow"><Icon name="chevron-down" size={16} /></span>
  </div>
</div>

<style>
  .select-wrap {
    min-width: 0;
  }

  .select-container {
    position: relative;
    display: flex;
    min-width: 0;
  }

  .select {
    appearance: none;
    padding-right: var(--s5);
    cursor: pointer;
  }

  .select:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .arrow {
    position: absolute;
    top: 0;
    right: var(--s2);
    bottom: 0;
    display: flex;
    align-items: center;
    color: var(--muted);
    pointer-events: none;
  }
</style>
