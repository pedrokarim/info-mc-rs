<script lang="ts">
  /**
   * Le MOTD tel que le jeu l'affiche : police du jeu sur le fond de la liste multijoueur (la classe
   * `.motd` de app.css, comme les lignes de McServerRow). Les couleurs viennent du HTML rendu.
   */
  interface Props {
    html?: string;
    fallback?: string;
  }

  let { html = '', fallback = 'Aucun MOTD' }: Props = $props();
</script>

<div class="motd motd-block">
  {#if html}
    {@html html}
  {:else}
    <span class="motd-fallback">{fallback}</span>
  {/if}
</div>

<style>
  .motd-block {
    min-width: 0;
    overflow: hidden;
    /* Ombre portée du texte dans le jeu : un pixel de police (2 px à cette taille), noir à 55 %. */
    text-shadow: 2px 2px 0 rgba(0, 0, 0, 0.55);
  }

  /* Texte « obfusqué » du jeu (§k) : il clignote au lieu de changer de caractères. */
  .motd-block :global(.mc-obfuscated) {
    display: inline-block;
    animation: mc-scramble 100ms infinite;
  }

  @keyframes mc-scramble {
    0% { opacity: 1; }
    50% { opacity: 0.7; }
    100% { opacity: 1; }
  }

  .motd-fallback {
    opacity: 0.7;
  }
</style>
