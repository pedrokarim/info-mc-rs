<script lang="ts">
  import Icon from '$lib/components/ui/Icon.svelte';
  import * as skinStore from '$lib/stores/skin-editor.svelte';

  /** Les quatre fonctions d'historique d'un éditeur : skin et cape exposent les mêmes. */
  type HistoryStore = {
    undo: () => void;
    redo: () => void;
    getHistoryLength: () => number;
    getRedoLength: () => number;
  };

  let {
    store = skinStore,
  }: {
    /** L'historique du skin par défaut ; CapeHistoryControls passe celui de la cape. */
    store?: HistoryStore;
  } = $props();
</script>

<div>
  <span class="label">Historique</span>
  <div class="seg" role="group" aria-label="Historique">
    <button
      type="button"
      class="btn btn-icon"
      disabled={store.getHistoryLength() === 0}
      onclick={store.undo}
      aria-label="Annuler"
      aria-keyshortcuts="Control+Z"
      title="Annuler (Ctrl+Z)"
    >
      <Icon name="undo" size={24} />
    </button>
    <button
      type="button"
      class="btn btn-icon"
      disabled={store.getRedoLength() === 0}
      onclick={store.redo}
      aria-label="Rétablir"
      aria-keyshortcuts="Control+Shift+Z"
      title="Rétablir (Ctrl+Maj+Z)"
    >
      <Icon name="redo" size={24} />
    </button>
  </div>
</div>
