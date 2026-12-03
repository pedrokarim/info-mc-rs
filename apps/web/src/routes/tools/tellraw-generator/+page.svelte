<script lang="ts">
  import ToolPage from '$lib/components/ToolPage.svelte';
  import type { McStyle, StyledChar, EditorLine, CommandType } from '$lib/utils/motd';
  import {
    DEFAULT_STYLE, cloneStyle,
    toPreviewHtml, toJsonComponent, toCommand,
    interpolateColors, rainbowColors,
    parseLegacyString, parseJsonComponent,
  } from '$lib/utils/motd';
  import Icon from '$lib/components/ui/Icon.svelte';
  import McColorPalette from '$lib/components/ui/McColorPalette.svelte';
  import FormatToolbar from '$lib/components/ui/FormatToolbar.svelte';
  import GradientPicker from '$lib/components/ui/GradientPicker.svelte';
  import ColorPicker from '$lib/components/ui/ColorPicker.svelte';
  import MotdEditorInput from '$lib/components/editor/MotdEditorInput.svelte';
  import BrushPreview from '$lib/components/editor/BrushPreview.svelte';
  import '$lib/components/editor/mc-text.css';
  import { captureToolUsed } from '$lib/analytics';

  // ── État ──
  let line = $state<EditorLine>({ chars: [] });
  let brush = $state<McStyle>(cloneStyle(DEFAULT_STYLE));
  let selStart = $state(0);
  let selEnd = $state(0);
  // Rouge (§c) vers bleu (§9) : deux couleurs du jeu.
  let gradientStops = $state(['#FF5555', '#5555FF']);
  let customColor = $state({ r: 255, g: 85, b: 85, a: 255 });

  // ── Commande et cible ──
  let commandType = $state<CommandType>('tellraw');
  let target = $state('@a');
  let copied = $state(false);
  let jsonCopied = $state(false);

  const commandTypes: { label: string; value: CommandType }[] = [
    { label: '/tellraw', value: 'tellraw' },
    { label: '/title', value: 'title' },
    { label: '/title subtitle', value: 'subtitle' },
    { label: '/title actionbar', value: 'actionbar' },
  ];

  const targets = ['@a', '@p', '@s', '@r'];

  // ── Sorties ──
  const previewHtml = $derived(toPreviewHtml(line.chars));
  const jsonOutput = $derived(JSON.stringify(toJsonComponent(line.chars), null, 2));
  const commandOutput = $derived(toCommand(line.chars, commandType, target));

  // ── Outils ──
  function hasSelection() { return selStart !== selEnd; }

  function applyToSelection(fn: (style: McStyle) => void) {
    if (!hasSelection()) return;
    const start = Math.min(selStart, selEnd);
    const end = Math.max(selStart, selEnd);
    for (let i = start; i < end && i < line.chars.length; i++) {
      line.chars[i].style = cloneStyle(line.chars[i].style);
      fn(line.chars[i].style);
    }
    line = { ...line };
  }

  function onColorSelect(hex: string) {
    brush = { ...brush, color: hex };
    if (hasSelection()) applyToSelection((s) => { s.color = hex; });
  }

  function onCustomColorChange(color: { r: number; g: number; b: number; a: number }) {
    const hex = '#' + [color.r, color.g, color.b].map(v => v.toString(16).padStart(2, '0')).join('').toUpperCase();
    brush = { ...brush, color: hex };
    if (hasSelection()) applyToSelection((s) => { s.color = hex; });
  }

  type FormatKey = 'bold' | 'italic' | 'underlined' | 'strikethrough' | 'obfuscated';

  function onFormatToggle(format: FormatKey) {
    brush = { ...brush, [format]: !brush[format] };
    if (hasSelection()) {
      const newVal = brush[format];
      applyToSelection((s) => { s[format] = newVal; });
    }
  }

  function onFormatReset() {
    brush = cloneStyle(DEFAULT_STYLE);
    if (hasSelection()) {
      applyToSelection((s) => {
        s.color = null; s.bold = false; s.italic = false;
        s.underlined = false; s.strikethrough = false; s.obfuscated = false;
      });
    }
  }

  function onGradientApply(stops: string[]) {
    if (!hasSelection()) return;
    const start = Math.min(selStart, selEnd);
    const end = Math.max(selStart, selEnd);
    const count = end - start;
    if (count <= 0) return;
    const colors = interpolateColors(stops, count);
    for (let i = 0; i < count && start + i < line.chars.length; i++) {
      line.chars[start + i].style = cloneStyle(line.chars[start + i].style);
      line.chars[start + i].style.color = colors[i];
    }
    line = { ...line };
  }

  function onRainbow() {
    if (!hasSelection()) return;
    const start = Math.min(selStart, selEnd);
    const end = Math.max(selStart, selEnd);
    const count = end - start;
    if (count <= 0) return;
    const colors = rainbowColors(count);
    for (let i = 0; i < count && start + i < line.chars.length; i++) {
      line.chars[start + i].style = cloneStyle(line.chars[start + i].style);
      line.chars[start + i].style.color = colors[i];
    }
    line = { ...line };
  }

  async function copyCommand() {
    try {
      await navigator.clipboard.writeText(commandOutput);
      copied = true;
      setTimeout(() => { copied = false; }, 2000);
      // `commandType` est une valeur parmi quatre ; le texte composé, lui,
      // est de la saisie libre et ne sort pas du navigateur.
      captureToolUsed('tellraw-generator', { output: 'command', command: commandType });
    } catch { /* presse-papiers refusé */ }
  }

  async function copyJson() {
    try {
      await navigator.clipboard.writeText(jsonOutput);
      jsonCopied = true;
      setTimeout(() => { jsonCopied = false; }, 2000);
      captureToolUsed('tellraw-generator', { output: 'json', command: commandType });
    } catch { /* presse-papiers refusé */ }
  }
