<script lang="ts">
  /**
   * Fenêtre par-dessus la page : panneau en relief, bornée à l'écran, contenu qui défile à
   * l'intérieur. Se ferme par la croix, Échap ou un clic à côté.
   */
  import type { Snippet } from 'svelte';
  import Icon from './Icon.svelte';

  let {
    open = $bindable(false),
    title = '',
    closable = true,
    width = 560,
    onclose,
    children,
    footer,
  }: {
    open?: boolean;
    title?: string;
    closable?: boolean;
    /** Largeur maximale en px ; la fenêtre ne dépasse jamais l'écran. */
    width?: number;
    onclose?: () => void;
    children: Snippet;
    footer?: Snippet;
  } = $props();

  function close() {
    if (!closable) return;
    open = false;
    onclose?.();
  }

  function onBackdrop(e: MouseEvent) {
    if (e.target === e.currentTarget) close();
  }

  function onKeydown(e: KeyboardEvent) {
    if (open && e.key === 'Escape') close();
  }
</script>

<svelte:window onkeydown={onKeydown} />

{#if open}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="backdrop" onclick={onBackdrop}>
    <div class="modal panel" role="dialog" aria-modal="true" aria-label={title || 'Fenêtre'} style="--modal-width: {width}px">
      <div class="modal-header">
        {#if title}<h2>{title}</h2>{/if}
        {#if closable}
          <button class="btn btn-sm btn-icon" type="button" onclick={close} aria-label="Fermer"><Icon name="close" size={16} /></button>
        {/if}
      </div>

      <div class="modal-body">
        {@render children()}
      </div>

      {#if footer}
        <div class="modal-footer">
          {@render footer()}
        </div>
      {/if}
    </div>
  </div>
{/if}

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 1000;
    display: grid;
    place-items: center;
    padding: var(--s3);
    background: var(--scrim);
  }

  .modal {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr) auto;
    width: min(var(--modal-width), 100%);
    max-height: calc(100dvh - 2 * var(--s3));
    box-shadow: var(--bevel-panel), var(--shadow-pop);
  }

  .modal-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s3);
    min-width: 0;
    padding: var(--s3) var(--s3) 0 var(--s4);
  }

  .modal-header h2 {
    min-width: 0;
    font-size: 1.5rem;
    overflow-wrap: anywhere;
  }

  .modal-body {
    min-width: 0;
    padding: var(--s3) var(--s4) var(--s4);
    overflow-y: auto;
  }

  .modal-footer {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: var(--s2);
    padding: var(--s3) var(--s4);
    border-top: 2px solid var(--divider);
  }

  @media (prefers-reduced-motion: no-preference) {
    .backdrop {
      animation: fade-in 120ms ease-out;
    }
  }

  @keyframes fade-in {
    from {
      opacity: 0;
    }
  }
</style>
