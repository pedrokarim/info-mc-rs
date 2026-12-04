<script lang="ts" module>
  export type SelectOption<T extends string = string> = { label: string; value: T; disabled?: boolean };
</script>

<script lang="ts" generics="T extends string">
  /**
   * Liste déroulante du site, à la place du <select> natif dont la liste suit le système
   * (surlignage bleu de Windows, flèche mal placée). Le bouton a le relief et les hauteurs de
   * `.btn` ; la liste est dessinée comme un panneau du jeu.
   *
   * Accessibilité : motif « combobox sans saisie » de l'ARIA APG. Le focus reste sur le bouton,
   * l'option active passe par aria-activedescendant. Clavier : flèches, Début, Fin, Page
   * précédente et suivante, Entrée ou Espace, Échap, Tab, et la première lettre d'une option.
   *
   * La liste est rattachée à <body> et placée en position fixe : un panneau qui défile ou une
   * fenêtre (Modal) ne la coupent pas. Elle s'ouvre vers le haut quand la place manque en bas
   * et reste dans l'écran sur les deux axes.
   */
  import { onDestroy, tick } from 'svelte';
  import Icon from './Icon.svelte';

  let {
    options,
    value = $bindable(''),
    label = '',
    inline = false,
    ariaLabel = '',
    placeholder = 'Choisir…',
    size = 'md',
    disabled = false,
    onchange,
  }: {
    options: SelectOption<T>[];
    value?: T | '';
    /** Étiquette visible, au-dessus du bouton, ou à sa gauche avec `inline`. */
    label?: string;
    inline?: boolean;
    /** Nom accessible quand il n'y a pas d'étiquette visible. */
    ariaLabel?: string;
    placeholder?: string;
    /** `md` : 40 px de haut, comme `.btn` ; `sm` : 32 px, comme `.btn-sm`. */
    size?: 'md' | 'sm';
    disabled?: boolean;
    onchange?: (value: T) => void;
  } = $props();

  const id = $props.id();
  const labelId = `${id}-label`;
  const listId = `${id}-list`;
  const optionId = (i: number) => `${id}-opt-${i}`;

  const GAP = 4;
  const MARGIN = 8;
  const MAX_HEIGHT = 320;

  let trigger: HTMLButtonElement | undefined = $state();
  let list: HTMLUListElement | undefined = $state();
  let open = $state(false);
  let active = $state(-1);
  let placement = $state({ top: 0, left: 0, minWidth: 0, maxHeight: MAX_HEIGHT, up: false });

  const selectedIndex = $derived(options.findIndex((o) => o.value === value));
  const current = $derived(selectedIndex >= 0 ? options[selectedIndex] : undefined);

  /** Rattache la liste à <body>, hors de tout parent qui couperait son contenu. */
  function portal(node: HTMLElement) {
    document.body.appendChild(node);
    return { destroy: () => node.remove() };
  }

  function enabledFrom(start: number, step: 1 | -1): number {
    for (let i = start; i >= 0 && i < options.length; i += step) {
      if (!options[i].disabled) return i;
    }
    return -1;
  }

  const first = () => enabledFrom(0, 1);
  const last = () => enabledFrom(options.length - 1, -1);

  function move(step: 1 | -1, by = 1) {
    let target = active < 0 ? (step === 1 ? first() : last()) : active;
    for (let n = 0; n < by; n++) {
      const next = enabledFrom(target + step, step);
      if (next < 0) break;
      target = next;
    }
    setActive(target);
  }

  function setActive(i: number) {
    if (i < 0) return;
    active = i;
    list?.querySelector(`#${CSS.escape(optionId(i))}`)?.scrollIntoView({ block: 'nearest' });
  }

  async function place() {
    if (!trigger) return;
    const r = trigger.getBoundingClientRect();
    const below = window.innerHeight - r.bottom - GAP - MARGIN;
    const above = r.top - GAP - MARGIN;
    const wanted = Math.min(MAX_HEIGHT, list?.scrollHeight ?? MAX_HEIGHT);
    const up = below < wanted && above > below;
    const maxHeight = Math.max(96, Math.min(MAX_HEIGHT, up ? above : below));
    placement = { top: up ? r.top - GAP : r.bottom + GAP, left: r.left, minWidth: r.width, maxHeight, up };
    await tick();
    if (!list) return;
    // Bornée à l'écran : une liste plus large que son bouton ne dépasse pas à droite.
    const width = list.offsetWidth;
    const left = Math.min(r.left, window.innerWidth - MARGIN - width);
    placement = { ...placement, left: Math.max(MARGIN, left) };
  }

  async function show(at = selectedIndex >= 0 ? selectedIndex : first()) {
    if (disabled || open) return;
    open = true;
    active = at;
    await tick();
    await place();
    setActive(at);
    window.addEventListener('resize', place);
    window.addEventListener('scroll', place, true);
    document.addEventListener('pointerdown', onOutside, true);
  }

  function hide() {
    if (!open) return;
    open = false;
    window.removeEventListener('resize', place);
    window.removeEventListener('scroll', place, true);
    document.removeEventListener('pointerdown', onOutside, true);
  }

  function choose(i: number) {
    const option = options[i];
    if (!option || option.disabled) return;
    hide();
    trigger?.focus();
    if (option.value === value) return;
    value = option.value;
    onchange?.(option.value);
  }

  function onOutside(e: PointerEvent) {
    const target = e.target as Node;
    if (trigger?.contains(target) || list?.contains(target)) return;
    hide();
  }

  // Saisie d'une lettre : va à l'option qui commence par ce qu'on a tapé dans la demi-seconde.
  let typed = '';
  let typedTimer: ReturnType<typeof setTimeout> | undefined;
  const fold = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();

  function typeAhead(char: string) {
    clearTimeout(typedTimer);
    typed += fold(char);
    typedTimer = setTimeout(() => (typed = ''), 500);
    const from = active < 0 ? 0 : active;
    const order = [...options.keys()].map((k) => (from + (typed.length === 1 ? 1 : 0) + k) % options.length);
    const hit = order.find((i) => !options[i].disabled && fold(options[i].label).startsWith(typed));
    if (hit === undefined) return;
    if (open) setActive(hit);
    else choose(hit);
  }

  function onKeydown(e: KeyboardEvent) {
    if (disabled) return;
    if (!open) {
      switch (e.key) {
        case 'ArrowDown':
        case 'ArrowUp':
        case 'Enter':
        case ' ':
          e.preventDefault();
          show();
          return;
        case 'Home':
          e.preventDefault();
          show(first());
          return;
        case 'End':
          e.preventDefault();
          show(last());
          return;
      }
    } else {
      switch (e.key) {
        case 'ArrowDown':
          e.preventDefault();
          if (e.altKey) choose(active);
          else move(1);
          return;
        case 'ArrowUp':
          e.preventDefault();
          if (e.altKey) choose(active);
          else move(-1);
          return;
        case 'PageDown':
          e.preventDefault();
          move(1, 10);
          return;
        case 'PageUp':
          e.preventDefault();
          move(-1, 10);
          return;
        case 'Home':
          e.preventDefault();
          setActive(first());
          return;
        case 'End':
          e.preventDefault();
          setActive(last());
          return;
        case 'Enter':
        case ' ':
          e.preventDefault();
          choose(active);
          return;
        case 'Escape':
          e.preventDefault();
          // Échap ferme la liste, pas la fenêtre qui la contient.
          e.stopPropagation();
          hide();
          return;
        case 'Tab':
          choose(active);
          return;
      }
    }
    if (e.key.length === 1 && !e.ctrlKey && !e.metaKey && !e.altKey && e.key !== ' ') {
      typeAhead(e.key);
    }
  }

  onDestroy(() => {
    hide();
    clearTimeout(typedTimer);
  });
