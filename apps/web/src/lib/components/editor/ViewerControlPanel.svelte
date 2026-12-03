<script lang="ts">
  import Checkbox from '$lib/components/ui/Checkbox.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import { editorState } from '$lib/stores/skin-editor.svelte';
  import { BODY_PARTS } from '$lib/utils/skin-uv-regions';
</script>

<section class="tool-panel">
  <h3>Calques et affichage</h3>

  <div>
    <span class="label">Calque actif</span>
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

  <!-- Visibilité de chaque partie : un bouton enfoncé = la couche est affichée. -->
  <div>
    <span class="label">Parties visibles</span>
    <div class="visibility" role="group" aria-label="Parties visibles">
      <span></span>
      <span class="col-head" aria-hidden="true">Base</span>
      <span class="col-head" aria-hidden="true">Surcouche</span>
      {#each BODY_PARTS as part (part.id)}
        <span class="part-name">
          <!-- La couleur de la zone sur le canevas, définie dans BODY_PARTS. -->
          <span class="part-swatch" style="background: {part.color}"></span>
          <span class="part-label" title={part.label}>{part.label}</span>
        </span>
        <button
          type="button"
          class="btn btn-sm btn-icon"
          aria-pressed={editorState.partVisibility[part.id].base}
          aria-label="{part.label}, base"
          title="{part.label}, base"
          onclick={() => (editorState.partVisibility[part.id].base = !editorState.partVisibility[part.id].base)}
        >
          <Icon name="eye" size={16} />
        </button>
        <button
          type="button"
          class="btn btn-sm btn-icon"
          aria-pressed={editorState.partVisibility[part.id].overlay}
          aria-label="{part.label}, surcouche"
          title="{part.label}, surcouche"
          onclick={() => (editorState.partVisibility[part.id].overlay = !editorState.partVisibility[part.id].overlay)}
        >
          <Icon name="eye" size={16} />
        </button>
      {/each}
    </div>
  </div>

  <div>
    <span class="label">Affichage</span>
    <div class="options">
      <Checkbox bind:checked={editorState.showGrid} label="Grille" />
      <Checkbox bind:checked={editorState.showBodyPartOverlay} label="Zones du corps" />
      <Checkbox bind:checked={editorState.wireframeMode} label="Fil de fer" />
      <Checkbox bind:checked={editorState.animationPaused} label="Animation en pause" />
    </div>
  </div>

  <button type="button" class="btn btn-sm reset" onclick={() => editorState.cameraResetTrigger++}>
    <Icon name="reload" size={16} />
    Réinitialiser la caméra
  </button>
</section>

<style>
  .visibility {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    align-items: center;
    justify-items: center;
    gap: var(--s2);
  }

  .col-head {
    color: var(--muted);
    font-size: 0.85rem;
  }

  .part-name {
    display: flex;
    align-items: center;
    gap: var(--s2);
    justify-self: stretch;
    min-width: 0;
  }

  .part-swatch {
    flex: none;
    width: 10px;
    height: 10px;
  }

  .part-label {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 0.9rem;
  }

  .options {
    display: grid;
    gap: var(--s2);
    justify-items: start;
  }

  .reset {
    justify-self: start;
  }
</style>
