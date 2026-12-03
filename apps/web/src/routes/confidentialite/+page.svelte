<script lang="ts">
  import { onMount } from 'svelte';
  import SEO from '$lib/components/SEO.svelte';
  import PageHeader from '$lib/components/ui/PageHeader.svelte';
  import { analyticsDenied, denyAnalytics, grantAnalytics } from '$lib/analytics';

  // Le choix vit dans le stockage local du visiteur : il n'existe pas au rendu serveur. On part
  // donc de « accepté », le défaut du site, et on corrige au montage plutôt que d'afficher une
  // bascule vide le temps de l'hydratation.
  let denied = $state(false);
  let ready = $state(false);

  onMount(() => {
    denied = analyticsDenied();
    ready = true;
  });

  function toggleAnalytics() {
    if (denied) grantAnalytics();
    else denyAnalytics();
    denied = !denied;
  }
</script>

<SEO
  title="Politique de confidentialité"
  description="Ce que MCInfo enregistre quand tu l’utilises, combien de temps, et comment refuser la mesure d’audience ou faire effacer tes données."
  canonical="/confidentialite"
  breadcrumbs={[
    { name: 'Accueil', href: '/' },
    { name: 'Confidentialité', href: '/confidentialite' },
  ]}
/>

<main class="page">
  <PageHeader
    title="Politique de confidentialité"
    crumbs={[{ name: 'Accueil', href: '/' }, { name: 'Confidentialité' }]}
    lead="Mise à jour en décembre 2026. Le site enregistre peu de choses, et rien n’est vendu ni transmis à un tiers à des fins commerciales."
  />

  <div class="legal">
    <section aria-labelledby="controller">
      <h2 id="controller">Responsable du traitement</h2>
      <p>Ahmed Karim (PedroKarim), sous la marque <a href="https://ascencia.re/" target="_blank" rel="noopener noreferrer">Ascencia</a>. Contact : <a href="mailto:contact@ascencia.re">contact@ascencia.re</a>.</p>
    </section>

    <section aria-labelledby="collected">
      <h2 id="collected">Ce qui est enregistré</h2>
      <dl class="facts">
        <dt>Navigation</dt>
        <dd>Adresse IP, navigateur et pages vues, pour la sécurité du service et la limite de requêtes de l’API.</dd>
        <dt>Recherches</dt>
        <dd>Les pseudos et les adresses de serveurs consultés, pour les listes « les plus consultés » et « vus récemment ». Ce sont des données publiques du jeu.</dd>
        <dt>J’aime</dt>
        <dd>Une empreinte de ton adresse IP (hachée avec un sel, l’adresse elle-même n’est pas gardée), pour qu’un « J’aime » ne compte qu’une fois.</dd>
        <dt>Cookies</dt>
        <dd>Seulement ceux qu’il faut pour faire marcher le site. Aucun cookie publicitaire ni de pistage tiers.</dd>
        <dt>Audience</dt>
        <dd>Les pages et les outils consultés, comptés par <a href="https://sarutobi.ascencia.re/" target="_blank" rel="noopener noreferrer">Sarutobi</a>, un outil hébergé par Ascencia. Un identifiant anonyme reste dans ton navigateur pour ne pas compter deux fois la même visite.</dd>
      </dl>
    </section>

    <section aria-labelledby="optout">
      <h2 id="optout">Refuser la mesure d’audience</h2>
      <p>La mesure démarre dès la première visite, sans bandeau, et ne sert qu’à savoir quelles pages et quels outils servent. Tu peux la refuser ici ; le choix reste enregistré dans ce navigateur.</p>
      <div class="optout panel">
        <p aria-live="polite">
          {#if !ready}
            Lecture de ton choix…
          {:else if denied}
            <span class="status" style="color: var(--bad)">Désactivée</span> sur ce navigateur.
          {:else}
            <span class="status" style="color: var(--ok)">Active</span> sur ce navigateur.
          {/if}
        </p>
        <button type="button" class="btn" onclick={toggleAnalytics} disabled={!ready}>
          {denied ? 'Réactiver la mesure' : 'Refuser la mesure'}
        </button>
      </div>
      <p>Le réglage ne suit pas d’un navigateur à l’autre : il faut le refaire sur un autre appareil, ou après avoir effacé les données du site.</p>
    </section>

    <section aria-labelledby="retention">
      <h2 id="retention">Durée de conservation</h2>
      <p>Les réponses en cache (statut des serveurs, profils, rendus de skin) restent entre une minute et une heure selon leur nature. Les compteurs de consultation et de « J’aime » restent tant que le site existe, sans adresse IP en clair.</p>
    </section>

    <section aria-labelledby="third-parties">
      <h2 id="third-parties">Services appelés</h2>
      <p>Pour afficher une fiche, le serveur de MCInfo appelle l’API de Mojang (pseudos, skins, capes officielles), OptiFine et LabyMod (capes), et interroge le serveur Minecraft demandé avec le protocole du jeu. Seule exception : pour afficher un skin en 3D, ton navigateur charge sa texture sur textures.minecraft.net, le serveur d’images de Mojang.</p>
    </section>

    <section aria-labelledby="rights">
      <h2 id="rights">Tes droits</h2>
      <p>Le RGPD te donne le droit d’obtenir une copie des données qui te concernent, de les faire corriger ou effacer, et de t’opposer à leur traitement. Écris à <a href="mailto:contact@ascencia.re">contact@ascencia.re</a> ; la demande est traitée dans le mois.</p>
    </section>
  </div>
</main>

<style>
  .optout {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--s3);
    margin: var(--s3) 0;
    padding: var(--s3) var(--s4);
  }

  .optout p {
    min-width: 0;
  }
</style>
