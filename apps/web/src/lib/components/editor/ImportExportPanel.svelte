<script lang="ts">
  import Checkbox from '$lib/components/ui/Checkbox.svelte';
  import FileDropZone from '$lib/components/ui/FileDropZone.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import {
    editorState, loadFromImage, loadFromUrl, exportAsPng, loadTemplate,
  } from '$lib/stores/skin-editor.svelte';
  import { captureToolUsed } from '$lib/analytics';

  let {
    apiBase = '',
  }: {
    apiBase?: string;
  } = $props();

  let username = $state('');
  // Comment le skin est entré dans l'éditeur, et surtout pas *lequel* :
  // un pseudo de joueur est une donnée saisie, elle ne sort pas d'ici.
  let source = $state<'file' | 'username' | 'template' | 'blank'>('blank');
  let loading = $state(false);
  let error = $state('');

  function handleFile(file: File) {
    if (!file.type.startsWith('image/')) {
      error = 'Le fichier doit être une image PNG';
      return;
    }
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
    loading = true;
    error = '';
    try {
      const res = await fetch(`${apiBase}/api/v1/player/${encodeURIComponent(username.trim())}`);
      if (!res.ok) throw new Error('Joueur introuvable');
      const data = await res.json();
      if (!data.skin?.url) throw new Error('Aucun skin trouvé');
      editorState.slim = data.skin.model === 'slim';
      await loadFromUrl(data.skin.url);
      source = 'username';
    } catch (e: any) {
      error = e.message || 'Erreur lors du chargement';
    } finally {
      loading = false;
    }
  }

  function chooseTemplate(name: 'steve' | 'alex' | 'pedrokarim' | 'blank') {
    loadTemplate(name);
    source = name === 'blank' ? 'blank' : 'template';
  }

  /**
   * Le téléchargement est le moment où l'outil a servi : charger un skin pour
   * le regarder tourner est fréquent et ne prouve rien.
   */
  function exportSkin() {
    exportAsPng();
    captureToolUsed('skin-editor', { source, slim: editorState.slim });
  }
</script>

<section class="tool-panel">
  <h3>Importer et exporter</h3>

  <FileDropZone
    accept="image/png"
    label="Glisse un skin PNG ici ou clique pour le choisir"
    onfile={handleFile}
  />

  <div>
    <label class="label" for="skin-editor-username">Skin d’un joueur</label>
    <div class="input-row">
      <input
        id="skin-editor-username"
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

  {#if error}
    <p class="error" role="alert">{error}</p>
  {/if}

  <div>
    <span class="label">Partir d’un modèle</span>
    <div class="templates">
      <button type="button" class="btn btn-sm" onclick={() => chooseTemplate('steve')}>Steve</button>
      <button type="button" class="btn btn-sm" onclick={() => chooseTemplate('alex')}>Alex</button>
      <button type="button" class="btn btn-sm" onclick={() => chooseTemplate('pedrokarim')}>PedroKarim</button>
      <button type="button" class="btn btn-sm" onclick={() => chooseTemplate('blank')}>Vierge</button>
    </div>
  </div>

  <Checkbox bind:checked={editorState.slim} label="Bras fins (modèle Alex)" />

  <button type="button" class="btn btn-primary" onclick={exportSkin}>
    <Icon name="download" size={16} />
    Télécharger le skin en PNG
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

  .templates {
    display: flex;
    flex-wrap: wrap;
    gap: var(--s2);
  }
</style>
