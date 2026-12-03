<script lang="ts">
  import Icon from '$lib/components/ui/Icon.svelte';
  import { editorState } from '$lib/stores/skin-editor.svelte';
  import type { Tool } from '$lib/stores/skin-editor.svelte';
  import type { IconName } from '$lib/icons';

  /** Ce que la barre lit et modifie : l'éditeur de skin et celui de cape ont les mêmes champs. */
  type DrawingState = {
    activeTool: Tool;
    mirrorMode: boolean;
    rectFillMode: 'filled' | 'outline';
  };

  let {
    state = editorState,
  }: {
    /** L'état de l'éditeur ; celui du skin par défaut, CapeToolBar passe celui de la cape. */
    state?: DrawingState;
  } = $props();

  type ToolDef = { id: Tool; label: string; shortcut: string; icon: IconName };

  /*
   * icons.ts n'a ni crayon, ni gomme, ni pipette, ni pot de peinture : chaque outil prend
   * l'icône la plus proche parmi celles déjà importées. Le nom de l'outil et son raccourci
   * restent dans l'infobulle et l'aria-label.
   */
  const paintTools: ToolDef[] = [
    { id: 'pencil', label: 'Crayon', shortcut: 'P', icon: 'pencil' },
    { id: 'eraser', label: 'Gomme', shortcut: 'E', icon: 'eraser' },
    { id: 'fill', label: 'Remplissage', shortcut: 'G', icon: 'brush' },
    { id: 'eyedropper', label: 'Pipette', shortcut: 'I', icon: 'pipette' },
  ];

  const shapeTools: ToolDef[] = [
    { id: 'line', label: 'Ligne', shortcut: 'L', icon: 'minus' },
    { id: 'rect', label: 'Rectangle', shortcut: 'R', icon: 'square' },
    { id: 'pan', label: 'Déplacer la vue', shortcut: 'H', icon: 'hand' },
  ];
</script>

{#snippet toolButton(tool: ToolDef)}
  <button
    type="button"
    class="btn btn-icon"
    aria-pressed={state.activeTool === tool.id}
    aria-label={tool.label}
    aria-keyshortcuts={tool.shortcut}
    title="{tool.label} ({tool.shortcut})"
    onclick={() => (state.activeTool = tool.id)}
  >
    <Icon name={tool.icon} size={24} />
  </button>
{/snippet}

<div>
  <span class="label">Outils</span>
  <div class="tools" role="toolbar" aria-label="Outils de dessin">
    <div class="seg" role="group" aria-label="Peindre">
      {#each paintTools as tool (tool.id)}
        {@render toolButton(tool)}
      {/each}
    </div>

    <div class="seg" role="group" aria-label="Formes et vue">
      {#each shapeTools as tool (tool.id)}
        {@render toolButton(tool)}
      {/each}
    </div>

    <button
      type="button"
      class="btn btn-icon"
      aria-pressed={state.mirrorMode}
      aria-label="Miroir"
      aria-keyshortcuts="M"
      title="Miroir (M)"
      onclick={() => (state.mirrorMode = !state.mirrorMode)}
    >
      <Icon name="flip" size={24} />
    </button>

    {#if state.activeTool === 'rect'}
      <div class="seg" role="group" aria-label="Remplissage du rectangle">
        <button
          type="button"
          class="btn btn-sm"
          aria-pressed={state.rectFillMode === 'filled'}
          onclick={() => (state.rectFillMode = 'filled')}
        >Plein</button>
        <button
          type="button"
          class="btn btn-sm"
          aria-pressed={state.rectFillMode === 'outline'}
          onclick={() => (state.rectFillMode = 'outline')}
        >Contour</button>
      </div>
    {/if}
  </div>
</div>

<style>
  .tools {
    display: flex;
    flex-wrap: wrap;
    gap: var(--s2);
  }
</style>
