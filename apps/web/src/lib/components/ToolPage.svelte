<script lang="ts">
  /** Le cadre commun des pages d'outil : balises SEO, fil d'Ariane, titre et intro tirés de TOOLS. */
  import type { Snippet } from 'svelte';
  import SEO from './SEO.svelte';
  import PageHeader from './ui/PageHeader.svelte';
  import { toolById } from '$lib/data/tools';

  let { id, actions, children }: { id: string; actions?: Snippet; children: Snippet } = $props();

  const tool = $derived(toolById(id));
</script>

<SEO
  title={tool.seoTitle}
  description={tool.seoDescription}
  canonical={tool.href}
  discord={{ thumbnail: tool.image, thumbnailAlt: '', buttons: [{ label: 'Ouvrir l’outil', url: tool.href }, { label: 'Tous les outils', url: '/tools' }] }}
  breadcrumbs={[
    { name: 'Accueil', href: '/' },
    { name: 'Outils', href: '/tools' },
    { name: tool.name, href: tool.href },
  ]}
/>

<main class="page tool-page">
  <PageHeader
    title={tool.name}
    lead={tool.description}
    crumbs={[{ name: 'Accueil', href: '/' }, { name: 'Outils', href: '/tools' }, { name: tool.name }]}
    {actions}
  />
  {@render children()}
</main>