</script>

<ToolPage id="tellraw-generator">
  <div class="stack-lg tool-body">
    <div class="command-config">
      <div class="config-group">
        <span class="label" id="tellraw-command-label">Commande</span>
        <div class="seg seg-wrap" role="group" aria-labelledby="tellraw-command-label">
          {#each commandTypes as ct (ct.value)}
            <button type="button" class="btn btn-sm" aria-pressed={commandType === ct.value} onclick={() => { commandType = ct.value; }}>
              {ct.label}
            </button>
          {/each}
        </div>
      </div>
      <div class="config-group">
        <span class="label" id="tellraw-target-label">Cible</span>
        <div class="seg" role="group" aria-labelledby="tellraw-target-label">
          {#each targets as t (t)}
            <button type="button" class="btn btn-sm" aria-pressed={target === t} onclick={() => { target = t; }}>
              {t}
            </button>
          {/each}
        </div>
      </div>
    </div>

    <div class="tool-layout">
      <!-- Réglages du style -->
      <section class="tool-panel" aria-labelledby="tellraw-style-title">
        <h2 id="tellraw-style-title">Style</h2>
        <McColorPalette edition="java" selected={brush.color} onselect={onColorSelect} />
        <div>
          <span class="label">Couleur personnalisée</span>
          <ColorPicker bind:color={customColor} showAlpha={false} onchange={onCustomColorChange} />
        </div>
        <FormatToolbar
          edition="java"
          activeFormats={{ bold: brush.bold, italic: brush.italic, underlined: brush.underlined, strikethrough: brush.strikethrough, obfuscated: brush.obfuscated }}
          ontoggle={onFormatToggle}
          onreset={onFormatReset}
        />
        <GradientPicker bind:stops={gradientStops} onapply={onGradientApply} onrainbow={onRainbow} />
      </section>

      <div class="stack-lg results">
        <section class="tool-panel" aria-labelledby="tellraw-preview-title">
          <h2 id="tellraw-preview-title">Aperçu</h2>
          <!-- Le message tel qu'il s'affiche dans le chat du jeu -->
          <div class="motd mc-shadow">
            {#if previewHtml}
              {@html previewHtml}
            {:else}
              <span class="mc-hint">Tape ton texte dans l’éditeur pour voir l’aperçu.</span>
            {/if}
          </div>
          <BrushPreview {brush} />
        </section>

        <section class="tool-panel" aria-labelledby="tellraw-editor-title">
          <h2 id="tellraw-editor-title">Éditeur</h2>
          <MotdEditorInput
            bind:line={line}
            {brush}
            label="Texte"
            onselectionchange={(start, end) => { selStart = start; selEnd = end; }}
          />
        </section>

        <section class="tool-panel" aria-labelledby="tellraw-command-title">
          <h2 id="tellraw-command-title">Commande</h2>
          <pre class="code-box">{commandOutput}</pre>
          <button type="button" class="btn btn-sm copy" onclick={copyCommand}>
            <Icon name={copied ? 'check' : 'copy'} size={16} />
            <span>{copied ? 'Copié' : 'Copier la commande'}</span>
            <span class="sr-only" aria-live="polite">{copied ? 'Commande copiée' : ''}</span>
          </button>
        </section>

        <section class="tool-panel" aria-labelledby="tellraw-json-title">
          <h2 id="tellraw-json-title">Composant JSON</h2>
          <pre class="code-box json">{jsonOutput}</pre>
          <button type="button" class="btn btn-sm copy" onclick={copyJson}>
            <Icon name={jsonCopied ? 'check' : 'copy'} size={16} />
            <span>{jsonCopied ? 'Copié' : 'Copier le JSON'}</span>
            <span class="sr-only" aria-live="polite">{jsonCopied ? 'JSON copié' : ''}</span>
          </button>
        </section>
      </div>
    </div>
  </div>
</ToolPage>

<style>
  .command-config {
    display: flex;
    flex-wrap: wrap;
    gap: var(--s3) var(--s4);
    min-width: 0;
  }

  .config-group {
    min-width: 0;
  }

  .json {
    max-height: 240px;
    overflow-y: auto;
  }

  .copy {
    justify-self: start;
  }
</style>
