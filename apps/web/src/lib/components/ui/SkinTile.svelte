<script lang="ts">
  /** Vignette de skin : aperçu dans une zone creusée, pseudo et étiquette dessous, rang en coin. */
  export let username = 'Notch';
  export let tag = '';
  export let rank: number | undefined = undefined;
  export let image = '/images/skins/skin-placeholder-full-v01.png';
  export let href = '';

  $: profileHref = href || `/player/${encodeURIComponent(username)}`;
</script>

<a class="skin-tile panel" href={profileHref}>
  <div class="skin-img sunken">
    {#if rank !== undefined}
      <span class="skin-rank">#{rank}</span>
    {/if}
    <img src={image} alt={`Skin ${username}`} loading="lazy" />
  </div>
  <h4 title={username}>{username}</h4>
  {#if tag}
    <p>{tag}</p>
  {/if}
</a>

<style>
  .skin-tile {
    display: grid;
    gap: var(--s2);
    min-width: 0;
    padding: var(--s3);
    color: inherit;
    text-decoration: none;
    transition: background-color var(--ease);
  }

  .skin-tile:hover {
    background: var(--raised);
  }

  .skin-img {
    position: relative;
    display: grid;
    place-items: center;
    padding: var(--s2);
  }

  .skin-img img {
    display: block;
    max-width: 100%;
    height: auto;
  }

  .skin-rank {
    position: absolute;
    top: var(--s1);
    left: var(--s1);
    z-index: 1;
    padding: 0 var(--s1);
    border: 2px solid var(--edge);
    background: var(--panel);
    color: var(--ink-strong);
    font-size: 0.8rem;
    font-weight: 700;
    line-height: 1.4;
    font-variant-numeric: tabular-nums;
  }

  h4 {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  p {
    min-width: 0;
    color: var(--muted);
    font-size: 0.88rem;
    overflow-wrap: anywhere;
  }
</style>
