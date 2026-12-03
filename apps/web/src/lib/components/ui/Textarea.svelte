<script lang="ts">
  /** Zone de texte : `.label` au-dessus, `textarea.input` de app.css, compteur sous le champ. */
  let {
    value = $bindable(''),
    label = '',
    placeholder = '',
    rows = 4,
    disabled = false,
    maxlength,
    oninput,
  }: {
    value?: string;
    label?: string;
    placeholder?: string;
    rows?: number;
    disabled?: boolean;
    maxlength?: number;
    oninput?: (value: string) => void;
  } = $props();

  const id = $props.id();
</script>

<div class="textarea-wrap">
  {#if label}
    <label class="label" for={id}>{label}</label>
  {/if}
  <textarea
    {id}
    class="input"
    {placeholder}
    {rows}
    {disabled}
    {maxlength}
    bind:value
    oninput={() => oninput?.(value)}
  ></textarea>
  {#if maxlength}
    <span class="count">{value.length}/{maxlength}</span>
  {/if}
</div>

<style>
  .textarea-wrap {
    display: grid;
    min-width: 0;
  }

  textarea.input {
    display: block;
    padding-block: var(--s2);
    line-height: 1.5;
    resize: vertical;
  }

  textarea.input:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .count {
    justify-self: end;
    margin-top: var(--s1);
    color: var(--faint);
    font-size: 0.85rem;
    font-variant-numeric: tabular-nums;
  }
</style>
