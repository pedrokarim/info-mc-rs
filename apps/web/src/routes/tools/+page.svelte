<script lang="ts">
  import SEO from '$lib/components/SEO.svelte';
  import PageHeader from '$lib/components/ui/PageHeader.svelte';
  import { TOOLS } from '$lib/data/tools';
</script>

<SEO
  title="Outils pour Minecraft"
  description="Éditeur de MOTD, de skin et de cape, lecteur NBT, carte de seed, générateurs de commandes, tellraw, bannières et feux d’artifice : {TOOLS.length} outils Minecraft dans le navigateur, sans compte."
  canonical="/tools"
  breadcrumbs={[
    { name: 'Accueil', href: '/' },
    { name: 'Outils', href: '/tools' },
  ]}
/>

<main class="page">
  <PageHeader
    title="Outils pour Minecraft"
    crumbs={[{ name: 'Accueil', href: '/' }, { name: 'Outils' }]}
    lead="Ils marchent dans le navigateur, sans compte. Ce que tu crées se copie en commande ou se télécharge en image ou en fichier."
  />

  <ul class="tools">
    {#each TOOLS as tool (tool.id)}
      <li>
        <a class="panel" href={tool.href}>
          <img src={tool.image} alt="" width="72" height="72" loading="lazy" />
          <span class="text">
            <b>{tool.name}</b>
            <span>{tool.description}</span>
          </span>
        </a>
      </li>
    {/each}
  </ul>
</main>

<style>
  .tools {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--s3);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    min-width: 0;
  }

  a {
    display: grid;
    grid-template-columns: 72px minmax(0, 1fr);
    gap: var(--s3);
    /* En haut : les titres d’une même rangée restent alignés quel que soit le texte. */
    align-items: start;
    padding: var(--s3);
    color: var(--ink);
    text-decoration: none;
  }

  a:hover {
    background: var(--raised);
  }

  img {
    width: 72px;
    height: 72px;
    object-fit: contain;
  }

  .text {
    display: grid;
    gap: var(--s1);
    min-width: 0;
  }

  b {
    color: var(--ink-strong);
    font-size: 1.05rem;
  }

  .text span {
    color: var(--muted);
    font-size: 0.92rem;
    line-height: 1.45;
  }

  @media (max-width: 760px) {
    .tools {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
