<script lang="ts">
  import { editorState } from '$lib/stores/skin-editor.svelte';
  import { BODY_PARTS } from '$lib/utils/skin-uv-regions';

  function selectPart(id: string) {
    editorState.selectedBodyPart = editorState.selectedBodyPart === id ? null : id;

    if (editorState.selectedBodyPart) {
      const part = BODY_PARTS.find((p) => p.id === editorState.selectedBodyPart);
      if (part) {
        const region = editorState.activeLayer === 'base' ? part.base : part.overlay;
        editorState.panOffset.x = -(region.x * editorState.zoom) + 100;
        editorState.panOffset.y = -(region.y * editorState.zoom) + 60;
      }
    }
  }

  /*
   * Couleur de repli d'une zone absente de BODY_PARTS. Les couleurs des zones viennent de
   * BODY_PARTS : ce sont celles que le canevas peint par-dessus le skin.
   */
  const FALLBACK_PART_COLOR = '#888';

  const parts = [
    { id: 'head', x: 16, y: 0, w: 32, h: 32, label: 'Tête' },
    { id: 'body', x: 16, y: 32, w: 32, h: 48, label: 'Torse' },
    { id: 'rarm', x: 0, y: 32, w: 16, h: 48, label: 'Bras D' },
    { id: 'larm', x: 48, y: 32, w: 16, h: 48, label: 'Bras G' },
    { id: 'rleg', x: 16, y: 80, w: 16, h: 48, label: 'Jambe D' },
    { id: 'lleg', x: 32, y: 80, w: 16, h: 48, label: 'Jambe G' },
  ];
</script>

<section class="tool-panel">
  <h3>Parties du corps</h3>
  <svg viewBox="0 0 64 128" class="map-svg" role="group" aria-label="Carte du corps&nbsp;: choisis une partie à cadrer">
    {#each parts as part (part.id)}
      {@const bpDef = BODY_PARTS.find((p) => p.id === part.id)}
      {@const selected = editorState.selectedBodyPart === part.id}
      <rect
        x={part.x}
        y={part.y}
        width={part.w}
        height={part.h}
        fill={bpDef?.color ?? FALLBACK_PART_COLOR}
        fill-opacity={selected ? 0.7 : 0.35}
        stroke={bpDef?.color ?? FALLBACK_PART_COLOR}
        stroke-width={selected ? 2 : 0.8}
        class="map-part"
        role="button"
        tabindex={0}
        aria-label={bpDef?.label ?? part.label}
        aria-pressed={selected}
        onclick={() => selectPart(part.id)}
        onkeydown={(e) => e.key === 'Enter' && selectPart(part.id)}
      />
      <!-- Bras et jambes font 16 unités de large : leur nom s'écrit à la verticale. -->
      {@const cx = part.x + part.w / 2}
      {@const cy = part.y + part.h / 2}
      <text
        x={cx}
        y={cy}
        text-anchor="middle"
        dominant-baseline="central"
        transform={part.w < part.h / 2 ? `rotate(-90 ${cx} ${cy})` : undefined}
        class="map-label"
        pointer-events="none"
        aria-hidden="true"
      >{part.label}</text>
    {/each}
  </svg>
</section>

<style>
  .map-svg {
    justify-self: center;
    width: 100%;
    max-width: 120px;
  }

  .map-part {
    cursor: pointer;
  }

  .map-part:hover {
    fill-opacity: 0.55;
  }

  .map-label {
    fill: var(--ink-strong);
    font-family: var(--font-ui);
    font-size: 6px;
    font-weight: 700;
  }
</style>
