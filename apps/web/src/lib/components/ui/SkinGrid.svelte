<script lang="ts">
  import { SvelteSet } from 'svelte/reactivity';

  /** Une grille de skins en 3D, chacun dans un emplacement d'inventaire, avec pseudo et vues. */
  interface GridPlayer {
    username: string;
    views?: number;
  }

  let { players, apiBase }: { players: GridPlayer[]; apiBase: string } = $props();

  const nf = new Intl.NumberFormat('fr-FR');

  /** Comptes dont le rendu a échoué (pseudo libéré ou supprimé chez Mojang) : retirés de la grille. */
  const missing = new SvelteSet<string>();
  const shown = $derived(players.filter((p) => !missing.has(p.username)));

  function render3d(username: string): string {
    return `${apiBase}/api/v1/render3d/${encodeURIComponent(username)}?width=240&height=320&theta=30&phi=15&back=none`;
  }
</script>

<ul class="skin-grid">
  {#each shown as player (player.username)}
    <li>
      <a href="/player/{encodeURIComponent(player.username)}">
        <span class="slot">
          <img
            src={render3d(player.username)}
            alt=""
            width="240"
            height="320"
            loading="lazy"
            onerror={() => missing.add(player.username)}
          />
        </span>
        <b title={player.username}>{player.username}</b>
        {#if player.views != null}
          <small>{nf.format(player.views)} {player.views > 1 ? 'vues' : 'vue'}</small>
        {/if}
      </a>
    </li>
  {/each}
</ul>

<style>
  .skin-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 124px), 1fr));
    gap: var(--s3) var(--s2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    min-width: 0;
  }

  a {
    display: grid;
    gap: var(--s1);
    text-decoration: none;
  }

  .slot {
    aspect-ratio: 3 / 4;
    margin-bottom: var(--s1);
  }

  .slot img {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }

  a:hover .slot {
    background: var(--mc-slot-hover);
  }

  b {
    overflow: hidden;
    color: var(--ink-strong);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  small {
    color: var(--faint);
    font-size: 0.85rem;
  }
</style>
