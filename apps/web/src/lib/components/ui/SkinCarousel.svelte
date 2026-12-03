<script lang="ts">
  /**
   * Les skins les plus consultés, un à la fois, qui tournent en 3D. Passe au suivant toutes les
   * 7 secondes, sauf au survol, au clavier, onglet caché ou mouvement réduit demandé.
   * Le rendu serveur montre l'image 3D fixe ; la vue animée (three.js) se charge ensuite.
   */
  import { onMount } from 'svelte';
  import type { Component } from 'svelte';
  import Icon from './Icon.svelte';

  interface CarouselPlayer {
    username: string;
    skin_url?: string;
    skin_model?: string;
    views: number;
  }

  let { players, apiBase }: { players: CarouselPlayer[]; apiBase: string } = $props();

  const AUTOPLAY_MS = 7000;
  const nf = new Intl.NumberFormat('fr-FR');

  const list = $derived(players.filter((p) => p.skin_url));
  let index = $state(0);
  let hovered = $state(false);
  let focused = $state(false);
  let reducedMotion = $state(false);
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  let Viewer = $state<Component<any> | null>(null);

  const current = $derived(list.length ? list[index % list.length] : null);

  // textures.minecraft.net répond aussi en https : une adresse http serait bloquée sur le site.
  const skinUrl = $derived(current?.skin_url?.replace(/^http:/, 'https:'));

  function still(username: string): string {
    return `${apiBase}/api/v1/render3d/${encodeURIComponent(username)}?width=260&height=380&theta=30&phi=10&back=none`;
  }

  function next() {
    index = (index + 1) % list.length;
  }

  function previous() {
    index = (index - 1 + list.length) % list.length;
  }

  onMount(() => {
    reducedMotion = matchMedia('(prefers-reduced-motion: reduce)').matches;
    import('./SkinViewer3D.svelte').then((m) => (Viewer = m.default as unknown as Component<any>));
    const timer = setInterval(() => {
      if (!hovered && !focused && !reducedMotion && !document.hidden && list.length > 1) next();
    }, AUTOPLAY_MS);
    return () => clearInterval(timer);
  });
</script>

{#if current}
  <section
    class="carousel"
    aria-roledescription="carrousel"
    aria-label="Skins les plus consultés"
    onmouseenter={() => (hovered = true)}
    onmouseleave={() => (hovered = false)}
    onfocusin={() => (focused = true)}
    onfocusout={() => (focused = false)}
  >
    <div class="stage">
      {#if Viewer && skinUrl}
        {#key current.username}
          <Viewer {skinUrl} slim={current.skin_model === 'slim'} autoRotate={!reducedMotion} backEquipment="none" width={260} height={380} />
        {/key}
      {:else}
        <img src={still(current.username)} alt="Skin de {current.username}" width="260" height="380" />
      {/if}
    </div>

    <div class="caption panel">
      <div class="who" aria-live="polite">
        <b>{current.username}</b>
        <span class="faint">{nf.format(current.views)} vues</span>
      </div>
      <div class="controls">
        <button class="btn btn-sm btn-icon" type="button" onclick={previous} aria-label="Skin précédent"><Icon name="chevron-left" size={16} /></button>
        <span class="count">{(index % list.length) + 1} / {list.length}</span>
        <button class="btn btn-sm btn-icon" type="button" onclick={next} aria-label="Skin suivant"><Icon name="chevron-right" size={16} /></button>
      </div>
      <a class="btn btn-sm" href="/player/{encodeURIComponent(current.username)}">Voir le skin</a>
    </div>
  </section>
{/if}

<style>
  .carousel {
    display: grid;
    justify-items: center;
    gap: var(--s2);
  }

  .stage {
    position: relative;
    display: grid;
    place-items: center;
    width: 260px;
    height: 380px;
  }

  /* L'ombre au sol pose le personnage dans le décor. */
  .stage::after {
    content: '';
    position: absolute;
    bottom: 18px;
    left: 50%;
    width: 120px;
    height: 18px;
    transform: translateX(-50%);
    background: radial-gradient(closest-side, rgba(0, 0, 0, 0.45), transparent);
    z-index: -1;
  }

  .stage img {
    width: 260px;
    height: 380px;
    object-fit: contain;
    image-rendering: pixelated;
  }

  .caption {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--s2) var(--s3);
    width: min(100%, 360px);
    padding: 10px 12px;
  }

  .who {
    display: grid;
    min-width: 0;
  }

  .who b {
    overflow: hidden;
    color: var(--ink-strong);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .who span {
    font-size: 0.85rem;
  }

  .controls {
    display: flex;
    align-items: center;
    gap: var(--s1);
  }

  .count {
    min-width: 3.2em;
    color: var(--muted);
    font-size: 0.88rem;
    font-variant-numeric: tabular-nums;
    text-align: center;
  }
</style>
