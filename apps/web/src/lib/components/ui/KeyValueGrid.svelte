<script lang="ts">
  /** Liste clé → valeur : la classe `.kv` de app.css. */
  export let items: Array<{ key: string; value: unknown }> = [];

  function formatValue(value: unknown): string {
    if (value === null || value === undefined || value === '') return 'Non renseigné';
    return String(value);
  }
</script>

<dl class="kv">
  {#each items as item}
    <dt>{item.key}</dt>
    <dd>{formatValue(item.value)}</dd>
  {/each}
</dl>
