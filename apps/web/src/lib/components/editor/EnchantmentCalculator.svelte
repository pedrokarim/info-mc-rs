<script lang="ts">
  import CopyButton from '$lib/components/ui/CopyButton.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import { captureToolUsed } from '$lib/analytics';
  import {
    ITEM_CATEGORIES, ENCHANTMENTS, getCompatibleEnchants, isCompatible,
    calculateAnvilCost, optimizeOrder, toGiveCommand,
    type SelectedEnchant, type EnchantDef,
  } from '$lib/utils/enchantment';

  let selectedCategory = $state('sword');
  let selectedEnchants = $state<SelectedEnchant[]>([]);

  let compatible = $derived(getCompatibleEnchants(selectedCategory));
  let anvilResult = $derived(calculateAnvilCost(selectedEnchants));
  let optimized = $derived(optimizeOrder(selectedEnchants));
  let optimizedResult = $derived(calculateAnvilCost(optimized));
  let command = $derived(toGiveCommand(selectedCategory, selectedEnchants));

  function addEnchant(def: EnchantDef) {
    if (selectedEnchants.find(e => e.id === def.id)) return;
    if (!isCompatible(def.id, selectedEnchants)) return;
    selectedEnchants = [...selectedEnchants, { id: def.id, level: def.maxLevel }];
  }

  function removeEnchant(id: string) {
    selectedEnchants = selectedEnchants.filter(e => e.id !== id);
  }

  function setLevel(id: string, level: number) {
    selectedEnchants = selectedEnchants.map(e => e.id === id ? { ...e, level } : e);
  }

  function applyOptimalOrder() {
    selectedEnchants = optimized;
  }

  function changeCategory(cat: string) {
    selectedCategory = cat;
    selectedEnchants = [];
  }

  /** La copie elle-même est faite par CopyButton ; on ne garde ici que la mesure d'usage. */
  function trackCopy() {
    captureToolUsed('enchantment-calculator', {
      category: selectedCategory,
      enchants: selectedEnchants.length,
    });
  }

  function getDef(id: string): EnchantDef | undefined {
    return ENCHANTMENTS.find(e => e.id === id);
  }
</script>

