<script lang="ts">
  import ToolPage from '$lib/components/ToolPage.svelte';
  import type { Edition, McStyle, EditorLine, EditorState, StyledChar } from '$lib/utils/motd';
  import {
    DEFAULT_STYLE,
    cloneStyle,
    toPreviewHtml,
    interpolateColors,
    rainbowColors,
    parseLegacyString,
    parseJsonComponent,
  } from '$lib/utils/motd';
  import Icon from '$lib/components/ui/Icon.svelte';
  import McServerRow from '$lib/components/ui/McServerRow.svelte';
  import McColorPalette from '$lib/components/ui/McColorPalette.svelte';
  import FormatToolbar from '$lib/components/ui/FormatToolbar.svelte';
  import GradientPicker from '$lib/components/ui/GradientPicker.svelte';
  import ColorPicker from '$lib/components/ui/ColorPicker.svelte';
  import Modal from '$lib/components/ui/Modal.svelte';
  import MotdEditorInput from '$lib/components/editor/MotdEditorInput.svelte';
  import BrushPreview from '$lib/components/editor/BrushPreview.svelte';
  import '$lib/components/editor/mc-text.css';
  import ExportPanel from '$lib/components/editor/ExportPanel.svelte';
  import MotdPresetGrid from '$lib/components/ui/MotdPresetGrid.svelte';
  import type { MotdPreset } from '$lib/utils/motd';

  // ── Édition du jeu ──────────────────────────────────────────────────
  let edition = $state<Edition>('java');

  // ── Les deux lignes du MOTD ─────────────────────────────────────────
  let lines = $state<EditorState>([{ chars: [] }, { chars: [] }]);

  // ── Style appliqué aux caractères tapés ─────────────────────────────
  let brush = $state<McStyle>(cloneStyle(DEFAULT_STYLE));

  // ── Sélection dans l'éditeur ────────────────────────────────────────
  let activeLine = $state(0);
  let selStart = $state(0);
  let selEnd = $state(0);

  // ── Couleurs du dégradé ─────────────────────────────────────────────
  // Rouge (§c) vers bleu (§9) : deux couleurs du jeu.
  let gradientStops = $state(['#FF5555', '#5555FF']);

  // ── Fenêtre d'import ────────────────────────────────────────────────
  let importOpen = $state(false);
  let importText = $state('');
  let importFormat = $state<'legacy' | 'json'>('legacy');

  // ── Couleur personnalisée ───────────────────────────────────────────
  let customColor = $state({ r: 255, g: 85, b: 85, a: 255 });

  // ── Aperçu en HTML ──────────────────────────────────────────────────
  const previewHtml1 = $derived(toPreviewHtml(lines[0].chars));
  const previewHtml2 = $derived(toPreviewHtml(lines[1].chars));
  const combinedPreview = $derived(
    previewHtml1 + (lines[1].chars.length > 0 ? '<br>' + previewHtml2 : ''),
  );

  // ── Outils ──────────────────────────────────────────────────────────

  function hasSelection(): boolean {
    return selStart !== selEnd;
  }

  function applyToSelection(fn: (style: McStyle) => void) {
    if (!hasSelection()) return;
    const line = lines[activeLine];
    const start = Math.min(selStart, selEnd);
    const end = Math.max(selStart, selEnd);
    for (let i = start; i < end && i < line.chars.length; i++) {
      line.chars[i].style = cloneStyle(line.chars[i].style);
      fn(line.chars[i].style);
    }
    lines = [...lines] as EditorState;
  }

  // ── Choix d'une couleur ─────────────────────────────────────────────

  function onColorSelect(hex: string) {
    brush = { ...brush, color: hex };
    if (hasSelection()) {
      applyToSelection((s) => { s.color = hex; });
    }
  }

  function onCustomColorChange(color: { r: number; g: number; b: number; a: number }) {
    const hex =
      '#' +
      [color.r, color.g, color.b]
        .map((v) => v.toString(16).padStart(2, '0'))
        .join('')
        .toUpperCase();
    brush = { ...brush, color: hex };
    if (hasSelection()) {
      applyToSelection((s) => { s.color = hex; });
    }
  }

  // ── Mise en forme ──────────────────────────────────────────────────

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
        s.color = null;
        s.bold = false;
        s.italic = false;
        s.underlined = false;
        s.strikethrough = false;
        s.obfuscated = false;
      });
    }
  }

  // ── Dégradé et arc-en-ciel ──────────────────────────────────────────

  function onGradientApply(stops: string[]) {
    if (!hasSelection()) return;
    const start = Math.min(selStart, selEnd);
    const end = Math.max(selStart, selEnd);
    const count = end - start;
    if (count <= 0) return;

    const colors = interpolateColors(stops, count);
    const line = lines[activeLine];
    for (let i = 0; i < count && start + i < line.chars.length; i++) {
      line.chars[start + i].style = cloneStyle(line.chars[start + i].style);
      line.chars[start + i].style.color = colors[i];
    }
    lines = [...lines] as EditorState;
  }

  function onRainbow() {
    if (!hasSelection()) return;
    const start = Math.min(selStart, selEnd);
    const end = Math.max(selStart, selEnd);
    const count = end - start;
    if (count <= 0) return;

    const colors = rainbowColors(count);
    const line = lines[activeLine];
    for (let i = 0; i < count && start + i < line.chars.length; i++) {
      line.chars[start + i].style = cloneStyle(line.chars[start + i].style);
      line.chars[start + i].style.color = colors[i];
    }
    lines = [...lines] as EditorState;
  }

  // ── Changement d'édition ────────────────────────────────────────────

  function switchEdition(ed: Edition) {
    edition = ed;
    if (ed === 'bedrock') {
      // Retire les mises en forme propres à Java
      for (const line of lines) {
        for (const ch of line.chars) {
          ch.style.underlined = false;
          ch.style.strikethrough = false;
        }
      }
      brush.underlined = false;
      brush.strikethrough = false;
      lines = [...lines] as EditorState;
    }
  }

  // ── Import ──────────────────────────────────────────────────────────

  function doImport() {
    const text = importText.trim();
    if (!text) return;

    let chars: StyledChar[];
    if (importFormat === 'json') {
      chars = parseJsonComponent(text);
    } else {
      chars = parseLegacyString(text);
    }

    // Coupe en deux lignes au premier retour à la ligne
    const newlineIdx = chars.findIndex((c) => c.char === '\n');
    if (newlineIdx >= 0) {
      lines[0].chars = chars.slice(0, newlineIdx);
      lines[1].chars = chars.slice(newlineIdx + 1).filter((c) => c.char !== '\n');
    } else {
      lines[0].chars = chars;
      lines[1].chars = [];
    }
    lines = [...lines] as EditorState;

    importOpen = false;
    importText = '';
  }

  // ── Modèles ─────────────────────────────────────────────────────────

  function loadPreset(preset: MotdPreset) {
    const chars = parseLegacyString(preset.motd);
    const newlineIdx = chars.findIndex((c) => c.char === '\n');
    if (newlineIdx >= 0) {
      lines[0].chars = chars.slice(0, newlineIdx);
      lines[1].chars = chars.slice(newlineIdx + 1).filter((c) => c.char !== '\n');
    } else {
      lines[0].chars = chars;
      lines[1].chars = [];
    }
    lines = [...lines] as EditorState;
  }
