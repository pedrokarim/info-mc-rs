<script lang="ts">
  import Checkbox from '$lib/components/ui/Checkbox.svelte';
  import { editorState } from '$lib/stores/skin-editor.svelte';
</script>

<div class="stack">
  <div>
    <span class="label">Calques</span>
    <div class="seg" role="group" aria-label="Calque actif">
      <button
        type="button"
        class="btn btn-sm"
        aria-pressed={editorState.activeLayer === 'base'}
        onclick={() => (editorState.activeLayer = 'base')}
      >Base</button>
      <button
        type="button"
        class="btn btn-sm"
        aria-pressed={editorState.activeLayer === 'overlay'}
        onclick={() => (editorState.activeLayer = 'overlay')}
      >Surcouche</button>
    </div>
  </div>

  <div class="options">
    <Checkbox bind:checked={editorState.showGrid} label="Grille" />
    <Checkbox bind:checked={editorState.showBodyPartOverlay} label="Zones du corps" />
  </div>
</div>

<style>
  .options {
    display: grid;
    gap: var(--s2);
    justify-items: start;
  }
</style>
