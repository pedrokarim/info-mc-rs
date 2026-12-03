<script lang="ts">
  import { onMount } from 'svelte';

  let {
    color = $bindable({ r: 255, g: 0, b: 0, a: 255 }),
    showAlpha = true,
    onchange,
  }: {
    color?: { r: number; g: number; b: number; a: number };
    showAlpha?: boolean;
    onchange?: (color: { r: number; g: number; b: number; a: number }) => void;
  } = $props();

  // État interne en TSL (teinte, saturation, luminosité)
  let hue = $state(0);
  let sat = $state(100);
  let lit = $state(50);
  let alpha = $state(255);

  // Les trois canevas
  let slCanvas: HTMLCanvasElement;
  let hueCanvas: HTMLCanvasElement;
  let alphaCanvas: HTMLCanvasElement;

  // Glissement en cours
  let draggingSL = $state(false);
  let draggingHue = $state(false);
  let draggingAlpha = $state(false);

  // Champ hexadécimal
  let hexInput = $state('');

  // ── Conversions de couleur ─────────────────────────────────────────
  function hslToRgb(h: number, s: number, l: number): [number, number, number] {
    s /= 100;
    l /= 100;
    const c = (1 - Math.abs(2 * l - 1)) * s;
    const x = c * (1 - Math.abs(((h / 60) % 2) - 1));
    const m = l - c / 2;
    let r = 0, g = 0, b = 0;
    if (h < 60) { r = c; g = x; }
    else if (h < 120) { r = x; g = c; }
    else if (h < 180) { g = c; b = x; }
    else if (h < 240) { g = x; b = c; }
    else if (h < 300) { r = x; b = c; }
    else { r = c; b = x; }
    return [Math.round((r + m) * 255), Math.round((g + m) * 255), Math.round((b + m) * 255)];
  }

  function rgbToHsl(r: number, g: number, b: number): [number, number, number] {
    r /= 255; g /= 255; b /= 255;
    const max = Math.max(r, g, b), min = Math.min(r, g, b);
    const l = (max + min) / 2;
    if (max === min) return [0, 0, Math.round(l * 100)];
    const d = max - min;
    const s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
    let h = 0;
    if (max === r) h = ((g - b) / d + (g < b ? 6 : 0)) / 6;
    else if (max === g) h = ((b - r) / d + 2) / 6;
    else h = ((r - g) / d + 4) / 6;
    return [Math.round(h * 360), Math.round(s * 100), Math.round(l * 100)];
  }

  function rgbToHex(r: number, g: number, b: number): string {
    return '#' + [r, g, b].map((v) => v.toString(16).padStart(2, '0')).join('');
  }

  function hexToRgb(hex: string): [number, number, number] | null {
    const m = hex.match(/^#?([0-9a-f]{6})$/i);
    if (!m) return null;
    return [parseInt(m[1].slice(0, 2), 16), parseInt(m[1].slice(2, 4), 16), parseInt(m[1].slice(4, 6), 16)];
  }

  // ── Couleur reçue → état TSL interne ───────────────────────────────
  function syncFromRgb() {
    const [h, s, l] = rgbToHsl(color.r, color.g, color.b);
    hue = h;
    sat = s;
    lit = l;
    alpha = color.a;
    hexInput = rgbToHex(color.r, color.g, color.b);
  }

  // ── Envoi de la couleur choisie ────────────────────────────────────
  function emitColor() {
    const [r, g, b] = hslToRgb(hue, sat, lit);
    color = { r, g, b, a: alpha };
    hexInput = rgbToHex(r, g, b);
    onchange?.(color);
  }

  // ── Canevas saturation × luminosité ────────────────────────────────
  function drawSL() {
    if (!slCanvas) return;
    const ctx = slCanvas.getContext('2d')!;
    const w = slCanvas.width;
    const h = slCanvas.height;

    for (let x = 0; x < w; x++) {
      for (let y = 0; y < h; y++) {
        const s = (x / (w - 1)) * 100;
        const l = 100 - (y / (h - 1)) * 100;
        const [r, g, b] = hslToRgb(hue, s, l);
        ctx.fillStyle = `rgb(${r},${g},${b})`;
        ctx.fillRect(x, y, 1, 1);
      }
    }
  }

  // ── Barre de teinte ────────────────────────────────────────────────
  function drawHue() {
    if (!hueCanvas) return;
    const ctx = hueCanvas.getContext('2d')!;
    const w = hueCanvas.width;
    const h = hueCanvas.height;
    const grad = ctx.createLinearGradient(0, 0, w, 0);
    for (let i = 0; i <= 360; i += 60) {
      const [r, g, b] = hslToRgb(i, 100, 50);
      grad.addColorStop(i / 360, `rgb(${r},${g},${b})`);
    }
    ctx.fillStyle = grad;
    ctx.fillRect(0, 0, w, h);
  }

  // ── Barre d'opacité ────────────────────────────────────────────────
  function drawAlpha() {
    if (!alphaCanvas) return;
    const ctx = alphaCanvas.getContext('2d')!;
    const w = alphaCanvas.width;
    const h = alphaCanvas.height;
    // Damier de transparence (dessin sur le canevas)
    const sz = 4;
    for (let y = 0; y < h; y += sz) {
      for (let x = 0; x < w; x += sz) {
        ctx.fillStyle = ((x / sz + y / sz) % 2 === 0) ? '#ccc' : '#fff';
        ctx.fillRect(x, y, sz, sz);
      }
    }
    const [r, g, b] = hslToRgb(hue, sat, lit);
    const grad = ctx.createLinearGradient(0, 0, w, 0);
    grad.addColorStop(0, `rgba(${r},${g},${b},0)`);
    grad.addColorStop(1, `rgba(${r},${g},${b},1)`);
    ctx.fillStyle = grad;
    ctx.fillRect(0, 0, w, h);
  }

  // ── Clics et glissements sur les canevas ───────────────────────────
  function handleSL(e: MouseEvent | PointerEvent) {
    const rect = slCanvas.getBoundingClientRect();
    const x = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
    const y = Math.max(0, Math.min(1, (e.clientY - rect.top) / rect.height));
    sat = Math.round(x * 100);
    lit = Math.round((1 - y) * 100);
    emitColor();
  }

  function handleHue(e: MouseEvent | PointerEvent) {
    const rect = hueCanvas.getBoundingClientRect();
    const x = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
    hue = Math.round(x * 360);
    emitColor();
    drawSL();
    if (showAlpha) drawAlpha();
  }

  function handleAlpha(e: MouseEvent | PointerEvent) {
    const rect = alphaCanvas.getBoundingClientRect();
    const x = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
    alpha = Math.round(x * 255);
    emitColor();
  }

  function onHexCommit() {
    const rgb = hexToRgb(hexInput);
    if (rgb) {
      color = { r: rgb[0], g: rgb[1], b: rgb[2], a: alpha };
      syncFromRgb();
      emitColor();
      drawSL();
      if (showAlpha) drawAlpha();
    }
  }

  function handlePointerUp() {
    draggingSL = false;
    draggingHue = false;
    draggingAlpha = false;
  }

  function handlePointerMove(e: PointerEvent) {
    if (draggingSL) handleSL(e);
    else if (draggingHue) handleHue(e);
    else if (draggingAlpha) handleAlpha(e);
  }

  // ── Position des curseurs ──────────────────────────────────────────
  const slCursorX = $derived(`${sat}%`);
  const slCursorY = $derived(`${100 - lit}%`);
  const hueCursorX = $derived(`${(hue / 360) * 100}%`);
  const alphaCursorX = $derived(`${(alpha / 255) * 100}%`);

  const previewColor = $derived(
    `rgba(${color.r}, ${color.g}, ${color.b}, ${color.a / 255})`
  );

  onMount(() => {
    syncFromRgb();
    drawSL();
    drawHue();
    if (showAlpha) drawAlpha();

    window.addEventListener('pointermove', handlePointerMove);
    window.addEventListener('pointerup', handlePointerUp);
    return () => {
      window.removeEventListener('pointermove', handlePointerMove);
      window.removeEventListener('pointerup', handlePointerUp);
    };
  });
</script>

<div class="color-picker">
  <!-- Saturation à l'horizontale, luminosité à la verticale -->
  <div class="sl-area">
    <canvas
      bind:this={slCanvas}
      width={160}
      height={160}
      class="sl-canvas"
      onpointerdown={(e) => { draggingSL = true; handleSL(e); }}
    ></canvas>
    <div class="cursor sl-cursor" style="left: {slCursorX}; top: {slCursorY}"></div>
  </div>

  <div class="bar-wrap">
    <canvas
      bind:this={hueCanvas}
      width={160}
      height={14}
      class="bar-canvas"
      onpointerdown={(e) => { draggingHue = true; handleHue(e); }}
    ></canvas>
    <div class="cursor bar-cursor" style="left: {hueCursorX}"></div>
  </div>

  {#if showAlpha}
    <div class="bar-wrap">
      <canvas
        bind:this={alphaCanvas}
        width={160}
        height={14}
        class="bar-canvas"
        onpointerdown={(e) => { draggingAlpha = true; handleAlpha(e); }}
      ></canvas>
      <div class="cursor bar-cursor" style="left: {alphaCursorX}"></div>
    </div>
  {/if}

  <div class="hex-row">
    <div class="preview-swatch" style="--preview: {previewColor}"></div>
    <input
      type="text"
      class="input"
      aria-label="Couleur en hexadécimal"
      bind:value={hexInput}
      onchange={onHexCommit}
      maxlength={7}
      placeholder="#FF0000"
    />
  </div>

  <div class="rgb-row">
    <label class="rgb-field">
      <span class="label">R</span>
      <input class="input" aria-label="Rouge" type="number" min={0} max={255} bind:value={color.r}
        oninput={() => { syncFromRgb(); drawSL(); if (showAlpha) drawAlpha(); onchange?.(color); }} />
    </label>
    <label class="rgb-field">
      <span class="label">V</span>
      <input class="input" aria-label="Vert" type="number" min={0} max={255} bind:value={color.g}
        oninput={() => { syncFromRgb(); drawSL(); if (showAlpha) drawAlpha(); onchange?.(color); }} />
    </label>
    <label class="rgb-field">
      <span class="label">B</span>
      <input class="input" aria-label="Bleu" type="number" min={0} max={255} bind:value={color.b}
        oninput={() => { syncFromRgb(); drawSL(); if (showAlpha) drawAlpha(); onchange?.(color); }} />
    </label>
    {#if showAlpha}
      <label class="rgb-field">
        <span class="label">A</span>
        <input class="input" aria-label="Opacité" type="number" min={0} max={255} bind:value={alpha}
          oninput={() => { color = { ...color, a: alpha }; onchange?.(color); }} />
      </label>
    {/if}
  </div>
</div>

<style>
  .color-picker {
    display: grid;
    gap: var(--s2);
    width: 100%;
    min-width: 200px;
    user-select: none;
  }

  .sl-area,
  .bar-wrap {
    position: relative;
    border: 2px solid var(--edge);
  }

  .sl-area {
    aspect-ratio: 4 / 3;
    cursor: crosshair;
  }

  .bar-wrap {
    height: 20px;
    cursor: pointer;
  }

  .sl-canvas,
  .bar-canvas {
    display: block;
    width: 100%;
    height: 100%;
  }

  /* Curseur clair cerné de sombre en thème sombre, l'inverse en thème clair : il reste visible
     sur n'importe quelle couleur. */
  .cursor {
    position: absolute;
    border: 2px solid var(--ink-strong);
    outline: 2px solid var(--field);
    pointer-events: none;
    transform: translate(-50%, -50%);
  }

  .sl-cursor {
    width: 12px;
    height: 12px;
  }

  .bar-cursor {
    top: 50%;
    width: 8px;
    height: 100%;
  }

  .hex-row {
    display: flex;
    align-items: center;
    gap: var(--s2);
    min-width: 0;
  }

  .hex-row .input {
    flex: 1;
    min-width: 0;
  }

  /* La couleur choisie, posée sur un damier qui montre sa transparence. */
  .preview-swatch {
    flex: none;
    width: 40px;
    height: 40px;
    border: 2px solid var(--edge);
    background:
      linear-gradient(var(--preview), var(--preview)),
      repeating-conic-gradient(var(--divider) 0% 25%, var(--field) 0% 50%) 0 0 / 8px 8px;
  }

  .rgb-row {
    display: flex;
    gap: var(--s2);
    min-width: 0;
  }

  .rgb-field {
    display: grid;
    flex: 1;
    min-width: 0;
    text-align: center;
  }

  .rgb-field .input {
    min-width: 0;
    padding: 0 var(--s1);
    text-align: center;
    -moz-appearance: textfield;
    appearance: textfield;
  }

  .rgb-field .input::-webkit-outer-spin-button,
  .rgb-field .input::-webkit-inner-spin-button {
    -webkit-appearance: none;
    margin: 0;
  }
</style>
