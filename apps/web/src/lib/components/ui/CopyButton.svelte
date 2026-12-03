<script lang="ts">
  /** Copie un texte dans le presse-papiers et le confirme deux secondes dans le bouton. */
  import Icon from './Icon.svelte';

  interface Props {
    text: string;
    label?: string;
    /** Libellé lu par les lecteurs d'écran quand `label` est vide (bouton icône seule). */
    ariaLabel?: string;
    class?: string;
    /** Appelé une fois le texte écrit dans le presse-papiers, pas quand le navigateur refuse. */
    oncopied?: () => void;
  }

  let { text, label = 'Copier', ariaLabel, class: className = 'btn btn-sm', oncopied }: Props = $props();

  let copied = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;

  async function copy() {
    try {
      await navigator.clipboard.writeText(text);
      copied = true;
      oncopied?.();
      clearTimeout(timer);
      timer = setTimeout(() => (copied = false), 2000);
    } catch {
      copied = false;
    }
  }
</script>

<button type="button" class={className} onclick={copy} aria-label={label ? undefined : (ariaLabel ?? 'Copier')}>
  <Icon name={copied ? 'check' : 'copy'} size={16} />
  {#if label}<span>{copied ? 'Copié' : label}</span>{/if}
  <span class="sr-only" aria-live="polite">{copied ? 'Copié dans le presse-papiers' : ''}</span>
</button>
