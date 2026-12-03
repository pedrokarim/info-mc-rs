<script lang="ts">
  import { onMount } from 'svelte';
  import EditorShell from './EditorShell.svelte';
  import CapeCanvas from './CapeCanvas.svelte';
  import CapeEditorViewer3D from './CapeEditorViewer3D.svelte';
  import CapeToolBar from './CapeToolBar.svelte';
  import CapeHistoryControls from './CapeHistoryControls.svelte';
  import CapeViewerControlPanel from './CapeViewerControlPanel.svelte';
  import CapeImportExportPanel from './CapeImportExportPanel.svelte';
  import CapePresetGrid from './CapePresetGrid.svelte';
  import ColorPicker from '$lib/components/ui/ColorPicker.svelte';
  import ColorPalette from '$lib/components/ui/ColorPalette.svelte';
  import { capeState, undo, redo, exportAsPng, loadPreset } from '$lib/stores/cape-editor.svelte';
  import type { Tool } from '$lib/stores/cape-editor.svelte';

  let { apiBase = '' }: { apiBase?: string } = $props();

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
    if (e.key === '+' || e.key === '=') { capeState.zoom = Math.min(48, capeState.zoom + 1); return; }
    if (e.key === '-') { capeState.zoom = Math.max(1, capeState.zoom - 1); return; }
    if (e.key === 'm' || e.key === 'M') { capeState.mirrorMode = !capeState.mirrorMode; return; }

    const tool = toolShortcuts[e.key.toLowerCase()];
    if (tool) capeState.activeTool = tool;
  }

  function handlePaletteSelect(c: { r: number; g: number; b: number; a: number }) {
    capeState.primaryColor = { ...c };
  }

  onMount(() => {
    loadPreset('mojang');
    window.addEventListener('keydown', handleKeydown);
    return () => window.removeEventListener('keydown', handleKeydown);
  });
</script>

<EditorShell settingsLabel="Réglages de la cape" textureHeight={300}>
  {#snippet tools()}
    <CapeToolBar />
    <CapeHistoryControls />
    <div>
      <span class="label">Couleur</span>
      <div class="stack">
        <ColorPicker bind:color={capeState.primaryColor} showAlpha={true} />
        <ColorPalette selected={capeState.primaryColor} recentColors={capeState.recentColors} onselect={handlePaletteSelect} />
      </div>
    </div>
  {/snippet}

  {#snippet viewer()}
    <CapeEditorViewer3D />
  {/snippet}

  {#snippet texture()}
    <CapeCanvas />
  {/snippet}

  {#snippet settings()}
    <CapeViewerControlPanel />
    <CapeImportExportPanel {apiBase} />
    <CapePresetGrid />
  {/snippet}
</EditorShell>
