<script lang="ts">
  import SEO from '$lib/components/SEO.svelte';
  import PageHeader from '$lib/components/ui/PageHeader.svelte';
</script>

<SEO
  title="Mentions légales"
  description="Mentions légales de MCInfo : éditeur, hébergeur, propriété intellectuelle et lien avec Mojang."
  canonical="/mentions-legales"
  breadcrumbs={[
    { name: 'Accueil', href: '/' },
    { name: 'Mentions légales', href: '/mentions-legales' },
  ]}
/>

<main class="page">
  <PageHeader
    title="Mentions légales"
    crumbs={[{ name: 'Accueil', href: '/' }, { name: 'Mentions légales' }]}
    lead="Qui édite mcinfo.ascencia.re, où le site est hébergé et à qui appartient son contenu."
  />

  <div class="legal">
    <section aria-labelledby="publisher">
      <h2 id="publisher">Éditeur</h2>
      <dl class="facts">
        <dt>Responsable</dt>
        <dd>Ahmed Karim (PedroKarim)</dd>
        <dt>Marque</dt>
        <dd><a href="https://ascencia.re/" target="_blank" rel="noopener noreferrer">Ascencia</a></dd>
        <dt>E-mail</dt>
        <dd><a href="mailto:contact@ascencia.re">contact@ascencia.re</a></dd>
        <dt>Site</dt>
        <dd>mcinfo.ascencia.re</dd>
      </dl>
    </section>

    <section aria-labelledby="host">
      <h2 id="host">Hébergeur</h2>
      <p>Contabo GmbH, Aschauer Str. 32a, 81549 Munich, Allemagne. Le site tourne sur un serveur privé virtuel loué chez eux. Pour toute demande sur l’hébergement, écris à <a href="mailto:contact@ascencia.re">contact@ascencia.re</a>.</p>
    </section>

    <section aria-labelledby="ip">
      <h2 id="ip">Propriété intellectuelle</h2>
      <p>Le code, les textes, les visuels et les logos du site appartiennent à Ascencia, sauf mention contraire. Les icônes et les visuels des outils ont été créés pour le projet ; les icônes d’interface viennent de Pixelarticons, sous licence MIT.</p>
      <p>Minecraft est une marque de Mojang Studios et de Microsoft. MCInfo n’est ni affilié à Mojang ni à Microsoft, et n’est pas approuvé par eux.</p>
      <p>Les données des serveurs, des skins et des joueurs viennent des API publiques de Mojang et du protocole réseau de Minecraft.</p>
    </section>

    <section aria-labelledby="data">
      <h2 id="data">Données personnelles</h2>
      <p>Ce que le site enregistre, combien de temps, et comment le refuser : voir la <a href="/confidentialite">politique de confidentialité</a>.</p>
    </section>
  </div>
</main>
