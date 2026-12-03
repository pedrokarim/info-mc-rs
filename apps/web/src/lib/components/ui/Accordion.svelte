<script lang="ts">
  /** Sections repliables : un cadre, une ligne par section, chevron pixel tourné quand elle est ouverte. */
  import type { Snippet } from 'svelte';
  import Icon from './Icon.svelte';

  type AccordionItem = { label: string; value: string };

  let {
    items,
    multiple = false,
    children,
  }: {
    items: AccordionItem[];
    multiple?: boolean;
    children: Snippet<[{ value: string }]>;
  } = $props();

  let openItems = $state<Set<string>>(new Set());

  function toggle(value: string) {
    if (openItems.has(value)) {
      openItems.delete(value);
    } else {
      if (!multiple) openItems.clear();
      openItems.add(value);
    }
    openItems = new Set(openItems);
  }
</script>

<div class="accordion">
  {#each items as item}
    <div class="accordion-item" class:open={openItems.has(item.value)}>
      <button
        class="accordion-trigger"
        aria-expanded={openItems.has(item.value)}
        onclick={() => toggle(item.value)}
      >
        <span class="accordion-label">{item.label}</span>
        <span class="accordion-chevron"><Icon name="chevron-down" size={16} /></span>
      </button>
      {#if openItems.has(item.value)}
        <div class="accordion-content">
          {@render children({ value: item.value })}
        </div>
      {/if}
    </div>
  {/each}
</div>

<style>
  .accordion {
    display: grid;
    min-width: 0;
    border: 2px solid var(--edge);
    background: var(--panel);
  }

  .accordion-item + .accordion-item {
    border-top: 2px solid var(--divider);
  }

  .accordion-trigger {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s2);
    width: 100%;
    min-height: 40px;
    padding: var(--s2) var(--s3);
    border: 0;
    background: transparent;
    color: var(--ink-strong);
    font: 700 1rem/1.3 var(--font-ui);
    text-align: left;
    cursor: pointer;
    transition: background-color var(--ease);
  }

  .accordion-trigger:hover {
    background: var(--hover);
  }

  .accordion-trigger:focus-visible {
    outline-offset: -2px;
  }

  .accordion-label {
    min-width: 0;
  }

  .accordion-chevron {
    display: flex;
    flex: none;
    color: var(--muted);
  }

  .accordion-item.open .accordion-chevron {
    rotate: 180deg;
  }

  .accordion-content {
    min-width: 0;
    padding: 0 var(--s3) var(--s3);
    color: var(--ink);
  }
</style>
