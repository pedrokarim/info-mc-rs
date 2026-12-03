<script lang="ts">
  /** Les boutons d'historique de l'éditeur de skin, branchés sur l'historique de la cape. */
  import HistoryControls from './HistoryControls.svelte';
  import * as capeStore from '$lib/stores/cape-editor.svelte';
</script>

<HistoryControls store={capeStore} />
