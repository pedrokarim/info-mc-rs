<script lang="ts">
  import FileDropZone from '$lib/components/ui/FileDropZone.svelte';
  import NbtTreeView from '$lib/components/ui/NbtTreeView.svelte';
  import StructurePresetTree from '$lib/components/ui/StructurePresetTree.svelte';
  import Slider from '$lib/components/ui/Slider.svelte';
  import StructureViewer3D from './StructureViewer3D.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import { parseNbt, nbtToTree, extractStructure } from '$lib/utils/nbt-parser';
  import type { NbtTag, StructureData } from '$lib/utils/nbt-parser';
  import { captureToolUsed } from '$lib/analytics';

  let tree = $state<NbtTag | null>(null);
  let structure = $state<StructureData | null>(null);
  let layerY = $state(-1);
  let brightness = $state(100);
  let loading = $state(false);
  let error = $state('');
  let fileName = $state('');

  async function loadPreset(path: string) {
    loading = true;
    error = '';
    fileName = path.split('/').pop() ?? 'structure.nbt';
    tree = null;
    structure = null;

    try {
      const res = await fetch(path);
      if (!res.ok) throw new Error(`Fichier introuvable : ${path}`);
      const buffer = new Uint8Array(await res.arrayBuffer());
      const parsed = parseNbt(buffer);
      tree = nbtToTree(parsed);
      structure = extractStructure(parsed);
      if (structure) layerY = -1;
      // L'ouverture réussie *est* l'usage : ce visualiseur n'a pas d'autre
      // sortie que ce qu'il affiche. En cas d'échec de parsing, rien n'est
      // émis : un fichier illisible n'est pas une utilisation.
      captureToolUsed('nbt-viewer', { source: 'preset', structure: structure !== null });
    } catch (e: any) {
      error = `Erreur : ${e.message || 'format invalide'}`;
    } finally {
      loading = false;
    }
  }

  async function handleFile(file: File) {
    if (!file.name.endsWith('.nbt') && !file.name.endsWith('.schematic') && !file.name.endsWith('.dat')) {
      error = 'Format non pris en charge. Choisis un fichier .nbt, .schematic ou .dat.';
      return;
    }

    loading = true;
    error = '';
    fileName = file.name;
    tree = null;
    structure = null;

    try {
      const buffer = new Uint8Array(await file.arrayBuffer());
      const parsed = parseNbt(buffer);

      // Build tree
      tree = nbtToTree(parsed);

      // Try to extract structure data
      structure = extractStructure(parsed);
      if (structure) {
        layerY = -1; // Show all layers
      }
      // Le nom du fichier n'est pas transmis : c'est une donnée du poste du
      // visiteur. Seule son extension dit quelque chose d'utile.
      captureToolUsed('nbt-viewer', {
        source: 'file',
        extension: file.name.slice(file.name.lastIndexOf('.')),
        structure: structure !== null,
      });
    } catch (e: unknown) {
      // Les messages du lecteur sont techniques et en anglais : ils restent dans la console.
      console.warn('NBT illisible', e);
      error = 'Ce fichier ne se lit pas comme du NBT. Il faut un fichier .nbt, .schematic ou .dat du jeu.';
    } finally {
      loading = false;
    }
  }
</script>

