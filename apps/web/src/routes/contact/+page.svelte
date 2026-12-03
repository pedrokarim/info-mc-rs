<script lang="ts">
  import SEO from '$lib/components/SEO.svelte';
  import PageHeader from '$lib/components/ui/PageHeader.svelte';
  import CopyButton from '$lib/components/ui/CopyButton.svelte';
</script>

<SEO
  title="Contact"
  description="Écrire à l’équipe de MCInfo : signaler un bug, proposer une idée ou un partenariat, par e-mail ou sur Discord."
  canonical="/contact"
  breadcrumbs={[
    { name: 'Accueil', href: '/' },
    { name: 'Contact', href: '/contact' },
  ]}
/>

<main class="page">
  <PageHeader
    title="Contact"
    crumbs={[{ name: 'Accueil', href: '/' }, { name: 'Contact' }]}
    lead="Un bug, une idée, un serveur qui s’affiche mal : écris-nous par e-mail ou passe sur Discord."
  />

  <div class="legal">
    <section aria-labelledby="mail">
      <h2 id="mail">Par e-mail</h2>
      <div class="channel">
        <a class="btn btn-primary" href="mailto:contact@ascencia.re">Écrire à contact@ascencia.re</a>
        <CopyButton text="contact@ascencia.re" label="Copier l’adresse" />
      </div>
      <p>La réponse arrive en général sous 24 à 48 heures.</p>
    </section>

    <section aria-labelledby="discord">
      <h2 id="discord">Sur Discord</h2>
      <p>On y discute du site, on y signale les bugs et on y propose des idées. Pour une question courte, c’est le plus rapide.</p>
      <div class="channel">
        <a class="btn" href="https://discord.gg/rTd95UpUEb" target="_blank" rel="noopener noreferrer">Rejoindre le Discord</a>
      </div>
    </section>

    <section aria-labelledby="topics">
      <h2 id="topics">Pour aller plus vite</h2>
      <ul>
        <li>Pour un bug, donne l’URL de la page, ce que tu attendais et ce qui s’est passé.</li>
        <li>Pour un serveur mal affiché, donne son adresse exacte et l’édition (Java ou Bedrock).</li>
        <li>Pour un partenariat ou un accès à l’API au-delà de 100 requêtes par minute, écris par e-mail.</li>
        <li>Pour tes données personnelles, la marche à suivre est dans la <a href="/confidentialite">politique de confidentialité</a>.</li>
      </ul>
    </section>
  </div>
</main>

<style>
  .channel {
    display: flex;
    flex-wrap: wrap;
    gap: var(--s2);
  }

  .channel + p,
  p + .channel {
    margin-top: var(--s3);
  }
</style>