</script>

<ToolPage id="motd-editor">
  {#snippet actions()}
    <button type="button" class="btn" onclick={() => { importOpen = true; }}>
      <Icon name="upload" size={16} />
      Importer un MOTD
    </button>
  {/snippet}

  <div class="stack-lg tool-body">
    <div class="seg" role="group" aria-label="Édition du jeu">
      <button type="button" class="btn" aria-pressed={edition === 'java'} onclick={() => switchEdition('java')}>
        Java Edition
      </button>
      <button type="button" class="btn" aria-pressed={edition === 'bedrock'} onclick={() => switchEdition('bedrock')}>
        Bedrock Edition
      </button>
    </div>

    <div class="tool-layout">
      <!-- Réglages du style -->
      <section class="tool-panel" aria-labelledby="motd-style-title">
        <h2 id="motd-style-title">Style</h2>

        <McColorPalette
          {edition}
          selected={brush.color}
          onselect={(hex) => onColorSelect(hex)}
        />

        {#if edition === 'java'}
          <div>
            <span class="label">Couleur personnalisée</span>
            <ColorPicker
              bind:color={customColor}
              showAlpha={false}
              onchange={onCustomColorChange}
            />
          </div>
        {/if}

        <FormatToolbar
          {edition}
          activeFormats={{
            bold: brush.bold,
            italic: brush.italic,
            underlined: brush.underlined,
            strikethrough: brush.strikethrough,
            obfuscated: brush.obfuscated,
          }}
          ontoggle={onFormatToggle}
          onreset={onFormatReset}
        />

        <GradientPicker
          bind:stops={gradientStops}
          onapply={onGradientApply}
          onrainbow={onRainbow}
        />
      </section>

      <div class="stack-lg results">
        <section class="tool-panel" aria-labelledby="motd-preview-title">
          <h2 id="motd-preview-title">Aperçu</h2>

          <!-- Le MOTD tel qu'il s'affiche dans la liste multijoueur du jeu -->
          <div class="mp-list">
            <McServerRow
              name="Mon serveur"
              favicon="/images/blocks/grass_block_side.png"
              motdHtml={combinedPreview || null}
              motdText="Tape ton MOTD dans l’éditeur pour voir l’aperçu."
              online={12}
              max={100}
              latency={48}
            />
          </div>

          <BrushPreview {brush} />
        </section>

        <section class="tool-panel" aria-labelledby="motd-editor-title">
          <h2 id="motd-editor-title">Éditeur</h2>
          <MotdEditorInput
            bind:line={lines[0]}
            {brush}
            label="Ligne 1"
            onselectionchange={(start, end) => { activeLine = 0; selStart = start; selEnd = end; }}
          />
          <MotdEditorInput
            bind:line={lines[1]}
            {brush}
            label="Ligne 2"
            onselectionchange={(start, end) => { activeLine = 1; selStart = start; selEnd = end; }}
          />
        </section>

        <section class="tool-panel" aria-labelledby="motd-export-title">
          <h2 id="motd-export-title">Exporter</h2>
          <ExportPanel {lines} />
        </section>

        <section class="tool-panel" aria-labelledby="motd-presets-title">
          <h2 id="motd-presets-title">Modèles</h2>
          <MotdPresetGrid {edition} onselect={loadPreset} />
        </section>
      </div>
    </div>
  </div>

  <Modal bind:open={importOpen} title="Importer un MOTD">
    <div class="stack">
      <div class="seg" role="group" aria-label="Format du texte importé">
        <button type="button" class="btn btn-sm" aria-pressed={importFormat === 'legacy'} onclick={() => { importFormat = 'legacy'; }}>
          Codes § ou &
        </button>
        <button type="button" class="btn btn-sm" aria-pressed={importFormat === 'json'} onclick={() => { importFormat = 'json'; }}>
          Composant JSON
        </button>
      </div>

      <label>
        <span class="label">Texte à importer</span>
        <textarea
          class="input import-text"
          bind:value={importText}
          placeholder={importFormat === 'json'
            ? '{"text":"","extra":[{"text":"Hello","color":"gold","bold":true}]}'
            : '§6§lHypixel §eNetwork'}
          rows={4}
        ></textarea>
      </label>
    </div>

    {#snippet footer()}
      <button type="button" class="btn btn-primary" onclick={doImport}>Importer le MOTD</button>
    {/snippet}
  </Modal>
</ToolPage>

<style>
  .tool-body > .seg {
    justify-self: start;
  }

  .import-text {
    display: block;
    padding-block: var(--s2);
    font: 0.85rem/1.55 var(--font-code);
    resize: vertical;
  }
</style>
