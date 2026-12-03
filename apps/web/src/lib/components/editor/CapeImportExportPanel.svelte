<script lang="ts">
  import FileDropZone from '$lib/components/ui/FileDropZone.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import { capeState, loadFromImage, loadFromUrl, exportAsPng } from '$lib/stores/cape-editor.svelte';
  import { captureToolUsed } from '$lib/analytics';

  let { apiBase = '' }: { apiBase?: string } = $props();

  let username = $state('');
  // Comment la cape est arrivée, jamais laquelle : le pseudo saisi reste ici.
  let source = $state<'file' | 'username' | 'blank'>('blank');
  let loading = $state(false);
  let error = $state('');

  function handleFile(file: File) {
    if (!file.type.startsWith('image/')) { error = 'Le fichier doit être une image PNG'; return; }
    error = '';
    const reader = new FileReader();
    reader.onload = () => {
      const img = new Image();
      img.onload = () => loadFromImage(img);
      img.src = reader.result as string;
    };
    reader.readAsDataURL(file);
    source = 'file';
  }

  async function loadFromUsername() {
    if (!username.trim()) return;
    loading = true; error = '';
    try {
      const capeUrl = `${apiBase}/api/v1/cape/optifine/${encodeURIComponent(username.trim())}`;
      await loadFromUrl(capeUrl);
      source = 'username';
    } catch (e: any) {
      error = e.message || 'Cape introuvable';
    } finally { loading = false; }
  }

  /** Comme pour le skin : c'est le téléchargement qui fait l'usage. */
  function exportCape() {
    exportAsPng();
    captureToolUsed('cape-editor', { source });
  }
</script>

<section class="tool-panel">
  <h3>Importer et exporter</h3>

  <FileDropZone accept="image/png" label="Glisse une cape PNG ici ou clique pour la choisir" onfile={handleFile} />

  <div>
    <label class="label" for="cape-editor-username">Cape OptiFine d’un joueur</label>
    <div class="input-row">
      <input
        id="cape-editor-username"
        class="input"
        type="text"
        bind:value={username}
        placeholder="Pseudo Minecraft"
        autocomplete="off"
        spellcheck="false"
        onkeydown={(e) => e.key === 'Enter' && loadFromUsername()}
      />
      <button type="button" class="btn" disabled={loading || !username.trim()} onclick={loadFromUsername}>
        {loading ? 'Chargement…' : 'Charger'}
      </button>
    </div>
  </div>

  {#if error}<p class="error" role="alert">{error}</p>{/if}

  <button type="button" class="btn btn-primary" onclick={exportCape}>
    <Icon name="download" size={16} />
    Télécharger la cape en PNG
  </button>
</section>

<style>
  .input-row .input {
    min-width: 0;
  }

  .input-row .btn {
    flex: none;
  }

  .error {
    color: var(--bad);
    font-size: 0.9rem;
    font-weight: 700;
  }
</style>
