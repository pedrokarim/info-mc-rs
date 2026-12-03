<script lang="ts">
  import ColorSwatch from './ColorSwatch.svelte';

  let {
    selected = $bindable({ r: 0, g: 0, b: 0, a: 255 }),
    recentColors = [],
    onselect,
  }: {
    selected?: { r: number; g: number; b: number; a: number };
    recentColors?: { r: number; g: number; b: number; a: number }[];
    onselect?: (color: { r: number; g: number; b: number; a: number }) => void;
  } = $props();

  // Couleurs de dessin d'un skin, laissées en dur : teintures et laines du jeu, tons de peau et
  // de cheveux, gris de base. Elles ne suivent pas le thème du site.
  const PALETTE: { r: number; g: number; b: number; a: number }[] = [
    // Ligne 1 : couleurs de base
    { r: 0, g: 0, b: 0, a: 255 },       // Noir
    { r: 255, g: 255, b: 255, a: 255 },   // Blanc
    { r: 157, g: 157, b: 157, a: 255 },   // Gris clair
    { r: 71, g: 71, b: 71, a: 255 },      // Gris foncé
    { r: 131, g: 84, b: 50, a: 255 },     // Marron
    { r: 79, g: 50, b: 31, a: 255 },      // Marron foncé
    { r: 216, g: 187, b: 155, a: 255 },   // Beige (peau)
    { r: 186, g: 133, b: 96, a: 255 },    // Hâlé (peau)

    // Ligne 2 : couleurs chaudes
    { r: 176, g: 46, b: 38, a: 255 },     // Rouge (laine)
    { r: 249, g: 128, b: 29, a: 255 },    // Orange
    { r: 254, g: 216, b: 61, a: 255 },    // Jaune
    { r: 128, g: 199, b: 31, a: 255 },    // Vert clair
    { r: 94, g: 124, b: 22, a: 255 },     // Vert
    { r: 22, g: 154, b: 96, a: 255 },     // Émeraude
    { r: 58, g: 179, b: 218, a: 255 },    // Bleu clair
    { r: 60, g: 68, b: 170, a: 255 },     // Bleu

    // Ligne 3 : couleurs froides et divers
    { r: 137, g: 50, b: 184, a: 255 },    // Violet
    { r: 199, g: 78, b: 189, a: 255 },    // Magenta
    { r: 243, g: 139, b: 170, a: 255 },   // Rose
    { r: 22, g: 156, b: 157, a: 255 },    // Cyan
    { r: 94, g: 144, b: 255, a: 255 },    // Bleu vif
    { r: 235, g: 157, b: 42, a: 255 },    // Or
    { r: 112, g: 2, b: 0, a: 255 },       // Rouge foncé
    { r: 0, g: 0, b: 0, a: 0 },           // Transparent

    // Ligne 4 : tons de peau et de cheveux
    { r: 255, g: 219, b: 172, a: 255 },   // Peau claire
    { r: 241, g: 194, b: 125, a: 255 },   // Peau mi-claire
    { r: 198, g: 134, b: 66, a: 255 },    // Peau moyenne
    { r: 141, g: 85, b: 36, a: 255 },     // Peau mi-foncée
    { r: 87, g: 47, b: 14, a: 255 },      // Peau foncée
    { r: 60, g: 30, b: 10, a: 255 },      // Peau très foncée
    { r: 195, g: 154, b: 64, a: 255 },    // Cheveux blonds
    { r: 44, g: 22, b: 8, a: 255 },       // Cheveux foncés
  ];

  function isSelected(c: { r: number; g: number; b: number; a: number }): boolean {
    return c.r === selected.r && c.g === selected.g && c.b === selected.b && c.a === selected.a;
  }

  function pick(c: { r: number; g: number; b: number; a: number }) {
    selected = c;
    onselect?.(c);
  }
</script>

<div class="color-palette">
  <div class="palette-grid">
    {#each PALETTE as c}
      <ColorSwatch color={c} size="sm" selected={isSelected(c)} onclick={() => pick(c)} />
    {/each}
  </div>

  {#if recentColors.length > 0}
    <div>
      <span class="label">Couleurs récentes</span>
      <div class="recent-row">
        {#each recentColors.slice(0, 8) as c}
          <ColorSwatch color={c} size="sm" selected={isSelected(c)} onclick={() => pick(c)} />
        {/each}
      </div>
    </div>
  {/if}
</div>

<style>
  .color-palette {
    display: grid;
    gap: var(--s3);
    min-width: 0;
  }

  .palette-grid {
    display: grid;
    grid-template-columns: repeat(8, minmax(0, 1fr));
    gap: var(--s1);
  }

  /* Les cases suivent la largeur de la colonne au lieu d'imposer 8 × 24 px. */
  .palette-grid :global(.swatch) {
    width: 100%;
    height: auto;
    aspect-ratio: 1;
  }

  .recent-row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--s1);
  }
</style>
