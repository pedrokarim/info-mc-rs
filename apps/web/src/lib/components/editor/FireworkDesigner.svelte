<script lang="ts">
  import CopyButton from '$lib/components/ui/CopyButton.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import { captureToolUsed } from '$lib/analytics';
  import {
    SHAPES, FIREWORK_COLORS, createExplosion, toGiveCommand, renderFireworkPreview,
    type FireworkState, type FireworkExplosion,
  } from '$lib/utils/firework';

  let flight = $state(2);
  let explosions = $state<FireworkExplosion[]>([createExplosion()]);
  let activeExpIdx = $state(0);
  let canvasEl: HTMLCanvasElement | undefined = $state();
  let animTime = $state(0);

  let fwState: FireworkState = $derived({ flight, explosions });
  let command = $derived(toGiveCommand(fwState));
  let activeExp = $derived(explosions[activeExpIdx] ?? null);

  function addExplosion() {
    explosions = [...explosions, createExplosion()];
    activeExpIdx = explosions.length - 1;
  }

  function removeExplosion(i: number) {
    explosions = explosions.filter((_, idx) => idx !== i);
    if (activeExpIdx >= explosions.length) activeExpIdx = Math.max(0, explosions.length - 1);
  }

  function toggleColor(colorIdx: number) {
    if (!activeExp) return;
    const exp = explosions[activeExpIdx];
    if (exp.colors.includes(colorIdx)) {
      exp.colors = exp.colors.filter(c => c !== colorIdx);
    } else {
      exp.colors = [...exp.colors, colorIdx];
    }
    explosions = [...explosions];
  }

  function toggleFadeColor(colorIdx: number) {
    if (!activeExp) return;
    const exp = explosions[activeExpIdx];
    if (exp.fadeColors.includes(colorIdx)) {
      exp.fadeColors = exp.fadeColors.filter(c => c !== colorIdx);
    } else {
      exp.fadeColors = [...exp.fadeColors, colorIdx];
    }
    explosions = [...explosions];
  }

  function setShape(shapeId: number) {
    if (!activeExp) return;
    explosions[activeExpIdx].shape = shapeId;
    explosions = [...explosions];
  }

  function toggleEffect(key: 'trail' | 'twinkle') {
    if (!activeExp) return;
    explosions[activeExpIdx][key] = !explosions[activeExpIdx][key];
    explosions = [...explosions];
  }

  /** Mesure d'usage, appelée par CopyButton une fois la commande copiée. */
  function trackCopy() {
    captureToolUsed('firework-designer', { explosions: explosions.length });
  }

  function replay() { animTime = 0; }

  // Animation loop
  let animStart = 0;
  function animLoop(ts: number) {
    if (animStart === 0) animStart = ts;
    animTime = ((ts - animStart) % 3000) / 3000; // 3s loop

    if (canvasEl) {
      const ctx = canvasEl.getContext('2d');
      if (ctx) {
        const dpr = window.devicePixelRatio || 1;
        const w = canvasEl.clientWidth, h = canvasEl.clientHeight;
        if (canvasEl.width !== w * dpr || canvasEl.height !== h * dpr) {
          canvasEl.width = w * dpr; canvasEl.height = h * dpr;
        }
        ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
        renderFireworkPreview(ctx, fwState, w, h, animTime);
      }
    }
    requestAnimationFrame(animLoop);
  }

  $effect(() => {
    if (canvasEl) requestAnimationFrame(animLoop);
  });
</script>