</script>

<div class="select" class:inline>
  {#if label}
    <span class="label" id={labelId}>{label}</span>
  {/if}
  <button
    bind:this={trigger}
    type="button"
    class="btn trigger"
    class:btn-sm={size === 'sm'}
    role="combobox"
    aria-haspopup="listbox"
    aria-expanded={open}
    aria-controls={listId}
    aria-activedescendant={open && active >= 0 ? optionId(active) : undefined}
    aria-labelledby={label ? labelId : undefined}
    aria-label={label ? undefined : ariaLabel || undefined}
    title={current?.label}
    {disabled}
    onclick={() => (open ? hide() : show())}
    onkeydown={onKeydown}
  >
    <span class="value" class:placeholder={!current}>{current?.label ?? placeholder}</span>
    <Icon name={open ? 'chevron-up' : 'chevron-down'} size={size === 'sm' ? 16 : 20} />
  </button>
</div>

{#if open}
  <ul
    bind:this={list}
    use:portal
    id={listId}
    class="select-list"
    class:sm={size === 'sm'}
    role="listbox"
    aria-labelledby={label ? labelId : undefined}
    aria-label={label ? undefined : ariaLabel || undefined}
    style:top="{placement.up ? 'auto' : `${placement.top}px`}"
    style:bottom={placement.up ? `${window.innerHeight - placement.top}px` : 'auto'}
    style:left="{placement.left}px"
    style:min-width="{placement.minWidth}px"
    style:max-height="{placement.maxHeight}px"
  >
    {#each options as option, i (option.value)}
      <!-- Le focus reste sur le bouton : les options se choisissent au clavier depuis lui. -->
      <!-- svelte-ignore a11y_click_events_have_key_events -->
      <li
        id={optionId(i)}
        role="option"
        aria-selected={i === selectedIndex}
        aria-disabled={option.disabled || undefined}
        class:active={i === active}
        onpointerenter={() => !option.disabled && (active = i)}
        onpointerdown={(e) => e.preventDefault()}
        onclick={() => choose(i)}
      >
        <span class="mark">{#if i === selectedIndex}<Icon name="check" size={16} />{/if}</span>
        <span class="text">{option.label}</span>
      </li>
    {/each}
  </ul>
{/if}

<style>
  .select {
    display: grid;
    gap: var(--s2);
    min-width: 0;
  }

  .select.inline {
    display: inline-flex;
    align-items: center;
    gap: var(--s2);
  }

  .select .label {
    margin: 0;
  }

  .select.inline .label {
    font-weight: 400;
    white-space: nowrap;
  }

  /* L'écart vient du `gap` : la marge globale de `.label + *` le doublerait. */
  .select > .trigger {
    margin: 0;
  }

  .trigger {
    justify-content: space-between;
    width: 100%;
    min-width: 0;
    padding-right: var(--s2);
    text-align: left;
  }

  .select.inline .trigger {
    width: auto;
  }

  .value {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .value.placeholder {
    color: var(--muted);
    font-weight: 400;
  }

  .select-list {
    position: fixed;
    z-index: 1100;
    max-width: calc(100vw - 16px);
    margin: 0;
    padding: var(--s1);
    overflow-x: hidden;
    overflow-y: auto;
    overscroll-behavior: contain;
    list-style: none;
    background: var(--panel);
    border: 2px solid var(--edge);
    box-shadow: var(--bevel-panel), 0 8px 0 rgb(0 0 0 / 0.3);
    color: var(--ink);
    font: 400 0.95rem/1.3 var(--font-ui);
  }

  .select-list.sm {
    font-size: 0.88rem;
  }

  .select-list li {
    display: grid;
    grid-template-columns: 16px minmax(0, 1fr);
    align-items: center;
    gap: var(--s2);
    min-height: 36px;
    padding: var(--s1) var(--s3) var(--s1) var(--s2);
    cursor: pointer;
    user-select: none;
  }

  .select-list.sm li {
    min-height: 32px;
  }

  .select-list li.active {
    background: var(--btn);
    color: var(--btn-ink);
  }

  .select-list li[aria-selected='true'] {
    color: var(--accent);
    font-weight: 700;
  }

  .select-list li[aria-disabled='true'] {
    color: var(--faint);
    cursor: not-allowed;
  }

  .mark {
    display: grid;
    place-items: center;
  }

  .text {
    min-width: 0;
    overflow-wrap: anywhere;
  }
</style>
