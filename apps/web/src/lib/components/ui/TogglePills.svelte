<script lang="ts">
  /**
   * Choix exclusif : un `.seg` de `.btn`, le choix actif enfoncé (`aria-pressed`). Un champ caché
   * garde la valeur dans le formulaire sous `name`, comme le faisaient les boutons radio.
   */
  export let options: Array<{ label: string; value: string }> = [];
  export let value = '';
  export let name = 'toggle';
  export let ariaLabel = 'Options';

  function onKeydown(event: KeyboardEvent, index: number) {
    let next = index;
    if (event.key === 'ArrowRight' || event.key === 'ArrowDown') next = (index + 1) % options.length;
    else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp') next = (index - 1 + options.length) % options.length;
    else return;
    event.preventDefault();
    value = options[next].value;
    (event.currentTarget as HTMLElement)?.parentElement?.querySelectorAll<HTMLButtonElement>('button')[next]?.focus();
  }
</script>

<div class="seg" role="group" aria-label={ariaLabel}>
  {#each options as item, i}
    <button
      type="button"
      class="btn"
      aria-pressed={value === item.value}
      onclick={() => (value = item.value)}
      onkeydown={(event) => onKeydown(event, i)}
    >
      {item.label}
    </button>
  {/each}
  <input type="hidden" {name} {value} />
</div>
