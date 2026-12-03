<script lang="ts">
  /** Chargement : trois carrés or qui s'allument l'un après l'autre, à la taille demandée. */
  type Size = 'sm' | 'md' | 'lg';

  let {
    size = 'md',
    label = 'Chargement…',
  }: {
    size?: Size;
    label?: string;
  } = $props();

  const sizes: Record<Size, number> = { sm: 16, md: 24, lg: 40 };
</script>

<span class="spinner" role="status" aria-label={label} style="--size: {sizes[size]}px">
  <i></i><i></i><i></i>
</span>

<style>
  /* Trois carrés d'un quart de la taille, séparés d'un demi-carré : la largeur totale vaut la taille. */
  .spinner {
    display: inline-flex;
    align-items: center;
    gap: calc(var(--size) / 8);
    width: var(--size);
    height: var(--size);
    color: var(--accent);
  }

  .spinner i {
    flex: none;
    width: calc(var(--size) / 4);
    height: calc(var(--size) / 4);
    background: currentColor;
    opacity: 0.3;
  }

  @media (prefers-reduced-motion: no-preference) {
    .spinner i {
      animation: blink 900ms steps(1, end) infinite;
    }

    .spinner i:nth-child(2) {
      animation-delay: 300ms;
    }

    .spinner i:nth-child(3) {
      animation-delay: 600ms;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .spinner i {
      opacity: 1;
    }
  }

  @keyframes blink {
    0% {
      opacity: 1;
    }
    33% {
      opacity: 0.3;
    }
  }
</style>
