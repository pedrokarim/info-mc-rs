<script lang="ts">
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import Icon from '$lib/components/ui/Icon.svelte';
  import type { IconName } from '$lib/icons';
  import { lookupTarget } from '$lib/lookup';
  import { currentTheme, setTheme, type Theme } from '$lib/theme';

  type NavLink = { href: string; label: string; icon: IconName; match: (path: string) => boolean };

  const links: NavLink[] = [
    { href: '/servers', label: 'Serveurs', icon: 'server', match: (p) => p === '/servers' || p.startsWith('/server/') },
    { href: '/skins', label: 'Joueurs', icon: 'user', match: (p) => p === '/skins' || p.startsWith('/player/') },
    { href: '/capes', label: 'Capes', icon: 'flag', match: (p) => p === '/capes' },
    { href: '/tools', label: 'Outils', icon: 'sliders', match: (p) => p === '/tools' || p.startsWith('/tools/') },
    { href: '/docs', label: 'API', icon: 'code', match: (p) => p === '/docs' },
  ];

  let menuOpen = $state(false);
  let query = $state('');
  let theme: Theme = $state('dark');

  $effect(() => {
    theme = currentTheme();
  });

  // Une navigation referme le menu mobile.
  $effect(() => {
    page.url.pathname;
    menuOpen = false;
  });

  function toggleTheme() {
    theme = theme === 'dark' ? 'light' : 'dark';
    setTheme(theme);
  }

  function search(event: SubmitEvent) {
    event.preventDefault();
    const target = lookupTarget(query);
    if (!target) return;
    query = '';
    goto(target.href);
  }
</script>

<header class="site-header">
  <div class="inner">
    <a class="brand" href="/">
      <img src="/images/logo/logo-mark.png" alt="" width="40" height="40" />
      <span class="wordmark">MCInfo</span>
    </a>

    <nav class="nav" class:open={menuOpen} id="site-nav" aria-label="Rubriques">
      {#each links as link}
        <a href={link.href} aria-current={link.match(page.url.pathname) ? 'page' : undefined}>
          <Icon name={link.icon} size={18} />
          <span>{link.label}</span>
        </a>
      {/each}
    </nav>

    <form class="search" role="search" onsubmit={search}>
      <label class="field">
        <Icon name="search" size={18} />
        <span class="sr-only">Chercher un serveur ou un joueur</span>
        <input bind:value={query} placeholder="Adresse ou pseudo" autocomplete="off" spellcheck="false" />
      </label>
    </form>

    <button
      class="btn btn-icon theme"
      type="button"
      onclick={toggleTheme}
      aria-label={theme === 'dark' ? 'Passer au thème clair' : 'Passer au thème sombre'}
      title={theme === 'dark' ? 'Thème clair' : 'Thème sombre'}
    >
      <Icon name={theme === 'dark' ? 'sun' : 'moon'} />
    </button>

    <button
      class="btn btn-icon burger"
      type="button"
      aria-label="Menu"
      aria-controls="site-nav"
      aria-expanded={menuOpen}
      onclick={() => (menuOpen = !menuOpen)}
    >
      <Icon name={menuOpen ? 'close' : 'menu'} />
    </button>
  </div>
</header>

<style>
  .site-header {
    position: sticky;
    top: 0;
    z-index: 40;
    background: var(--bg);
    border-bottom: 2px solid var(--edge);
  }

  .inner {
    width: var(--page);
    height: 64px;
    margin: 0 auto;
    display: flex;
    align-items: center;
    gap: var(--s3);
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    flex: none;
    text-decoration: none;
  }

  .brand img {
    width: 40px;
    height: 40px;
  }

  .nav {
    display: flex;
    gap: 2px;
    min-width: 0;
    margin-left: var(--s2);
  }

  .nav a {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 8px 12px;
    border: 2px solid transparent;
    color: var(--muted);
    font-weight: 700;
    font-size: 0.95rem;
    text-decoration: none;
    white-space: nowrap;
  }

  .nav a:hover {
    color: var(--ink-strong);
  }

  .nav a[aria-current='page'] {
    color: var(--ink-strong);
    background: var(--panel);
    border-color: var(--edge);
    box-shadow: var(--bevel-panel);
  }

  .search {
    margin-left: auto;
    flex: 0 1 280px;
    min-width: 0;
  }

  .burger {
    display: none;
  }

  /* Les rubriques gardent toujours leur libellé : entre 960 et 1080 px, on serre seulement. */
  @media (max-width: 1080px) {
    .nav a {
      padding: 8px;
    }
  }

  /* Sous 960 px, cinq libellés et la recherche ne tiennent plus sur une ligne : menu. */
  @media (max-width: 960px) {
    .inner {
      gap: var(--s2);
    }

    .search {
      flex: 1 1 auto;
    }

    .burger {
      display: inline-flex;
    }

    .nav {
      display: none;
      position: absolute;
      top: 64px;
      left: 0;
      right: 0;
      margin: 0;
      padding: var(--s2) 1.25rem var(--s3);
      flex-direction: column;
      background: var(--bg);
      border-bottom: 2px solid var(--edge);
    }

    .nav.open {
      display: flex;
    }

    .nav a {
      padding: 12px;
    }
  }

  @media (max-width: 760px) {
    .brand span {
      display: none;
    }
  }
</style>
