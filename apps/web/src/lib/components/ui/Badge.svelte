<script lang="ts">
  /** Étiquette d'état : le `.status` de app.css, un petit carré et un mot, dans la couleur du sens. */
  type Variant = 'default' | 'success' | 'warning' | 'danger' | 'info';
  type Size = 'sm' | 'md';

  let { label, variant = 'default', size = 'md' }: { label: string; variant?: Variant; size?: Size } = $props();

  const colors: Record<Variant, string> = {
    default: 'var(--muted)',
    success: 'var(--ok)',
    warning: 'var(--warn)',
    danger: 'var(--bad)',
    info: 'var(--info)',
  };
</script>

<span class="status badge badge--{size}" style="color: {colors[variant]}">{label}</span>

<style>
  .badge {
    white-space: nowrap;
    line-height: 1.3;
  }

  .badge--md {
    font-size: 0.88rem;
  }

  .badge--sm {
    gap: var(--s1);
    font-size: 0.8rem;
  }

  .badge--sm::before {
    width: 8px;
    height: 8px;
  }
</style>
