<script lang="ts">
  /**
   * Bloc d'attente : un aplat creusé qui pulse doucement. Angles droits dans tous les cas :
   * `rounded` et `circle` restent acceptés pour ne pas casser les appels, sans effet visuel.
   */
  let {
    width = '100%',
    height = '1rem',
    rounded = false,
    circle = false,
  }: {
    width?: string;
    height?: string;
    rounded?: boolean;
    circle?: boolean;
  } = $props();
</script>

<div
  class="skeleton"
  data-rounded={rounded || undefined}
  data-circle={circle || undefined}
  style="width: {width}; height: {height};"
  aria-hidden="true"
></div>

<style>
  .skeleton {
    max-width: 100%;
    background: var(--sunken);
    border: 2px solid var(--edge);
    box-shadow: var(--bevel-sunken);
  }

  @media (prefers-reduced-motion: no-preference) {
    .skeleton {
      animation: pulse 1.2s ease-in-out infinite alternate;
    }
  }

  @keyframes pulse {
    to {
      opacity: 0.55;
    }
  }
</style>
