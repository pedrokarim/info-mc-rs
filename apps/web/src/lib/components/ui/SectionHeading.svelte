<script lang="ts">
  /** Titre de section avec sa phrase d'explication, et une action à droite (slot `right`). */
  export let title = 'Section';
  export let description = '';
  export let light = true;
  export let level: 3 | 4 = 3;
</script>

<div class="section-head" class:section-title-light={light}>
  <div>
    {#if level === 4}
      <h4>{title}</h4>
    {:else}
      <h3>{title}</h3>
    {/if}
    {#if description}
      <p>{description}</p>
    {/if}
  </div>
  <slot name="right" />
</div>
