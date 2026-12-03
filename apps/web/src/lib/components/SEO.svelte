<script lang="ts">
  import { SITE_NAME, SITE_URL } from '$lib/site';
  import { buildPreviewEmbed, PREVIEW_NOTE, serializeEmbed, type PreviewInput } from '$lib/discord-embed';

  /**
   * JSON à poser dans une balise de script : chaque chevron ouvrant devient son échappement
   * Unicode. L'adresse d'un serveur ou un pseudo vient de l'URL ; tel quel, une balise
   * fermante dans l'adresse terminait le JSON-LD et la suite s'exécutait.
   */
  function safeJson(value: unknown): string {
    return JSON.stringify(value).replace(/</g, '\\u003c');
  }

  interface Props {
    title: string;
    description: string;
    canonical?: string;
    ogImage?: string;
    /** Taille de `ogImage` quand elle n'est pas l'image par défaut (1200 × 630). */
    ogImageSize?: { width: number; height: number };
    ogImageAlt?: string;
    /**
     * Aperçu Discord de la page. Sans lui, la page a un aperçu par défaut tiré du titre, de la
     * description et de l'image.
     */
    discord?: Partial<PreviewInput>;
    ogType?: string;
    twitterCard?: 'summary' | 'summary_large_image';
    noindex?: boolean;
    jsonLd?: Record<string, unknown>;
    breadcrumbs?: { name: string; href: string }[];
  }

  const DEFAULT_OG_IMAGE = `${SITE_URL}/images/og/og-default.jpg`;

  let {
    title,
    description,
    canonical,
    ogImage,
    ogImageSize,
    ogImageAlt,
    discord,
    ogType = 'website',
    twitterCard = 'summary_large_image',
    noindex = false,
    jsonLd,
    breadcrumbs,
  }: Props = $props();

  const fullTitle = $derived(title ? `${title} | ${SITE_NAME}` : SITE_NAME);
  const canonicalUrl = $derived(canonical ? `${SITE_URL}${canonical}` : undefined);
  // Discord, X et les autres lecteurs d'aperçu ne suivent qu'une adresse absolue.
  const ogImageUrl = $derived(ogImage ? (ogImage.startsWith('/') ? `${SITE_URL}${ogImage}` : ogImage) : DEFAULT_OG_IMAGE);
  const ogSize = $derived(ogImage ? ogImageSize : { width: 1200, height: 630 });

  // Le bloc n'est posé que s'il tient les règles de Discord ; sinon la carte Open Graph reste.
  const discordJson = $derived.by(() => {
    if (noindex) return null;
    return serializeEmbed(
      buildPreviewEmbed({
        title,
        url: canonical ?? '/',
        description,
        note: PREVIEW_NOTE,
        ...(discord?.thumbnail ? {} : { image: ogImageUrl, imageAlt: ogImageAlt }),
        ...discord,
      }),
    );
  });

  const breadcrumbLd = $derived(breadcrumbs ? {
    '@context': 'https://schema.org',
    '@type': 'BreadcrumbList',
    itemListElement: breadcrumbs.map((b, i) => ({
      '@type': 'ListItem',
      position: i + 1,
      name: b.name,
      item: `${SITE_URL}${b.href}`,
    })),
  } : undefined);
</script>

<svelte:head>
  <title>{fullTitle}</title>
  <meta name="description" content={description} />

  {#if noindex}
    <meta name="robots" content="noindex, nofollow" />
  {/if}

  {#if canonicalUrl}
    <link rel="canonical" href={canonicalUrl} />
  {/if}

  <!-- Open Graph -->
  <meta property="og:type" content={ogType} />
  <meta property="og:title" content={fullTitle} />
  <meta property="og:description" content={description} />
  <meta property="og:image" content={ogImageUrl} />
  {#if ogSize}
    <meta property="og:image:width" content={String(ogSize.width)} />
    <meta property="og:image:height" content={String(ogSize.height)} />
  {/if}
  <meta property="og:image:alt" content={ogImageAlt ?? title} />
  <meta property="og:site_name" content={SITE_NAME} />
  {#if canonicalUrl}
    <meta property="og:url" content={canonicalUrl} />
  {/if}
  <meta property="og:locale" content="fr_FR" />

  <!-- Twitter Card -->
  <meta name="twitter:card" content={twitterCard} />
  <meta name="twitter:title" content={fullTitle} />
  <meta name="twitter:description" content={description} />
  <meta name="twitter:image" content={ogImageUrl} />
  <meta name="twitter:site" content="@ascencia64" />

  <!-- Aperçu Discord (component embed), lu par Discordbot seulement -->
  {#if discordJson}
    {@html `<script id="discord:component-embed" type="application/json">${discordJson}</script>`}
  {/if}

  <!-- JSON-LD Structured Data -->
  {#if jsonLd}
    {@html `<script type="application/ld+json">${safeJson(jsonLd)}</script>`}
  {/if}
  {#if breadcrumbLd}
    {@html `<script type="application/ld+json">${safeJson(breadcrumbLd)}</script>`}
  {/if}
</svelte:head>
