<script lang="ts">
  /** Infobulle au survol ou au focus : petit panneau plat, sans flèche, borné en largeur. */
  import type { Snippet } from 'svelte';

  type Position = 'top' | 'bottom' | 'left' | 'right';

  let {
    text,
    position = 'top',
    delay = 200,
    children,
  }: {
    text: string;
    position?: Position;
    delay?: number;
    children: Snippet;
  } = $props();

  let visible = $state(false);
  let timer: ReturnType<typeof setTimeout> | null = null;

  function show() {
    timer = setTimeout(() => { visible = true; }, delay);
  }

  function hide() {
    if (timer) { clearTimeout(timer); timer = null; }
    visible = false;
  }
</script>

<span
  class="tooltip-wrap"
  onmouseenter={show}
  onmouseleave={hide}
  onfocusin={show}
  onfocusout={hide}
>
  {@render children()}
  {#if visible && text}
    <span class="tooltip tooltip--{position}" role="tooltip">{text}</span>
  {/if}
</span>

<style>
  .tooltip-wrap {
    position: relative;
    display: inline-flex;
  }

  .tooltip {
    position: absolute;
    z-index: 100;
    width: max-content;
    max-width: 32ch;
    padding: var(--s1) var(--s2);
    border: 2px solid var(--edge);
    background: var(--raised);
    color: var(--ink-strong);
    font-size: 0.85rem;
    font-weight: 400;
    line-height: 1.35;
    overflow-wrap: anywhere;
    pointer-events: none;
  }

  /* Placement : centré sur l'élément, décalé de --s2 du côté demandé. */
  .tooltip--top {
    bottom: calc(100% + var(--s2));
    left: 50%;
    translate: -50% 0;
  }

  .tooltip--bottom {
    top: calc(100% + var(--s2));
    left: 50%;
    translate: -50% 0;
  }

  .tooltip--left {
    right: calc(100% + var(--s2));
    top: 50%;
    translate: 0 -50%;
  }

  .tooltip--right {
    left: calc(100% + var(--s2));
    top: 50%;
    translate: 0 -50%;
  }
</style>
