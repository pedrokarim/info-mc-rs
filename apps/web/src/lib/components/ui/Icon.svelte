<script lang="ts">
  import { iconBody, type IconName } from '$lib/icons';

  /** Icône pixel décorative : le texte à côté (ou un aria-label sur le bouton) porte le sens. */
  let { name, size = 20, class: className = '' }: { name: IconName; size?: number; class?: string } = $props();
</script>

<svg
  class="icon {className}"
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="currentColor"
  aria-hidden="true"
  focusable="false"
>{@html iconBody(name)}</svg>

<style>
  .icon {
    flex: none;
    display: block;
    shape-rendering: crispEdges;
  }
</style>
