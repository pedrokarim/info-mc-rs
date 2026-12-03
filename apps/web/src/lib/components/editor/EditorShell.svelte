<script lang="ts">
  /**
   * Le gabarit commun des éditeurs de skin et de cape : outils et couleur à gauche, vue 3D au
   * centre avec la texture 2D repliable dessous, réglages à droite.
   */
  import type { Snippet } from 'svelte';

  let {
    tools,
    viewer,
    texture,
    settings,
    settingsLabel,
    textureHeight = 360,
  }: {
    /** Colonne de gauche, posée dans un `.tool-panel`. */
    tools: Snippet;
    /** La vue 3D, posée dans un cadre creusé. */
    viewer: Snippet;
    /** Le canevas 2D, rendu seulement quand on l'affiche. */
    texture: Snippet;
    /** Colonne de droite : une pile de `.tool-panel`. */
    settings: Snippet;
    /** Nom de la colonne de droite pour les lecteurs d'écran. */
    settingsLabel: string;
    /** Hauteur du canevas 2D, en pixels. */
    textureHeight?: number;
  } = $props();

  let show2D = $state(false);
</script>

<div class="editor-shell">
  <aside class="editor-left tool-panel" aria-label="Outils et couleur">
    {@render tools()}
  </aside>

  <div class="editor-center">
    <div class="viewer-area sunken">
      {@render viewer()}
    </div>

    <button type="button" class="btn btn-sm toggle-2d" aria-expanded={show2D} onclick={() => (show2D = !show2D)}>
      {show2D ? 'Masquer la texture 2D' : 'Afficher la texture 2D'}
    </button>

    {#if show2D}
      <div class="texture-area" style="height: {textureHeight}px">
        {@render texture()}
      </div>
    {/if}
  </div>

  <aside class="editor-right" aria-label={settingsLabel}>
    {@render settings()}
  </aside>
</div>

<style>
  /* Les colonnes latérales restent visibles au défilement, sous l'en-tête collant de 64 px. */
  .editor-shell {
    --sticky-top: calc(64px + var(--s3));

    display: grid;
    /* Colonne de gauche fixe : la palette (8 cases de 24 px) y tient, même avec la barre de
       défilement de la colonne, et le sélecteur de couleur ne s'étire pas sur toute la place. */
    grid-template-columns: minmax(0, 284px) minmax(0, 1fr) minmax(0, 300px);
    gap: var(--s4);
    align-items: start;
    width: 100%;
  }

  .editor-left,
  .editor-right {
    position: sticky;
    top: var(--sticky-top);
    max-height: calc(100vh - var(--sticky-top) - var(--s3));
    overflow-x: hidden;
    overflow-y: auto;
  }

  .editor-right {
    display: grid;
    gap: var(--s4);
    min-width: 0;
  }

  .editor-center {
    display: grid;
    gap: var(--s3);
    min-width: 0;
  }

  .viewer-area {
    display: flex;
    justify-content: center;
    align-items: center;
    min-height: 500px;
    overflow: hidden;
  }

  .toggle-2d {
    justify-self: start;
  }

  @media (max-width: 1100px) {
    .editor-shell {
      grid-template-columns: minmax(0, 284px) minmax(0, 1fr);
    }

    .editor-right {
      grid-column: 1 / -1;
      grid-template-columns: repeat(auto-fit, minmax(min(100%, 260px), 1fr));
      align-items: start;
      position: static;
      max-height: none;
      overflow: visible;
    }
  }

  @media (max-width: 640px) {
    .editor-shell {
      grid-template-columns: minmax(0, 1fr);
    }

    .editor-left {
      position: static;
      max-height: none;
      overflow: visible;
    }

    .viewer-area {
      min-height: 350px;
    }
  }
</style>