<div class="tool-layout">
  <!-- Réglages : vol, explosions et réglages de l'explosion choisie -->
  <div class="column">
    <section class="tool-panel">
      <h3>Durée de vol</h3>
      <div class="seg seg-fill" role="group" aria-label="Durée de vol">
        {#each [1, 2, 3] as f}
          <button type="button" class="btn" aria-pressed={flight === f} onclick={() => { flight = f; }}>
            {f}
          </button>
        {/each}
      </div>
    </section>

    <section class="tool-panel">
      <div class="panel-head">
        <h3>Explosions</h3>
        <button type="button" class="btn btn-sm" onclick={addExplosion}>
          <Icon name="plus" size={16} />
          Ajouter une explosion
        </button>
      </div>
      <div class="exp-row">
        <div class="seg seg-wrap choices" role="group" aria-label="Explosion à modifier">
          {#each explosions as _, i}
            <button
              type="button"
              class="btn btn-sm"
              aria-pressed={activeExpIdx === i}
              aria-label="Explosion {i + 1}"
              onclick={() => { activeExpIdx = i; }}
            >n°{i + 1}</button>
          {/each}
        </div>
        {#if explosions.length > 1}
          <button
            type="button"
            class="btn btn-sm btn-icon btn-danger"
            aria-label="Supprimer l’explosion {activeExpIdx + 1}"
            title="Supprimer l’explosion {activeExpIdx + 1}"
            onclick={() => removeExplosion(activeExpIdx)}
          ><Icon name="trash" size={16} /></button>
        {/if}
      </div>
    </section>

    {#if activeExp}
      <section class="tool-panel">
        <h3>Forme</h3>
        <div class="shape-grid">
          {#each SHAPES as shape}
            <button
              type="button"
              class="btn btn-sm"
              aria-pressed={activeExp.shape === shape.id}
              onclick={() => setShape(shape.id)}
            >{shape.label}</button>
          {/each}
        </div>
      </section>

      <section class="tool-panel">
        <h3>Couleurs</h3>
        <div class="color-grid">
          {#each FIREWORK_COLORS as fc, i}
            <button
              type="button"
              class="swatch"
              aria-pressed={activeExp.colors.includes(i)}
              aria-label={fc.label}
              title={fc.label}
              style="background: {fc.hex}"
              onclick={() => toggleColor(i)}
            ></button>
          {/each}
        </div>
      </section>

      <section class="tool-panel">
        <h3>Couleurs de fondu</h3>
        <div class="color-grid">
          {#each FIREWORK_COLORS as fc, i}
            <button
              type="button"
              class="swatch"
              aria-pressed={activeExp.fadeColors.includes(i)}
              aria-label={fc.label}
              title={fc.label}
              style="background: {fc.hex}"
              onclick={() => toggleFadeColor(i)}
            ></button>
          {/each}
        </div>
      </section>

      <section class="tool-panel">
        <h3>Effets</h3>
        <div class="effect-row">
          <button type="button" class="btn btn-sm" aria-pressed={activeExp.trail} onclick={() => toggleEffect('trail')}>
            Traînée
          </button>
          <button type="button" class="btn btn-sm" aria-pressed={activeExp.twinkle} onclick={() => toggleEffect('twinkle')}>
            Scintillement
          </button>
        </div>
      </section>
    {/if}
  </div>

  <!-- Résultat : aperçu animé, commande, résumé -->
  <div class="column">
    <div class="fw-preview sunken">
      <canvas bind:this={canvasEl} class="fw-canvas"></canvas>
      <button type="button" class="btn btn-sm btn-icon replay-btn" onclick={replay} aria-label="Rejouer l’animation" title="Rejouer l’animation">
        <Icon name="reload" size={16} />
      </button>
    </div>

    <section class="tool-panel">
      <div class="panel-head">
        <h3>Commande</h3>
        <CopyButton text={command} label="Copier la commande" oncopied={trackCopy} />
      </div>
      <pre class="code-box">{command}</pre>
    </section>

    <section class="tool-panel">
      <h3>Résumé</h3>
      <dl class="facts">
        <dt>Vol</dt>
        <dd>{flight}</dd>
        <dt>Explosions</dt>
        <dd>{explosions.length}</dd>
      </dl>
      <ol class="sum-list">
        {#each explosions as exp, i}
          <li class="sum-exp">
            <span class="sum-exp-title">Explosion {i + 1} : {SHAPES[exp.shape]?.label}</span>
            <div class="sum-colors">
              {#each exp.colors as c}
                <span class="sum-dot" style="background: {FIREWORK_COLORS[c]?.hex}" title={FIREWORK_COLORS[c]?.label}></span>
              {/each}
              {#if exp.fadeColors.length > 0}
                <span class="sum-fade">puis</span>
                {#each exp.fadeColors as c}
                  <span class="sum-dot" style="background: {FIREWORK_COLORS[c]?.hex}" title={FIREWORK_COLORS[c]?.label}></span>
                {/each}
              {/if}
            </div>
            {#if exp.trail || exp.twinkle}
              <span class="sum-effects">
                {[exp.trail && 'Traînée', exp.twinkle && 'Scintillement'].filter(Boolean).join(', ')}
              </span>
            {/if}
          </li>
        {/each}
      </ol>
    </section>
  </div>
</div>

<style>
  /* Panneau → panneau : --s4. */
  .column {
    display: grid;
    gap: var(--s4);
    align-content: start;
    min-width: 0;
  }

  .panel-head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--s2);
  }


  .exp-row {
    display: flex;
    align-items: flex-start;
    gap: var(--s2);
    min-width: 0;
  }

  /* Boutons collés qui passent à la ligne : chaque bouton recouvre le trait de son voisin de
     gauche et de celui du dessus, le retrait de 2 px du conteneur compense le premier. */
  .choices {
    flex: 1;
    min-width: 0;
  }

  .shape-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--s2);
  }

  .effect-row {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--s2);
  }

  .color-grid {
    display: grid;
    grid-template-columns: repeat(8, minmax(0, 1fr));
    gap: var(--s1);
  }

  .swatch {
    aspect-ratio: 1;
    width: 100%;
    padding: 0;
    border: 2px solid var(--edge);
    cursor: pointer;
  }

  .swatch[aria-pressed='true'] {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }

  .swatch:focus-visible {
    outline-color: var(--focus);
  }

  .fw-preview {
    position: relative;
    height: 440px;
    overflow: hidden;
  }

  .fw-canvas {
    display: block;
    width: 100%;
    height: 100%;
  }

  .replay-btn {
    position: absolute;
    top: var(--s2);
    right: var(--s2);
  }

  .sum-list {
    display: grid;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .sum-exp {
    display: grid;
    gap: var(--s1);
    min-width: 0;
    padding: var(--s2) 0;
    border-bottom: 2px solid var(--divider);
  }

  .sum-exp-title {
    color: var(--ink-strong);
    font-weight: 700;
  }

  .sum-colors {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--s1);
  }

  .sum-dot {
    width: var(--s3);
    height: var(--s3);
    border: 2px solid var(--edge);
  }

  .sum-fade,
  .sum-effects {
    color: var(--muted);
    font-size: 0.88rem;
  }

  .sum-fade {
    margin: 0 var(--s1);
  }

  @media (max-width: 900px) {
    .fw-preview {
      height: 300px;
    }
  }
</style>
