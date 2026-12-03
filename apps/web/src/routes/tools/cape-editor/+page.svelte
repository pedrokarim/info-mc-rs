<script lang="ts">
  import ToolPage from '$lib/components/ToolPage.svelte';
  import CapeEditor from '$lib/components/editor/CapeEditor.svelte';
  import type { PageData } from './$types';

  let { data }: { data: PageData } = $props();
</script>

<ToolPage id="cape-editor">
  <CapeEditor apiBase={data.apiBase} />
</ToolPage>

