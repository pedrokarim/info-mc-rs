<script module lang="ts">
  import { defineMeta } from '@storybook/addon-svelte-csf';
  import CapeCard from '$lib/components/ui/CapeCard.svelte';
  import { CAPES_CATALOG } from '$lib/data/capes-catalog';

  const byId = (id: string) => CAPES_CATALOG.find((c) => c.id === id)!;

  const { Story } = defineMeta({
    title: 'DA/Content/CapeCard',
    component: CapeCard,
    tags: ['autodocs'],
    parameters: { layout: 'centered' },
  });
</script>

<Story name="Legendary">
  <div style="width: 240px;">
    <CapeCard cape={byId('mojang')} />
  </div>
</Story>

<Story name="Uncommon">
  <div style="width: 240px;">
    <CapeCard cape={byId('aurora')} />
  </div>
</Story>

<Story name="Common">
  <div style="width: 240px;">
    <CapeCard cape={byId('migrator')} />
  </div>
</Story>

<Story name="Rendu 3D">
  <div style="width: 240px;">
    <CapeCard cape={byId('minecon-2016')} view="3d" />
  </div>
</Story>
