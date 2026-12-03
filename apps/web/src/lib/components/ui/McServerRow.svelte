<script lang="ts">
  /**
   * Une ligne de la liste multijoueur de Minecraft : icône 64 × 64, nom, MOTD sur deux lignes,
   * joueurs et barres de signal. À poser dans un conteneur `.mp-list`.
   */
  interface Props {
    name: string;
    favicon?: string | null;
    motdHtml?: string | null;
    motdText?: string | null;
    online?: number | null;
    max?: number | null;
    /** Latence en ms ; `null` : inconnue, `false` : hors ligne. */
    latency?: number | null | false;
    side?: string | null;
    href?: string;
    selected?: boolean;
  }

  let { name, favicon, motdHtml, motdText, online, max, latency = null, side, href, selected = false }: Props = $props();

  const nf = new Intl.NumberFormat('fr-FR');

  // Les seuils du jeu : 5 barres sous 150 ms, puis 300, 600, 1 000.
  const bars = $derived(
    latency === false ? 0 : latency == null ? null : latency < 150 ? 5 : latency < 300 ? 4 : latency < 600 ? 3 : latency < 1000 ? 2 : 1,
  );

  const right = $derived(
    online != null && max != null ? `${online}/${max}` : side ?? '',
  );
  const pingLabel = $derived(
    bars === 0 ? 'Hors ligne' : latency ? `${latency} ms` : 'Latence inconnue',
  );
</script>

<svelte:element this={href ? 'a' : 'div'} class="mp-row" class:selected {href}>
  <img src={favicon || '/images/ui/server-not-found-v01.png'} alt="" width="64" height="64" loading="lazy" />
  <div class="text">
    <div class="mp-name">{name}</div>
    <div class="mp-motd">
      {#if motdHtml}{@html motdHtml}{:else if motdText}{motdText}{/if}
    </div>
  </div>
  <div class="mp-side">
    {#if right}<span>{right}</span>{/if}
    {#if bars !== null}
      <span class="ping" data-bars={bars} role="img" aria-label={pingLabel} title={pingLabel}><i></i><i></i><i></i><i></i><i></i></span>
    {/if}
  </div>
</svelte:element>

<style>
  .text {
    min-width: 0;
  }

  .mp-name,
  .mp-motd {
    text-shadow: 2px 2px 0 rgba(0, 0, 0, 0.55);
  }

  .mp-side span:first-child {
    max-width: 22ch;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
