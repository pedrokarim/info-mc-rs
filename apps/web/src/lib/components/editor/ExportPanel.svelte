<script lang="ts">
  import type { EditorState } from '$lib/utils/motd';
  import { toLegacy, toJsonComponent, toMiniMessage, DEFAULT_STYLE } from '$lib/utils/motd';
  import type { StyledChar } from '$lib/utils/motd';
  import Icon from '$lib/components/ui/Icon.svelte';
  import { captureToolUsed } from '$lib/analytics';

  let {
    lines,
  }: {
    lines: EditorState;
  } = $props();

  let selectedTab = $state('legacy');
  let copied = $state(false);

  const tabs = [
    { label: 'Codes §', value: 'legacy' },
    { label: 'Codes &', value: 'ampersand' },
    { label: 'JSON', value: 'json' },
    { label: 'MiniMessage', value: 'minimessage' },
  ];

  function allChars(): StyledChar[] {
    const result: StyledChar[] = [...lines[0].chars];
    if (lines[1].chars.length > 0) {
      result.push({ char: '\n', style: { ...DEFAULT_STYLE } });
      result.push(...lines[1].chars);
    }
    return result;
  }

  const exportLegacy = $derived(
    lines.map((l) => toLegacy(l.chars, '§')).join('\n'),
  );

  const exportAmpersand = $derived(
    lines.map((l) => toLegacy(l.chars, '&')).join('\n'),
  );

  const exportJson = $derived(
    JSON.stringify(toJsonComponent(allChars()), null, 2),
  );

  const exportMiniMessage = $derived(
    lines.map((l) => toMiniMessage(l.chars)).join('<newline>'),
  );

  const currentExport = $derived(
    selectedTab === 'legacy' ? exportLegacy
    : selectedTab === 'ampersand' ? exportAmpersand
    : selectedTab === 'json' ? exportJson
    : exportMiniMessage,
  );

  async function copyToClipboard() {
    try {
      await navigator.clipboard.writeText(currentExport);
      copied = true;
      setTimeout(() => { copied = false; }, 1500);
    } catch {
      // Repli pour les navigateurs sans API presse-papiers
      const ta = document.createElement('textarea');
      ta.value = currentExport;
      document.body.appendChild(ta);
      ta.select();
      document.execCommand('copy');
      document.body.removeChild(ta);
      copied = true;
      setTimeout(() => { copied = false; }, 1500);
    }

    // Après le `try`/`catch`, et non dans chacune des deux branches : elles se
    // distinguent par la technique de copie, pas par ce que le visiteur a fait.
    // Le format exporté est la seule chose qui sépare deux usages de l'outil ;
    // le texte du MOTD, lui, est de la saisie libre.
    captureToolUsed('motd-editor', { format: selectedTab });
  }
</script>

<div class="export-panel">
  <div class="export-head">
    <div class="seg seg-wrap" role="group" aria-label="Format d’export">
      {#each tabs as tab (tab.value)}
        <button
          type="button"
          class="btn btn-sm"
          aria-pressed={selectedTab === tab.value}
          onclick={() => { selectedTab = tab.value; }}
        >
          {tab.label}
        </button>
      {/each}
    </div>

    <button type="button" class="btn btn-sm" onclick={copyToClipboard}>
      <Icon name={copied ? 'check' : 'copy'} size={16} />
      <span>{copied ? 'Copié' : 'Copier le code'}</span>
      <span class="sr-only" aria-live="polite">{copied ? 'Copié dans le presse-papiers' : ''}</span>
    </button>
  </div>

  <!-- Deux lignes vides donnent encore un retour à la ligne : le message vide se fie au texte réduit. -->
  <pre class="code-box" class:empty={!currentExport.trim()}>{currentExport.trim() ? currentExport : 'Rien à exporter pour l’instant.'}</pre>
</div>

<style>
  .export-panel {
    display: grid;
    gap: var(--s3);
    min-width: 0;
  }

  .export-head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--s2);
  }

  .code-box.empty {
    color: var(--faint);
    font-family: var(--font-ui);
  }
</style>
