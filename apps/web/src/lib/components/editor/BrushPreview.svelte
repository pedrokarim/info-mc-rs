<script lang="ts">
  /** Le style actif de l'éditeur, écrit dans la police du jeu sur le fond de la liste multijoueur. */
  import type { McStyle } from '$lib/utils/motd';
  import './mc-text.css';

  let { brush }: { brush: McStyle } = $props();

  // Sans couleur choisie, le gris par défaut du jeu (§7).
  const GAME_DEFAULT_GRAY = '#AAAAAA';

  const color = $derived(brush.color ?? GAME_DEFAULT_GRAY);
</script>

<div>
  <span class="label">Style actif</span>
  <div class="brush-preview mc-shadow" style="color: {color}">
    <span
      style="
        {brush.bold ? 'font-weight:bold;' : ''}
        {brush.italic ? 'font-style:italic;' : ''}
        {brush.underlined ? 'text-decoration:underline;' : ''}
        {brush.strikethrough ? 'text-decoration:line-through;' : ''}
      "
    >
      {brush.obfuscated ? '????' : 'Abc123'}
    </span>
  </div>
</div>

<style>
  .brush-preview {
    padding: var(--s1) var(--s2);
    background: var(--mc-list);
    border: 2px solid var(--edge);
    font: 16px/20px var(--font-mc);
  }
</style>
