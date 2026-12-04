<script lang="ts">
  import '../app.css';
  import AppHeader from '$lib/components/AppHeader.svelte';
  import SiteFooter from '$lib/components/SiteFooter.svelte';
  import { startAnalytics } from '$lib/analytics';
  import { page } from '$app/state';

  let { children } = $props();

  /** L'accueil et la page d'erreur ont leur scène plein cadre ; l'administration n'en a pas. */
  const showScene = $derived(
    page.url.pathname !== '/' && !page.url.pathname.startsWith('/admin') && !page.error,
  );

  // Sans effet au rendu serveur et sans jeton configuré. Ne collecte rien tant
  // que le consentement n'a pas été accordé : voir `$lib/analytics`.
  startAnalytics();
</script>

<div class="app-shell">
  {#if showScene}<div class="page-scene" aria-hidden="true"></div>{/if}
  <AppHeader />
  {@render children()}
  <SiteFooter />
</div>
