<script lang="ts">
  /** Zone de dépôt : une zone creusée au cadre pointillé, qui passe à l'or quand un fichier la survole. */
  import Icon from './Icon.svelte';

  let {
    accept = 'image/png',
    label = 'Glisser un fichier ici ou cliquer pour parcourir',
    multiple = false,
    onfile,
  }: {
    accept?: string;
    label?: string;
    multiple?: boolean;
    onfile?: (file: File) => void;
  } = $props();

  let dragOver = $state(false);
  let fileInput: HTMLInputElement;

  function handleDrop(e: DragEvent) {
    e.preventDefault();
    dragOver = false;
    const files = e.dataTransfer?.files;
    if (files && files.length > 0) {
      for (let i = 0; i < (multiple ? files.length : 1); i++) {
        onfile?.(files[i]);
      }
    }
  }

  function handleDragOver(e: DragEvent) {
    e.preventDefault();
    dragOver = true;
  }

  function handleDragLeave() {
    dragOver = false;
  }

  function handleClick() {
    fileInput?.click();
  }

  function handleFileChange(e: Event) {
    const input = e.target as HTMLInputElement;
    const files = input.files;
    if (files && files.length > 0) {
      for (let i = 0; i < (multiple ? files.length : 1); i++) {
        onfile?.(files[i]);
      }
    }
    input.value = '';
  }
</script>

<button
  class="dropzone"
  class:drag-over={dragOver}
  type="button"
  ondrop={handleDrop}
  ondragover={handleDragOver}
  ondragleave={handleDragLeave}
  onclick={handleClick}
  aria-label={label}
>
  <Icon name="upload" size={24} />
  <span class="dropzone-label">{label}</span>
  <input
    bind:this={fileInput}
    type="file"
    {accept}
    {multiple}
    onchange={handleFileChange}
    class="dropzone-input"
    tabindex={-1}
  />
</button>

<style>
  .dropzone {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--s2);
    width: 100%;
    min-width: 0;
    min-height: 96px;
    padding: var(--s4) var(--s3);
    border: 2px dashed var(--faint);
    background: var(--sunken);
    color: var(--muted);
    font: 700 0.95rem/1.4 var(--font-ui);
    cursor: pointer;
    transition: background-color var(--ease);
  }

  .dropzone:hover,
  .dropzone.drag-over {
    border-color: var(--accent);
    background: var(--selected);
    color: var(--ink-strong);
  }

  .dropzone-label {
    max-width: 100%;
    text-align: center;
    overflow-wrap: anywhere;
  }

  .dropzone-input {
    position: absolute;
    width: 0;
    height: 0;
    opacity: 0;
    pointer-events: none;
  }
</style>
