<script lang="ts">
  import type { Edition } from '$lib/utils/motd';
  import Icon from './Icon.svelte';

  type FormatKey = 'bold' | 'italic' | 'underlined' | 'strikethrough' | 'obfuscated';

  let {
    edition = 'java',
    activeFormats = { bold: false, italic: false, underlined: false, strikethrough: false, obfuscated: false },
    ontoggle,
    onreset,
  }: {
    edition?: Edition;
    activeFormats?: Record<FormatKey, boolean>;
    ontoggle?: (format: FormatKey) => void;
    onreset?: () => void;
  } = $props();

  interface FormatDef {
    key: FormatKey;
    label: string;
    icon: string;
    iconStyle: string;
    javaOnly: boolean;
    code: string;
  }

  const formats: FormatDef[] = [
    { key: 'bold', label: 'Gras', icon: 'B', iconStyle: 'font-weight:900', javaOnly: false, code: '§l' },
    { key: 'italic', label: 'Italique', icon: 'I', iconStyle: 'font-style:italic', javaOnly: false, code: '§o' },
    { key: 'underlined', label: 'Souligné', icon: 'U', iconStyle: 'text-decoration:underline', javaOnly: true, code: '§n' },
    { key: 'strikethrough', label: 'Barré', icon: 'S', iconStyle: 'text-decoration:line-through', javaOnly: true, code: '§m' },
    { key: 'obfuscated', label: 'Obfusqué', icon: '?', iconStyle: 'opacity:0.7', javaOnly: false, code: '§k' },
  ];

  const visibleFormats = $derived(
    edition === 'bedrock'
      ? formats.filter((f) => !f.javaOnly)
      : formats,
  );
</script>

<div class="format-toolbar">
  <span class="label">Mise en forme</span>

  <div class="toolbar-row">
    <div class="seg" role="group" aria-label="Mise en forme">
      {#each visibleFormats as fmt (fmt.key)}
        <button
          type="button"
          class="btn btn-sm btn-icon"
          onclick={() => ontoggle?.(fmt.key)}
          aria-pressed={activeFormats[fmt.key]}
          aria-label={fmt.label}
          title="{fmt.label} ({fmt.code})"
        >
          <span style={fmt.iconStyle}>{fmt.icon}</span>
        </button>
      {/each}
    </div>

    <button
      type="button"
      class="btn btn-sm btn-icon"
      onclick={() => onreset?.()}
      aria-label="Réinitialiser le style"
      title="Réinitialiser le style (§r)"
    >
      <Icon name="reload" size={16} />
    </button>
  </div>
</div>

<style>
  .toolbar-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--s2);
  }
</style>
