<script lang="ts">
  /** Message dans une zone creusée (`.notice-info` de app.css), précédé d'une icône dans la couleur du sens. */
  import Icon from './Icon.svelte';

  export let message = '';
  export let kind: 'error' | 'info' = 'error';
</script>

<div class="notice-info notice" role={kind === 'error' ? 'alert' : undefined}>
  <span class="notice-icon" style="color: {kind === 'error' ? 'var(--bad)' : 'var(--info)'}">
    <Icon name={kind === 'error' ? 'warning' : 'info'} size={20} />
  </span>
  <span class="notice-text">{message}</span>
</div>

<style>
  .notice {
    display: flex;
    align-items: flex-start;
    gap: var(--s2);
    min-width: 0;
  }

  /* L'icône occupe la hauteur de la première ligne pour rester centrée sur elle. */
  .notice-icon {
    display: flex;
    flex: none;
    align-items: center;
    height: 1.55em;
  }

  .notice-text {
    min-width: 0;
    overflow-wrap: anywhere;
  }
</style>
