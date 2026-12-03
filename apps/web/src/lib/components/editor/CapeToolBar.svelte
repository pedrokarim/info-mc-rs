<script lang="ts">
  /** La barre d'outils de l'éditeur de skin, branchée sur l'état de la cape. */
  import ToolBar from './ToolBar.svelte';
  import { capeState } from '$lib/stores/cape-editor.svelte';
</script>

<ToolBar state={capeState} />
