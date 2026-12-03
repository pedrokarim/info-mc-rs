<script lang="ts">
  /** Champ texte : `.label` au-dessus, `.input` de app.css, aide en dessous. */
  type Variant = 'default' | 'error' | 'success';

  let {
    value = $bindable(''),
    label = '',
    placeholder = '',
    type = 'text',
    disabled = false,
    variant = 'default',
    hint = '',
    oninput,
  }: {
    value?: string;
    label?: string;
    placeholder?: string;
    type?: string;
    disabled?: boolean;
    variant?: Variant;
    hint?: string;
    oninput?: (value: string) => void;
  } = $props();

  const id = $props.id();
</script>

<div class="input-wrap">
  {#if label}
    <label class="label" for={id}>{label}</label>
  {/if}
  <input
    {id}
    class="input input--{variant}"
    {type}
    {placeholder}
    {disabled}
    aria-invalid={variant === 'error' ? true : undefined}
    aria-describedby={hint ? `${id}-hint` : undefined}
    bind:value
    oninput={() => oninput?.(value)}
  />
  {#if hint}
    <span class="hint hint--{variant}" id="{id}-hint">{hint}</span>
  {/if}
</div>

<style>
  .input-wrap {
    min-width: 0;
  }

  .input:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .input--error {
    border-color: var(--bad);
  }

  .input--success {
    border-color: var(--ok);
  }

  .hint {
    display: block;
    margin-top: var(--s1);
    color: var(--muted);
    font-size: 0.85rem;
    line-height: 1.4;
  }

  .hint--error {
    color: var(--bad);
  }

  .hint--success {
    color: var(--ok);
  }
</style>
