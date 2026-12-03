<script lang="ts">
  /** Interrupteur : un rail creusé, une poignée carrée en relief qui passe à droite, rail or quand il est actif. */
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
</script>

<label class="switch" class:disabled>
  <input
    type="checkbox"
    class="switch-input"
    bind:checked
    {disabled}
    role="switch"
    aria-checked={checked}
    onchange={() => onchange?.(checked)}
  />
  <span class="switch-track" class:checked>
    <span class="switch-thumb"></span>
  </span>
  {#if label}
    <span class="switch-label">{label}</span>
  {/if}
</label>

<style>
  .switch {
    display: inline-flex;
    align-items: center;
    gap: var(--s2);
    min-width: 0;
    cursor: pointer;
    user-select: none;
  }

  .switch.disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .switch-input {
    position: absolute;
    opacity: 0;
    width: 0;
    height: 0;
  }

  .switch-track {
    position: relative;
    flex: none;
    width: 48px;
    height: 24px;
    border: 2px solid var(--edge);
    background: var(--field);
    box-shadow: var(--bevel-sunken);
    transition: background-color var(--ease);
  }

  .switch-track.checked {
    background: var(--accent-btn);
  }

  .switch-thumb {
    position: absolute;
    top: 0;
    left: 0;
    width: 20px;
    height: 20px;
    border: 2px solid var(--edge);
    background: var(--btn);
    box-shadow: var(--bevel-raised);
  }

  .switch-track.checked .switch-thumb {
    left: auto;
    right: 0;
  }

  .switch-label {
    min-width: 0;
    color: var(--ink);
  }

  .switch-input:focus-visible + .switch-track {
    outline: 2px solid var(--focus);
    outline-offset: 2px;
  }
</style>