<div class="nbt-viewer">
  {#if !tree}
    <!-- Dépôt d'un fichier, ou une structure du jeu -->
    <div class="intro-layout">
      <div class="drop-section">
        <FileDropZone
          accept=".nbt,.schematic,.dat"
          label="Dépose un fichier .nbt ici ou clique pour parcourir"
          onfile={handleFile}
        />
        {#if loading}
          <span class="status loading">Lecture du fichier…</span>
        {/if}
        {#if error}
          <p class="error" role="alert">{error}</p>
        {/if}
      </div>
      <section class="tool-panel">
        <StructurePresetTree onselect={loadPreset} />
      </section>
    </div>
  {:else}
    <!-- En-tête : le fichier ouvert -->
    <div class="viewer-header panel">
      <div class="header-info">
        <h2 class="file-name">{fileName}</h2>
        {#if structure}
          <ul class="meta">
            <li>{structure.size[0]}×{structure.size[1]}×{structure.size[2]}</li>
            <li>{structure.blocks.length} blocs</li>
            <li>{structure.palette.length} dans la palette</li>
            <li>DataVersion {structure.dataVersion}</li>
          </ul>
        {/if}
      </div>
      <button type="button" class="btn" onclick={() => { tree = null; structure = null; fileName = ''; }}>
        <Icon name="file" size={16} />
        Ouvrir un autre fichier
      </button>
    </div>

    <div class="viewer-content">
      <section class="tool-panel tree-panel">
        <h3>Arbre NBT</h3>
        <div class="tree-scroll sunken">
          <NbtTreeView tag={tree} />
        </div>
      </section>

      <div class="viewer-panel">
        {#if structure}
          <div class="viewer-3d-area sunken">
            <StructureViewer3D {structure} {layerY} {brightness} />
          </div>
          <section class="tool-panel">
            <Slider
              bind:value={layerY}
              min={-1}
              max={structure.size[1] - 1}
              step={1}
              label="Couche Y"
              showValue={true}
            />
            <span class="layer-hint">{layerY === -1 ? 'Toutes les couches' : `Couche Y = ${layerY}`}</span>
            <Slider
              bind:value={brightness}
              min={10}
              max={150}
              step={5}
              label="Luminosité"
              showValue={true}
            />
          </section>
        {:else}
          <section class="tool-panel no-structure">
            <p>Ce fichier NBT ne contient pas de structure à afficher en 3D.</p>
            <p class="muted">Son arbre NBT est à gauche.</p>
          </section>
        {/if}
      </div>
    </div>
  {/if}
</div>

<style>
  .nbt-viewer {
    display: grid;
    gap: var(--s4);
    width: 100%;
    min-width: 0;
  }

  .intro-layout {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 320px);
    gap: var(--s4);
    align-items: start;
  }

  .drop-section {
    display: grid;
    gap: var(--s2);
    align-content: center;
    min-width: 0;
    min-height: 200px;
  }

  .error {
    color: var(--bad);
    font-weight: 700;
  }

  .viewer-header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--s3);
    padding: var(--s3) var(--s4);
  }

  .header-info {
    display: grid;
    gap: var(--s1);
    min-width: 0;
  }

  .file-name {
    overflow-wrap: anywhere;
    font-family: var(--font-ui);
    font-size: 1.25rem;
    font-weight: 700;
  }

  .meta {
    display: flex;
    flex-wrap: wrap;
    gap: var(--s1) var(--s3);
    margin: 0;
    padding: 0;
    list-style: none;
    color: var(--muted);
    font-size: 0.9rem;
    font-variant-numeric: tabular-nums;
  }

  .viewer-content {
    display: grid;
    grid-template-columns: minmax(0, 340px) minmax(0, 1fr);
    gap: var(--s4);
    min-height: 500px;
  }

  .tree-panel {
    grid-template-rows: auto minmax(0, 1fr);
    align-content: start;
  }

  .tree-scroll {
    max-height: calc(100vh - 260px);
    padding: var(--s2);
    overflow: auto;
  }

  .viewer-panel {
    display: grid;
    grid-template-rows: minmax(400px, 1fr) auto;
    gap: var(--s4);
    min-width: 0;
  }

  .viewer-3d-area {
    min-height: 400px;
    overflow: hidden;
  }

  .layer-hint {
    color: var(--muted);
    font-size: 0.88rem;
  }

  .no-structure {
    align-content: center;
    justify-items: center;
    text-align: center;
  }

  @media (max-width: 800px) {
    .intro-layout,
    .viewer-content {
      grid-template-columns: minmax(0, 1fr);
    }

    .tree-scroll {
      max-height: 300px;
    }
  }
</style>
