<script lang="ts">
  import ToolPage from '$lib/components/ToolPage.svelte';
  import SkinEditor from '$lib/components/editor/SkinEditor.svelte';
  import type { PageData } from './$types';

  let { data }: { data: PageData } = $props();
</script>

<ToolPage id="skin-editor">
  <SkinEditor apiBase={data.apiBase} />
</ToolPage>

