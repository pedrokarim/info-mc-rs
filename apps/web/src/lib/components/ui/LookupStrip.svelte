<script lang="ts">
  import SearchInputRow from '$lib/components/ui/SearchInputRow.svelte';
  import SectionHeading from '$lib/components/ui/SectionHeading.svelte';
  import TogglePills from '$lib/components/ui/TogglePills.svelte';

  export let heading = 'Recherche rapide';
  export let description = 'Entre une adresse ou un pseudo pour ouvrir la fiche détaillée.';
  export let action = 'Ouvrir la fiche';
  export let serverPlaceholder = 'play.hypixel.net ou 172.65.128.35:25565';
  export let playerPlaceholder = 'Notch, Dream ou UUID';

  let mode: 'server' | 'player' = 'server';
  let value = '';
  const modeOptions = [
    { label: 'Serveur', value: 'server' },
    { label: 'Joueur ou skin', value: 'player' }
  ];

  $: placeholder = mode === 'server' ? serverPlaceholder : playerPlaceholder;

  function submit(event: SubmitEvent) {
    event.preventDefault();
  }
</script>

<section class="tool-panel lookup">
  <SectionHeading title={heading} description={description} />

  <form class="lookup-form" onsubmit={submit}>
    <TogglePills options={modeOptions} bind:value={mode} name="lookup-mode" ariaLabel="Type de recherche" />
    <SearchInputRow bind:value={value} {placeholder} actionLabel={action} />
  </form>
</section>

<style>
  /* Le panneau espace déjà ses blocs de --s3 : le titre n'ajoute pas sa propre marge. */
  .lookup > :global(.section-head) {
    margin-bottom: 0;
  }

  .lookup-form {
    display: grid;
    justify-items: start;
    gap: var(--s3);
    min-width: 0;
  }

  .lookup-form > :global(.input-row) {
    width: 100%;
  }
</style>
