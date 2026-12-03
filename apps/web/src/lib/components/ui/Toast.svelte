<script lang="ts">
  /** Notifications en bas à droite : panneau flottant, icône dans la couleur du sens, bouton de fermeture. */
  import { toasts, removeToast, type ToastVariant } from '$lib/stores/toasts';
  import Icon from './Icon.svelte';
  import type { IconName } from '$lib/icons';

  const variants: Record<ToastVariant, { icon: IconName; color: string }> = {
    success: { icon: 'check', color: 'var(--ok)' },
    error: { icon: 'warning', color: 'var(--bad)' },
    warning: { icon: 'warning', color: 'var(--warn)' },
    info: { icon: 'info', color: 'var(--info)' },
  };
</script>

{#if $toasts.length > 0}
  <div class="toast-container" aria-live="polite">
    {#each $toasts as toast (toast.id)}
      <div class="toast panel">
        <span class="toast-icon" style="color: {variants[toast.variant].color}">
          <Icon name={variants[toast.variant].icon} size={20} />
        </span>
        <span class="toast-msg">{toast.message}</span>
        <button class="btn btn-sm btn-icon" type="button" onclick={() => removeToast(toast.id)} aria-label="Fermer la notification">
          <Icon name="close" size={16} />
        </button>
      </div>
    {/each}
  </div>
{/if}

<style>
  .toast-container {
    position: fixed;
    right: var(--s3);
    bottom: var(--s3);
    z-index: 2000;
    display: grid;
    gap: var(--s2);
    width: min(360px, calc(100vw - 2 * var(--s3)));
  }

  .toast {
    display: flex;
    align-items: center;
    gap: var(--s2);
    min-width: 0;
    padding: var(--s2) var(--s2) var(--s2) var(--s3);
    box-shadow: var(--bevel-panel), var(--shadow-pop);
    color: var(--ink);
    font-size: 0.95rem;
    line-height: 1.4;
  }

  .toast-icon {
    display: flex;
    flex: none;
  }

  .toast-msg {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  @media (prefers-reduced-motion: no-preference) {
    .toast {
      animation: toast-in 120ms ease-out;
    }
  }

  @keyframes toast-in {
    from {
      opacity: 0;
    }
  }
</style>
