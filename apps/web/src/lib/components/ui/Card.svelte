<script lang="ts">
  /**
   * Panneau de réglages d'un outil : le `.tool-panel` de app.css. `outlined` garde le cadre sans
   * le relief, pour un bloc posé sur un fond déjà en relief.
   */
  import type { Snippet } from 'svelte';

  type Variant = 'default' | 'elevated' | 'outlined';
  type Padding = 'sm' | 'md' | 'lg';

  let {
    variant = 'default',
    padding = 'md',
    href = '',
    header,
    children,
    footer,
  }: {
    variant?: Variant;
    padding?: Padding;
    href?: string;
    header?: Snippet;
    children: Snippet;
    footer?: Snippet;
  } = $props();

  // Le padding d'un panneau est --s4 partout ; `sm` sert aux blocs serrés.
  const paddings: Record<Padding, string> = { sm: 'var(--s3)', md: 'var(--s4)', lg: 'var(--s4)' };
</script>

<svelte:element
  this={href ? 'a' : 'div'}
  href={href || undefined}
  class="ui-card"
  class:tool-panel={variant !== 'outlined'}
  class:outlined={variant === 'outlined'}
  style="--card-pad: {paddings[padding]};"
>
  {#if header}
    <div class="ui-card-header">{@render header()}</div>
  {/if}
  <div class="ui-card-body">{@render children()}</div>
  {#if footer}
    <div class="ui-card-footer">{@render footer()}</div>
  {/if}
</svelte:element>

<style>
  .ui-card {
    display: grid;
    gap: var(--s3);
    min-width: 0;
    padding: var(--card-pad);
    color: inherit;
    text-decoration: none;
  }

  .outlined {
    background: transparent;
    border: 2px solid var(--divider);
  }

  a.ui-card {
    transition: background-color var(--ease);
  }

  a.ui-card:hover {
    background: var(--raised);
  }

  .ui-card-header,
  .ui-card-body,
  .ui-card-footer {
    min-width: 0;
  }

  .ui-card-header {
    padding-bottom: var(--s3);
    border-bottom: 2px solid var(--divider);
  }

  .ui-card-footer {
    padding-top: var(--s3);
    border-top: 2px solid var(--divider);
  }
</style>
