<script lang="ts">
  /**
   * L'en-tête de chaque page intérieure : fil d'Ariane, titre, phrase d'introduction et actions
   * à droite. Une seule mise en page, pour que toutes les pages commencent au même endroit.
   */
  import type { Snippet } from 'svelte';

  interface Crumb {
    name: string;
    href?: string;
  }

  interface Props {
    title: string;
    crumbs?: Crumb[];
    lead?: string;
    /** Contenu riche à la place de `lead` (liens, chiffres en gras). */
    intro?: Snippet;
    actions?: Snippet;
  }

  let { title, crumbs = [], lead, intro, actions }: Props = $props();
</script>

<header class="page-header">
  {#if crumbs.length}
    <nav class="crumbs" aria-label="Fil d’Ariane">
      {#each crumbs as crumb, i}
        {#if i > 0}<span aria-hidden="true">/</span>{/if}
        {#if crumb.href}<a href={crumb.href}>{crumb.name}</a>{:else}<span aria-current="page">{crumb.name}</span>{/if}
      {/each}
    </nav>
  {/if}
  <div class="row">
    <div class="text">
      <h1>{title}</h1>
      {#if intro}
        <div class="lead">{@render intro()}</div>
      {:else if lead}
        <p class="lead">{lead}</p>
      {/if}
    </div>
    {#if actions}
      <div class="actions">{@render actions()}</div>
    {/if}
  </div>
</header>

<style>
  .page-header {
    margin-bottom: var(--s5);
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    justify-content: space-between;
    gap: var(--s3) var(--s5);
  }

  .text {
    min-width: 0;
    max-width: 68ch;
  }

  .lead {
    margin-top: var(--s2);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--s2);
  }
</style>
