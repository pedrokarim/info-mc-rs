<script lang="ts">
  /** Séparateur : un trait de 2 px dans la couleur des séparateurs, avec un intitulé au milieu si besoin. */
  let {
    label = '',
    direction = 'horizontal',
    spacing = 'md',
  }: {
    label?: string;
    direction?: 'horizontal' | 'vertical';
    spacing?: 'sm' | 'md' | 'lg';
  } = $props();

  const spacings = { sm: 'var(--s2)', md: 'var(--s3)', lg: 'var(--s4)' };
</script>

{#if direction === 'vertical'}
  <div class="divider-v" style="margin: 0 {spacings[spacing]};"></div>
{:else if label}
  <div class="divider-labeled" style="margin: {spacings[spacing]} 0;">
    <span class="divider-line"></span>
    <span class="divider-text">{label}</span>
    <span class="divider-line"></span>
  </div>
{:else}
  <hr class="divider-h" style="margin: {spacings[spacing]} 0;" />
{/if}

<style>
  .divider-h {
    height: 2px;
    border: 0;
    background: var(--divider);
  }

  .divider-v {
    align-self: stretch;
    width: 2px;
    background: var(--divider);
  }

  .divider-labeled {
    display: flex;
    align-items: center;
    gap: var(--s2);
    min-width: 0;
  }

  .divider-line {
    flex: 1;
    height: 2px;
    background: var(--divider);
  }

  .divider-text {
    color: var(--muted);
    font-size: 0.88rem;
    font-weight: 700;
    white-space: nowrap;
  }
</style>
