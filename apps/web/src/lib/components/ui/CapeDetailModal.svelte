<script lang="ts">
  import Modal from './Modal.svelte';
  import SkinViewer3D from './SkinViewer3D.svelte';
  import Icon from './Icon.svelte';
  import { CATEGORY_LABELS, RARITY_CONFIG, capeRarity, formatReleaseDate, formatUsers } from '$lib/data/capes-catalog';
  import type { CapeInfo } from '$lib/data/capes-catalog';

  let {
    cape = $bindable<CapeInfo | null>(null),
  }: {
    cape?: CapeInfo | null;
  } = $props();

  let backEquipment = $state<'cape' | 'elytra'>('cape');

  // La fenêtre suit la cape choisie ; la fermer remet la sélection à zéro.
  let open = $state(false);
  $effect(() => {
    open = cape !== null;
  });

  const rarity = $derived(cape ? RARITY_CONFIG[capeRarity(cape)] : null);
</script>

<Modal bind:open title={cape?.name ?? ''} width={760} onclose={() => (cape = null)}>
  {#if cape && rarity}
    <div class="layout">
      <div class="viewer">
        <div class="stage sunken">
          {#key cape.id}
            <SkinViewer3D
              skinUrl="/images/skins/PedroKarim64.png"
              capeUrl="/images/skins/capes/{cape.file}"
              {backEquipment}
              width={260}
              height={340}
              autoRotate={false}
              paused={true}
              initialAngle={210}
            />
          {/key}
        </div>
        <div class="seg" role="group" aria-label="Dans le dos">
          <button class="btn btn-sm" type="button" aria-pressed={backEquipment === 'cape'} onclick={() => (backEquipment = 'cape')}>Cape</button>
          <button class="btn btn-sm" type="button" aria-pressed={backEquipment === 'elytra'} onclick={() => (backEquipment = 'elytra')}>Élytres</button>
        </div>
      </div>

      <div class="info">
        <dl class="facts">
          <dt>Rareté</dt>
          <dd><span class="status" style="color: {rarity.color}">{rarity.label}</span></dd>
          <dt>Sortie</dt>
          <dd>{formatReleaseDate(cape.releasedAt)}</dd>
          <dt>Catégorie</dt>
          <dd>{CATEGORY_LABELS[cape.category]}</dd>
          <dt>Portée par</dt>
          <dd>
            <a class="link" href="https://namemc.com/cape/{cape.namemcId}" target="_blank" rel="noopener noreferrer">{formatUsers(cape.users)} sur NameMC</a>
          </dd>
        </dl>
        <p class="desc">{cape.descriptionLong}</p>
        <div class="actions">
          <a class="btn btn-primary" href="/tools/cape-editor"><Icon name="sliders" size={16} />Dessiner une cape</a>
          <a class="btn" href="/images/skins/capes/{cape.file}" download="{cape.id}.png"><Icon name="download" size={16} />Télécharger la texture</a>
        </div>
      </div>
    </div>
  {/if}
</Modal>

<style>
  .layout {
    display: grid;
    grid-template-columns: 280px minmax(0, 1fr);
    gap: var(--s4);
    align-items: start;
  }

  .viewer {
    display: grid;
    justify-items: center;
    gap: var(--s2);
  }

  .stage {
    display: grid;
    place-items: center;
    width: 100%;
    min-height: 360px;
  }

  .info {
    display: grid;
    gap: var(--s3);
    min-width: 0;
  }

  .desc {
    color: var(--muted);
    line-height: 1.55;
  }

  .actions {
    display: grid;
    gap: var(--s2);
  }

  @media (max-width: 640px) {
    .layout {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