<div class="tool-layout">
  <!-- Réglages : l'objet, puis les enchantements qu'il accepte -->
  <div class="column">
    <section class="tool-panel">
      <h3>Objet</h3>
      <div class="cat-grid">
        {#each ITEM_CATEGORIES as cat}
          <button
            type="button"
            class="btn btn-sm"
            aria-pressed={selectedCategory === cat.id}
            onclick={() => changeCategory(cat.id)}
          >{cat.label}</button>
        {/each}
      </div>
    </section>

    <section class="tool-panel">
      <h3>Enchantements disponibles</h3>
      <div class="ench-list">
        {#each compatible as def}
          {@const alreadyAdded = selectedEnchants.some(e => e.id === def.id)}
          {@const canAdd = !alreadyAdded && isCompatible(def.id, selectedEnchants)}
          <button
            type="button"
            class="btn btn-sm ench-item"
            aria-pressed={alreadyAdded}
            onclick={() => { if (canAdd) addEnchant(def); }}
            disabled={!canAdd}
          >
            <span class="ench-name">{def.label}</span>
            <span class="ench-max">max {def.maxLevel}</span>
          </button>
        {/each}
      </div>
    </section>
  </div>

  <!-- Résultat : la sélection, le coût sur l'enclume, la commande -->
  <div class="column">
    <section class="tool-panel">
      <h3>Enchantements choisis</h3>

      {#if selectedEnchants.length === 0}
        <p class="empty">Clique sur un enchantement à gauche pour l’ajouter.</p>
      {:else}
        <div class="selected-list">
          {#each selectedEnchants as ench}
            {@const def = getDef(ench.id)}
            {#if def}
              <div class="sel-item">
                <span class="sel-name">{def.label}</span>
                <div class="seg" role="group" aria-label="Niveau de {def.label}">
                  {#each Array(def.maxLevel) as _, lvl}
                    <button
                      type="button"
                      class="btn btn-sm lvl-btn"
                      aria-pressed={ench.level === lvl + 1}
                      onclick={() => setLevel(ench.id, lvl + 1)}
                    >{lvl + 1}</button>
                  {/each}
                </div>
                <button
                  type="button"
                  class="btn btn-sm btn-icon btn-danger"
                  aria-label="Retirer {def.label}"
                  onclick={() => removeEnchant(ench.id)}
                ><Icon name="close" size={16} /></button>
              </div>
            {/if}
          {/each}
        </div>
      {/if}
    </section>

    {#if selectedEnchants.length > 0}
      <section class="tool-panel">
        <div class="cost-header">
          <h3>Coût sur l’enclume, ordre actuel</h3>
          <span class="cost-total" class:too-expensive={anvilResult.tooExpensive}>
            {anvilResult.totalCost} niveaux
          </span>
        </div>
        {#if anvilResult.tooExpensive}
          <span class="status" style="color: var(--bad)">Trop cher !</span>
        {/if}
        <ol class="step-list">
          {#each anvilResult.steps as step, i}
            <li class="step-item" class:too-expensive={step.tooExpensive}>
              <span class="step-num">{i + 1}.</span>
              <span class="step-label">{step.label}</span>
              <span class="step-cost">{step.stepCost} <span class="step-unit">niv.</span></span>
              {#if step.tooExpensive}
                <span class="too-exp-icon" title="Dépasse 39 niveaux !">
                  <Icon name="warning" size={16} />
                  <span class="sr-only">Dépasse 39 niveaux !</span>
                </span>
              {/if}
            </li>
          {/each}
        </ol>
      </section>

      {#if selectedEnchants.length > 1}
        <section class="tool-panel">
          <div class="cost-header">
            <h3>Ordre optimal</h3>
            <span class="cost-total" class:too-expensive={optimizedResult.tooExpensive}>
              {optimizedResult.totalCost} niveaux
            </span>
          </div>
          <ol class="step-list">
            {#each optimizedResult.steps as step, i}
              <li class="step-item" class:too-expensive={step.tooExpensive}>
                <span class="step-num">{i + 1}.</span>
                <span class="step-label">{step.label}</span>
                <span class="step-cost">{step.stepCost} <span class="step-unit">niv.</span></span>
              </li>
            {/each}
          </ol>
          {#if anvilResult.totalCost !== optimizedResult.totalCost}
            <p class="savings">
              Économie : {anvilResult.totalCost - optimizedResult.totalCost} niveaux
            </p>
          {/if}
          <div>
            <button type="button" class="btn btn-primary" onclick={applyOptimalOrder}>Appliquer cet ordre</button>
          </div>
        </section>
      {/if}

      <section class="tool-panel">
        <div class="command-head">
          <h3>Commande</h3>
          <CopyButton text={command} label="Copier la commande" oncopied={trackCopy} />
        </div>
        <pre class="code-box">{command}</pre>
      </section>
    {/if}
  </div>
</div>

<style>
  /* Panneau → panneau : --s4. */
  .column {
    display: grid;
    gap: var(--s4);
    align-content: start;
    min-width: 0;
  }

  .cat-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--s2);
  }

  .ench-list {
    display: grid;
    gap: var(--s1);
    max-height: 400px;
    overflow-y: auto;
  }

  /* Les noms longs (« Protection contre les explosions ») passent à la ligne. */
  .ench-item {
    justify-content: space-between;
    min-width: 0;
    padding-block: var(--s1);
    text-align: left;
    white-space: normal;
  }

  .ench-name {
    min-width: 0;
    line-height: 1.3;
  }

  .ench-max {
    flex: none;
    color: var(--muted);
    font-weight: 400;
  }

  .empty {
    color: var(--muted);
  }

  .selected-list {
    display: grid;
    gap: var(--s2);
  }

  .sel-item {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--s2);
    min-width: 0;
  }

  .sel-name {
    flex: 1 1 160px;
    min-width: 0;
    color: var(--ink-strong);
    font-weight: 700;
  }

  .lvl-btn {
    width: 32px;
    padding: 0;
  }

  .cost-header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--s2);
  }

  .cost-header h3 {
    min-width: 0;
  }

  .cost-total {
    color: var(--ink-strong);
    font-weight: 700;
    font-variant-numeric: tabular-nums;
  }

  .cost-total.too-expensive {
    color: var(--bad);
  }

  .step-list {
    display: grid;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .step-item {
    display: flex;
    align-items: center;
    gap: var(--s2);
    min-width: 0;
    padding: var(--s2) 0;
    border-bottom: 2px solid var(--divider);
    font-size: 0.9rem;
  }

  .step-item.too-expensive {
    color: var(--bad);
  }

  .step-num {
    flex: none;
    width: var(--s4);
    color: var(--muted);
    font-weight: 700;
    font-variant-numeric: tabular-nums;
  }

  .step-label {
    flex: 1;
    min-width: 0;
    color: var(--ink-strong);
  }

  .step-cost {
    flex: none;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
  }

  .step-unit {
    color: var(--muted);
    font-size: 0.8rem;
    font-weight: 400;
  }

  .too-exp-icon {
    display: inline-flex;
    color: var(--bad);
  }

  .savings {
    color: var(--ok);
    font-weight: 700;
  }

  .command-head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--s2);
  }
</style>
