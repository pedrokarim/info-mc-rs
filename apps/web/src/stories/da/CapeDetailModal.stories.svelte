<script module lang="ts">
  import { defineMeta } from '@storybook/addon-svelte-csf';
  import CapeDetailModal from '$lib/components/ui/CapeDetailModal.svelte';
  import { CAPES_CATALOG } from '$lib/data/capes-catalog';

  const { Story } = defineMeta({
    title: 'DA/Overlay/CapeDetailModal',
    component: CapeDetailModal,
    tags: ['autodocs'],
    parameters: { layout: 'fullscreen' },
  });
</script>

<Story name="Legendary Cape">
  <CapeDetailModal cape={CAPES_CATALOG.find((c) => c.id === 'minecon-2011')!} />
</Story>
