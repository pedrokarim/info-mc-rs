<script lang="ts">
  import { onMount } from 'svelte';
  import { adminSession, adminFetch } from '$lib/stores/admin';

  interface Metrics {
    total_players: number;
    total_servers: number;
    total_views_players: number;
    total_views_servers: number;
    total_likes: number;
    total_favorites: number;
    players_last_24h: number;
    servers_last_24h: number;
    admin_count: number;
  }

  /** Visites arrivées avec ?ref=, cumulées sur la période. */
  interface ReferralTotal {
    ref: string;
    visits: number;
    last_day: string;
  }

  const REFERRAL_DAYS = 30;

  let metrics = $state<Metrics | null>(null);
  let error = $state('');
  let referrals = $state<ReferralTotal[] | null>(null);
  let referralError = $state('');

  onMount(() => {
    const sess = $adminSession;
    if (!sess) return;
    adminFetch('/api/v1/admin/dashboard')
      .then(r => {
        if (!r.ok) throw new Error('Erreur serveur');
        return r.json();
      })
      .then(d => { metrics = d; })
      .catch(() => { error = 'Impossible de charger les métriques'; });

    adminFetch(`/api/v1/admin/analytics/referrals?days=${REFERRAL_DAYS}`, sess.token)
      .then(r => {
        if (!r.ok) throw new Error('Erreur serveur');
        return r.json();
      })
      .then(d => { referrals = d; })
      .catch(() => { referralError = 'Impossible de charger les provenances'; });
  });

  function fmtDay(day: string): string {
    const [y, m, d] = day.split('-');
    return `${d}/${m}/${y}`;
  }

  function fmt(n: number): string {
    return n.toLocaleString('fr-FR');
  }
</script>

<div class="admin-page">
  <h2>Dashboard</h2>

  {#if error}
    <div class="admin-error">{error}</div>
  {/if}

  {#if metrics}
    <div class="stats-grid">
      <div class="stat-card">
        <span class="stat-value">{fmt(metrics.total_players)}</span>
        <span class="stat-label">Joueurs indexés</span>
      </div>
      <div class="stat-card">
        <span class="stat-value">{fmt(metrics.total_servers)}</span>
        <span class="stat-label">Serveurs indexés</span>
      </div>
      <div class="stat-card">
        <span class="stat-value">{fmt(metrics.total_views_players + metrics.total_views_servers)}</span>
        <span class="stat-label">Vues totales</span>
      </div>
      <div class="stat-card">
        <span class="stat-value">{fmt(metrics.total_likes)}</span>
        <span class="stat-label">Likes</span>
      </div>
      <div class="stat-card">
        <span class="stat-value">{fmt(metrics.total_favorites)}</span>
        <span class="stat-label">Favoris</span>
      </div>
      <div class="stat-card">
        <span class="stat-value">{fmt(metrics.admin_count)}</span>
        <span class="stat-label">Admins</span>
      </div>
    </div>

    <h3>Dernières 24h</h3>
    <div class="stats-grid stats-grid--sm">
      <div class="stat-card stat-card--accent">
        <span class="stat-value">{fmt(metrics.players_last_24h)}</span>
        <span class="stat-label">Joueurs recherchés</span>
      </div>
      <div class="stat-card stat-card--accent">
        <span class="stat-value">{fmt(metrics.servers_last_24h)}</span>
        <span class="stat-label">Serveurs recherchés</span>
      </div>
    </div>
  {:else if !error}
    <p class="loading">Chargement...</p>
  {/if}

  <h3>Visites par provenance, {REFERRAL_DAYS} derniers jours</h3>
  {#if referralError}
    <div class="admin-error">{referralError}</div>
  {:else if referrals === null}
    <p class="loading">Chargement...</p>
  {:else if referrals.length === 0}
    <p class="empty">Aucune page ouverte avec un paramètre ?ref= sur cette période.</p>
  {:else}
    <ul class="referrals">
      {#each referrals as r (r.ref)}
        <li>
          <span class="referral-name">{r.ref}</span>
          <span class="referral-last">dernière le {fmtDay(r.last_day)}</span>
          <span class="referral-count">{fmt(r.visits)}</span>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .admin-page h2 { margin: 0 0 1.2rem; font-family: 'Teko', sans-serif; font-size: 1.8rem; color: #e6edf3; }
  .admin-page h3 { margin: 1.5rem 0 0.8rem; font-size: 1rem; color: #8b949e; text-transform: uppercase; letter-spacing: 0.06em; }
  .admin-error { background: rgba(248,81,73,0.1); border: 1px solid rgba(248,81,73,0.4); color: #f85149; border-radius: 6px; padding: 0.5rem 0.8rem; font-size: 0.82rem; margin-bottom: 1rem; }
  .loading { color: #8b949e; }

  .stats-grid {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 0.8rem;
  }
  .stats-grid--sm { grid-template-columns: repeat(2, 1fr); }

  .stat-card {
    background: #161b22;
    border: 1px solid #30363d;
    border-radius: 10px;
    padding: 1.2rem;
    text-align: center;
  }
  .stat-card--accent { border-color: rgba(88,166,255,0.3); }

  .stat-value {
    display: block;
    font-family: 'Teko', sans-serif;
    font-size: 2.2rem;
    font-weight: 600;
    color: #e6edf3;
    line-height: 1;
  }
  .stat-card--accent .stat-value { color: #58a6ff; }

  .stat-label {
    display: block;
    font-size: 0.75rem;
    color: #8b949e;
    margin-top: 0.3rem;
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .empty { color: #8b949e; font-size: 0.85rem; margin: 0; }

  .referrals {
    list-style: none;
    margin: 0;
    padding: 0;
    background: #161b22;
    border: 1px solid #30363d;
    border-radius: 10px;
  }
  .referrals li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    align-items: baseline;
    gap: 0.8rem;
    padding: 0.6rem 1rem;
  }
  .referrals li + li { border-top: 1px solid #21262d; }
  .referral-name { min-width: 0; overflow-wrap: anywhere; color: #e6edf3; font-size: 0.9rem; }
  .referral-last { color: #8b949e; font-size: 0.75rem; white-space: nowrap; }
  .referral-count {
    font-family: 'Teko', sans-serif;
    font-size: 1.4rem;
    font-weight: 600;
    color: #58a6ff;
    line-height: 1;
    text-align: right;
  }

  @media (max-width: 600px) {
    .referrals li { grid-template-columns: minmax(0, 1fr) auto; }
    .referral-last { grid-column: 1; grid-row: 2; }
    .referral-count { grid-column: 2; grid-row: 1 / span 2; align-self: center; }

    .stats-grid { grid-template-columns: repeat(2, 1fr); }
  }
</style>
