<script lang="ts">
  import { onMount } from 'svelte';
  import EditorShell from './EditorShell.svelte';
  import SkinCanvas from './SkinCanvas.svelte';
  import SkinEditorViewer3D from './SkinEditorViewer3D.svelte';
  import ToolBar from './ToolBar.svelte';
  import BodyPartMap from './BodyPartMap.svelte';
  import ViewerControlPanel from './ViewerControlPanel.svelte';
  import HistoryControls from './HistoryControls.svelte';
  import ImportExportPanel from './ImportExportPanel.svelte';
  import ColorPicker from '$lib/components/ui/ColorPicker.svelte';
  import ColorPalette from '$lib/components/ui/ColorPalette.svelte';
  import {
    editorState, undo, redo, exportAsPng, loadTemplate,
  } from '$lib/stores/skin-editor.svelte';
  import type { Tool } from '$lib/stores/skin-editor.svelte';

  let {
    apiBase = '',
  }: {
    apiBase?: string;
  } = $props();

  const toolShortcuts: Record<string, Tool> = {
    p: 'pencil', e: 'eraser', i: 'eyedropper', g: 'fill',
    l: 'line', r: 'rect', h: 'pan',
  };

  function handleKeydown(e: KeyboardEvent) {
    const tag = (e.target as HTMLElement)?.tagName;
    if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return;

    if ((e.ctrlKey || e.metaKey) && e.key === 'z' && !e.shiftKey) { e.preventDefault(); undo(); return; }
    if ((e.ctrlKey || e.metaKey) && (e.key === 'Z' || (e.key === 'z' && e.shiftKey))) { e.preventDefault(); redo(); return; }
    if ((e.ctrlKey || e.metaKey) && e.key === 's') { e.preventDefault(); exportAsPng(); return; }

    if (e.key === '+' || e.key === '=') { editorState.zoom = Math.min(32, editorState.zoom + 1); return; }
    if (e.key === '-') { editorState.zoom = Math.max(1, editorState.zoom - 1); return; }
    if (e.key === 'm' || e.key === 'M') { editorState.mirrorMode = !editorState.mirrorMode; return; }

    const tool = toolShortcuts[e.key.toLowerCase()];
    if (tool) editorState.activeTool = tool;
  }

  function handlePaletteSelect(c: { r: number; g: number; b: number; a: number }) {
    editorState.primaryColor = { ...c };
  }

  function handlePickerChange(c: { r: number; g: number; b: number; a: number }) {
    editorState.primaryColor = { ...c };
  }

  onMount(() => {
    loadTemplate('steve');
    window.addEventListener('keydown', handleKeydown);
    return () => window.removeEventListener('keydown', handleKeydown);
  });
</script>

<EditorShell settingsLabel="Réglages du skin">
  {#snippet tools()}
    <ToolBar />
    <HistoryControls />
    <div>
      <span class="label">Couleur</span>
      <div class="stack">
        <ColorPicker bind:color={editorState.primaryColor} showAlpha={true} onchange={handlePickerChange} />
        <ColorPalette
          selected={editorState.primaryColor}
          recentColors={editorState.recentColors}
          onselect={handlePaletteSelect}
        />
      </div>
    </div>
  {/snippet}

  {#snippet viewer()}
    <SkinEditorViewer3D />
  {/snippet}

  {#snippet texture()}
    <SkinCanvas />
  {/snippet}

  {#snippet settings()}
    <BodyPartMap />
    <ViewerControlPanel />
    <ImportExportPanel {apiBase} />
  {/snippet}
</EditorShell>
