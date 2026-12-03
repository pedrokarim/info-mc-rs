<script lang="ts">
  /** Portrait carré encadré ; à défaut d'image, les initiales sur un fond creusé. */
  type Size = 'sm' | 'md' | 'lg';

  let { src = '', alt = '', size = 'md', fallback = '' }: { src?: string; alt?: string; size?: Size; fallback?: string } = $props();

  let imgError = $state(false);

  const sizes: Record<Size, number> = { sm: 28, md: 40, lg: 56 };
  const fontSizes: Record<Size, string> = { sm: '0.75rem', md: '0.95rem', lg: '1.2rem' };

  function initials(text: string): string {
    return text.slice(0, 2).toUpperCase();
  }
</script>

{#if src && !imgError}
  <img
    class="avatar avatar--{size}"
    {src}
    alt={alt || fallback}
    width={sizes[size]}
    height={sizes[size]}
    onerror={() => { imgError = true; }}
  />
{:else}
  <div
    class="avatar avatar--{size} avatar--fallback"
    style="font-size: {fontSizes[size]}"
    role="img"
    aria-label={alt || fallback}
  >
    {initials(fallback || alt || '?')}
  </div>
{/if}

<style>
  .avatar {
    flex-shrink: 0;
    border: 2px solid var(--edge);
    object-fit: cover;
  }

  .avatar--sm { width: 28px; height: 28px; }
  .avatar--md { width: 40px; height: 40px; }
  .avatar--lg { width: 56px; height: 56px; }

  .avatar--fallback {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    background: var(--sunken);
    box-shadow: var(--bevel-sunken);
    color: var(--ink-strong);
    font-family: var(--font-ui);
    font-weight: 700;
    line-height: 1;
  }
</style>
