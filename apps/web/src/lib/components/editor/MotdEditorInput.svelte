<script lang="ts">
  import type { StyledChar, McStyle, EditorLine } from '$lib/utils/motd';
  import { cloneStyle, toPreviewHtml } from '$lib/utils/motd';
  import './mc-text.css';

  let {
    line = $bindable({ chars: [] }),
    brush,
    label = 'Ligne 1',
    onselectionchange,
  }: {
    line: EditorLine;
    brush: McStyle;
    label?: string;
    onselectionchange?: (start: number, end: number) => void;
  } = $props();

  let textarea: HTMLTextAreaElement;
  let selStart = $state(0);
  let selEnd = $state(0);
  let focused = $state(false);

  // Le texte brut, tiré des caractères stylés
  const plainText = $derived(line.chars.map((c) => c.char).join(''));

  // L'aperçu en HTML
  const previewHtml = $derived(toPreviewHtml(line.chars));

  // Nombre de caractères
  const charCount = $derived(line.chars.length);

  // Recopie la sélection du champ dans l'état
  function syncSelection() {
    if (!textarea) return;
    selStart = textarea.selectionStart;
    selEnd = textarea.selectionEnd;
    onselectionchange?.(selStart, selEnd);
  }

  // À chaque frappe : du texte du champ vers les caractères stylés
  function handleInput() {
    const newText = textarea.value;
    const oldChars = line.chars;
    const newChars: StyledChar[] = [];

    // Comparaison avec l'ancien texte pour trouver ce qui a changé
    const oldText = oldChars.map((c) => c.char).join('');

    if (newText === oldText) return;

    // Longueur du début commun
    let prefixLen = 0;
    while (prefixLen < oldText.length && prefixLen < newText.length && oldText[prefixLen] === newText[prefixLen]) {
      prefixLen++;
    }

    // Longueur de la fin commune
    let suffixLen = 0;
    while (
      suffixLen < (oldText.length - prefixLen) &&
      suffixLen < (newText.length - prefixLen) &&
      oldText[oldText.length - 1 - suffixLen] === newText[newText.length - 1 - suffixLen]
    ) {
      suffixLen++;
    }

    // Le début commun garde son style
    for (let i = 0; i < prefixLen; i++) {
      newChars.push(oldChars[i]);
    }

    // Les caractères tapés prennent le style actif
    const insertedCount = newText.length - prefixLen - suffixLen;
    for (let i = 0; i < insertedCount; i++) {
      newChars.push({
        char: newText[prefixLen + i],
        style: cloneStyle(brush),
      });
    }

    // La fin commune garde son style
    for (let i = oldText.length - suffixLen; i < oldText.length; i++) {
      newChars.push(oldChars[i]);
    }

    line.chars = newChars;
    line = line;

    // Relit la sélection une fois l'état mis à jour
    requestAnimationFrame(() => syncSelection());
  }

  // Le HTML du calque affiché, sélection surlignée
  function buildOverlayHtml(chars: StyledChar[], start: number, end: number, hasFocus: boolean): string {
    if (chars.length === 0) return '';

    const parts: string[] = [];

    for (let i = 0; i < chars.length; i++) {
      const { char, style } = chars[i];
      const inSelection = hasFocus && start !== end && i >= start && i < end;
      const escaped = char.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');

      const styles: string[] = [];
      if (style.color) styles.push(`color:${style.color}`);
      if (style.bold) styles.push('font-weight:bold');
      if (style.italic) styles.push('font-style:italic');
      const deco: string[] = [];
      if (style.underlined) deco.push('underline');
      if (style.strikethrough) deco.push('line-through');
      if (deco.length) styles.push(`text-decoration:${deco.join(' ')}`);
      if (inSelection) styles.push('background:var(--accent-lo)');

      const cls = style.obfuscated ? ' class="mc-obfuscated"' : '';

      if (styles.length > 0 || cls) {
        parts.push(`<span${cls} style="${styles.join(';')}">${escaped}</span>`);
      } else {
        parts.push(escaped);
      }
    }

    return parts.join('');
  }

  const overlayHtml = $derived(buildOverlayHtml(line.chars, selStart, selEnd, focused));
</script>

<div class="editor-line">
  <div class="line-head">
    <span class="label">{label}</span>
    <span class="count" class:warn={charCount > 40}>{charCount}/45</span>
  </div>

  <!-- Le calque stylé s'affiche, le champ invisible posé dessus reçoit la frappe. -->
  <div class="motd surface">
    <div class="overlay mc-shadow" aria-hidden="true">
      {#if line.chars.length === 0}
        <span class="mc-hint">Tape ton texte ici…</span>
      {:else}
        {@html overlayHtml}
      {/if}
    </div>

    <textarea
      bind:this={textarea}
      class="hidden-input"
      aria-label={label}
      value={plainText}
      oninput={handleInput}
      onselect={syncSelection}
      onclick={syncSelection}
      onkeyup={syncSelection}
      onfocus={() => { focused = true; syncSelection(); }}
      onblur={() => { focused = false; }}
      rows={1}
      spellcheck={false}
      autocomplete="off"
      maxlength={45}
    ></textarea>
  </div>
</div>

<style>
  .editor-line {
    display: grid;
    gap: var(--s2);
    min-width: 0;
  }

  .line-head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--s2);
  }

  .count {
    margin-top: 0;
    color: var(--muted);
    font-size: 0.88rem;
    font-variant-numeric: tabular-nums;
  }

  .count.warn {
    color: var(--bad);
  }

  /* Le fond de la liste du jeu (classe .motd d'app.css), en plus compact. */
  .surface {
    position: relative;
    padding: var(--s2) var(--s3);
    overflow: hidden;
    cursor: text;
  }

  .surface:focus-within {
    outline: 2px solid var(--focus);
    outline-offset: 2px;
  }

  .overlay {
    min-height: 20px;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    pointer-events: none;
  }

  /* Même police, même taille et même retour à la ligne que le calque : le clic tombe au bon
     caractère. */
  .hidden-input {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    padding: var(--s2) var(--s3);
    border: 0;
    opacity: 0;
    background: transparent;
    color: transparent;
    caret-color: transparent;
    font: 16px/20px var(--font-mc);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    resize: none;
    outline: none;
    overflow: hidden;
  }
</style>
