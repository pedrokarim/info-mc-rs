<script lang="ts">
  import { page } from '$app/state';
  import SEO from '$lib/components/SEO.svelte';

  type ErrorView = {
    title: string;
    lead: string;
    image: string;
    /** Point de l'image à garder visible quand elle est recadrée. */
    focus: string;
  };

  const status = $derived(page.status);

  const view = $derived.by((): ErrorView => {
    if (status === 404) {
      return {
        title: 'Chunk introuvable',
        lead: 'Ce chunk n’a jamais été généré : la page n’existe pas, ou elle a changé d’adresse.',
        image: '/images/errors/error-404-v01.webp',
        focus: '72% 55%',
      };
    }
    if (status >= 500) {
      return {
        title: 'Le serveur a planté',
        lead: 'Quelque chose a cassé de notre côté. Réessaie dans un instant ; si ça dure, préviens-nous.',
        image: '/images/errors/error-5xx-v01.webp',
        focus: '55% 50%',
      };
    }
    return {
      title: status === 401 || status === 403 ? 'Accès refusé' : 'Page impossible à afficher',
      lead: page.error?.message || 'Ce portail ne s’ouvre pas pour toi.',
      image: '/images/errors/error-generic-v01.webp',
      focus: '50% 50%',
    };
  });
</script>

<SEO title="{view.title} (erreur {status})" description={view.lead} noindex />

<main class="error">
  <div class="scene" style="background-image: url('{view.image}'); background-position: {view.focus};" aria-hidden="true"></div>

  <div class="inner">
    <p class="code">Erreur {status}</p>
    <h1>{view.title}</h1>
    <p class="lead">{view.lead}</p>

    <div class="actions">
      {#if status >= 500}
        <button class="btn btn-primary" type="button" onclick={() => window.location.reload()}>Réessayer</button>
        <a class="btn" href="/">Retour à l’accueil</a>
        <a class="btn" href="/contact">Signaler le problème</a>
      {:else}
        <a class="btn btn-primary" href="/">Retour à l’accueil</a>
        <a class="btn" href="/servers">Voir les serveurs</a>
        <a class="btn" href="/skins">Voir les skins</a>
      {/if}
    </div>
  </div>
</main>

<style>
  .error {
    --intro: 520px;
    --intro-end: calc((100% - var(--page)) / 2 + var(--intro));
    position: relative;
    isolation: isolate;
    display: grid;
    align-items: center;
    min-height: min(640px, 78vh);
    overflow: hidden;
  }

  .scene {
    position: absolute;
    inset: 0;
    z-index: -2;
    background-size: cover;
    background-repeat: no-repeat;
  }

  /* Le texte reste sur le fond plein ; l'image apparaît à droite. */
  .error::before {
    content: '';
    position: absolute;
    inset: 0;
    z-index: -1;
    background:
      linear-gradient(
        90deg,
        var(--bg) 0,
        var(--bg) calc(var(--intro-end) + 24px),
        color-mix(in srgb, var(--bg) 70%, transparent) calc(var(--intro-end) + 140px),
        transparent calc(var(--intro-end) + 400px)
      ),
      linear-gradient(180deg, transparent 80%, var(--bg) 100%);
  }

  .inner {
    width: var(--page);
    margin: 0 auto;
    padding: var(--s6) 0;
  }

  .inner > * {
    max-width: var(--intro);
  }

  .code {
    color: var(--muted);
    font-weight: 700;
  }

  h1 {
    margin-top: var(--s2);
  }

  .lead {
    margin-top: var(--s3);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--s2);
    margin-top: var(--s5);
  }

  @media (max-width: 900px) {
    .error {
      align-items: start;
      min-height: 0;
    }

    .inner {
      padding-bottom: 300px;
    }

    .error::before {
      background: linear-gradient(
        180deg,
        var(--bg) 0,
        var(--bg) calc(100% - 380px),
        color-mix(in srgb, var(--bg) 55%, transparent) calc(100% - 300px),
        transparent calc(100% - 220px)
      );
    }
  }
</style>
