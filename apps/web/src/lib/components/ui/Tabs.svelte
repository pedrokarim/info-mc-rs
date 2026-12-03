<script lang="ts">
  /** Onglets : un `.seg` de `.btn`, l'onglet actif enfoncé. Flèches gauche et droite pour changer. */
  type TabItem = { label: string; value: string };

  let {
    items,
    selected = $bindable(''),
    onchange,
  }: {
    items: TabItem[];
    selected?: string;
    onchange?: (value: string) => void;
  } = $props();

  if (!selected && items.length > 0) selected = items[0].value;

  function select(value: string) {
    selected = value;
    onchange?.(value);
  }

  function onKeydown(e: KeyboardEvent, idx: number) {
    let next = idx;
    if (e.key === 'ArrowRight') next = (idx + 1) % items.length;
    else if (e.key === 'ArrowLeft') next = (idx - 1 + items.length) % items.length;
    else return;
    e.preventDefault();
    select(items[next].value);
    (e.currentTarget as HTMLElement)?.parentElement?.querySelectorAll<HTMLButtonElement>('[role="tab"]')[next]?.focus();
  }
</script>

<div class="seg tabs" role="tablist">
  {#each items as item, i}
    <button
      type="button"
      class="btn"
      class:active={selected === item.value}
      role="tab"
      aria-selected={selected === item.value}
      tabindex={selected === item.value ? 0 : -1}
      onclick={() => select(item.value)}
      onkeydown={(e) => onKeydown(e, i)}
    >
      {item.label}
    </button>
  {/each}
</div>

<style>
  /* Sur un écran étroit, la rangée défile au lieu de sortir du panneau. */
  .tabs {
    max-width: 100%;
    overflow-x: auto;
    overflow-y: hidden;
  }

  .tabs > .btn {
    flex: none;
  }
</style>
