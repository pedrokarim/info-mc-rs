<script lang="ts">
  import CopyButton from '$lib/components/ui/CopyButton.svelte';
  import Input from '$lib/components/ui/Input.svelte';
  import { captureToolUsed } from '$lib/analytics';
  import {
    COMMANDS, ITEMS, BLOCKS, ENTITIES, PARTICLES, EFFECTS,
    GAMEMODES, WEATHER_TYPES, TIME_PRESETS, TARGETS,
    SETBLOCK_MODES, FILL_MODES, fuzzyFilter,
    buildGive, buildSummon, buildSetblock, buildFill,
    buildParticle, buildEffect, buildTp, buildGamemode,
    buildTime, buildWeather,
    type CommandId,
  } from '$lib/utils/command-generator';

  let activeCmd = $state<CommandId>('give');

  // ── Per-command state ──
  let give = $state({ target: '@p', item: 'diamond_sword', count: '1' });
  let summon = $state({ entity: 'zombie', x: '~', y: '~', z: '~' });
  let setblock = $state({ x: '~', y: '~', z: '~', block: 'stone', mode: 'replace' });
  let fill = $state({ x1: '~', y1: '~', z1: '~', x2: '~', y2: '~10', z2: '~10', block: 'stone', mode: 'replace' });
  let particle = $state({ name: 'flame', x: '~', y: '~1', z: '~', dx: '0.5', dy: '0.5', dz: '0.5', speed: '0', count: '10' });
  let effect = $state({ target: '@p', effect: 'speed', duration: '30', amplifier: '0' });
  let tp = $state({ target: '@p', x: '0', y: '100', z: '0' });
  let gamemode = $state({ mode: 'creative', target: '@p' });
  let time = $state({ value: 'day' });
  let weather = $state({ type: 'clear', duration: '' });

  // ── Search state ──
  let itemSearch = $state('');
  let blockSearch = $state('');
  let entitySearch = $state('');
  let particleSearch = $state('');
  let effectSearch = $state('');

  // ── Derived ──
  let command = $derived.by(() => {
    switch (activeCmd) {
      case 'give': return buildGive(give);
      case 'summon': return buildSummon(summon);
      case 'setblock': return buildSetblock(setblock);
      case 'fill': return buildFill(fill);
      case 'particle': return buildParticle(particle);
      case 'effect': return buildEffect(effect);
      case 'tp': return buildTp(tp);
      case 'gamemode': return buildGamemode(gamemode);
      case 'time': return buildTime(time);
      case 'weather': return buildWeather(weather);
    }
  });

  let filteredItems = $derived(fuzzyFilter(ITEMS, itemSearch));
  let filteredBlocks = $derived(fuzzyFilter(BLOCKS, blockSearch));
  let filteredEntities = $derived(fuzzyFilter(ENTITIES, entitySearch));
  let filteredParticles = $derived(fuzzyFilter(PARTICLES, particleSearch));
  let filteredEffects = $derived(fuzzyFilter(EFFECTS, effectSearch));

  let cmdDef = $derived(COMMANDS.find(c => c.id === activeCmd)!);

  /** La copie est faite par CopyButton ; on ne garde ici que la mesure d'usage. */
  function trackCopy() {
    // `command` porte la sous-commande choisie, pas la commande
    // construite : celle-ci contient des coordonnées et des noms saisis
    // à la main, qui n'ont rien à faire dans un événement.
    captureToolUsed('command-generator', { command: activeCmd });
  }
</script>

<div class="cmd-root">
  <!-- Choix de la commande -->
  <div class="seg choices" role="group" aria-label="Commande">
    {#each COMMANDS as cmd}
      <button type="button" class="btn" aria-pressed={activeCmd === cmd.id} onclick={() => { activeCmd = cmd.id; }}>
        {cmd.label}
      </button>
    {/each}
  </div>

  <div class="tool-layout">
    <!-- Réglages de la commande -->
    <section class="tool-panel">
      <div class="fields">
        {#if activeCmd === 'give'}
          <div class="field-group">
            <span class="label">Cible</span>
            <div class="seg choices" role="group">
              {#each TARGETS as t}
                <button type="button" class="btn btn-sm" aria-pressed={give.target === t} onclick={() => { give.target = t; }}>{t}</button>
              {/each}
            </div>
          </div>
          <div class="field-group">
            <span class="label">Item</span>
            <input class="input" type="search" placeholder="Rechercher…" aria-label="Rechercher" bind:value={itemSearch} />
            <div class="id-grid sunken">
              {#each filteredItems as item}
                <button type="button" class="btn btn-sm" aria-pressed={give.item === item} onclick={() => { give.item = item; }}>{item}</button>
              {/each}
            </div>
          </div>
          <Input label="Quantité" type="number" bind:value={give.count} />

        {:else if activeCmd === 'summon'}
          <div class="field-group">
            <span class="label">Entité</span>
            <input class="input" type="search" placeholder="Rechercher…" aria-label="Rechercher" bind:value={entitySearch} />
            <div class="id-grid sunken">
              {#each filteredEntities as ent}
                <button type="button" class="btn btn-sm" aria-pressed={summon.entity === ent} onclick={() => { summon.entity = ent; }}>{ent}</button>
              {/each}
            </div>
          </div>
          <div class="coord-row">
            <Input label="X" bind:value={summon.x} placeholder="~" />
            <Input label="Y" bind:value={summon.y} placeholder="~" />
            <Input label="Z" bind:value={summon.z} placeholder="~" />
          </div>

        {:else if activeCmd === 'setblock'}
          <div class="coord-row">
            <Input label="X" bind:value={setblock.x} placeholder="~" />
            <Input label="Y" bind:value={setblock.y} placeholder="~" />
            <Input label="Z" bind:value={setblock.z} placeholder="~" />
          </div>
          <div class="field-group">
            <span class="label">Bloc</span>
            <input class="input" type="search" placeholder="Rechercher…" aria-label="Rechercher" bind:value={blockSearch} />
            <div class="id-grid sunken">
              {#each filteredBlocks as b}
                <button type="button" class="btn btn-sm" aria-pressed={setblock.block === b} onclick={() => { setblock.block = b; }}>{b}</button>
              {/each}
            </div>
          </div>
          <div class="field-group">
            <span class="label">Mode</span>
            <div class="seg choices" role="group">
              {#each SETBLOCK_MODES as m}
                <button type="button" class="btn btn-sm" aria-pressed={setblock.mode === m} onclick={() => { setblock.mode = m; }}>{m}</button>
              {/each}
            </div>
          </div>

        {:else if activeCmd === 'fill'}
          <div class="field-group">
            <span class="label">Coin 1</span>
            <div class="coord-row">
              <Input label="X" bind:value={fill.x1} placeholder="~" />
              <Input label="Y" bind:value={fill.y1} placeholder="~" />
              <Input label="Z" bind:value={fill.z1} placeholder="~" />
            </div>
          </div>
          <div class="field-group">
            <span class="label">Coin 2</span>
            <div class="coord-row">
              <Input label="X" bind:value={fill.x2} placeholder="~" />
              <Input label="Y" bind:value={fill.y2} placeholder="~" />
              <Input label="Z" bind:value={fill.z2} placeholder="~" />
            </div>
          </div>
          <div class="field-group">
            <span class="label">Bloc</span>
            <input class="input" type="search" placeholder="Rechercher…" aria-label="Rechercher" bind:value={blockSearch} />
            <div class="id-grid sunken">
              {#each filteredBlocks as b}
                <button type="button" class="btn btn-sm" aria-pressed={fill.block === b} onclick={() => { fill.block = b; }}>{b}</button>
              {/each}
            </div>
          </div>
          <div class="field-group">
            <span class="label">Mode</span>
            <div class="seg choices" role="group">
              {#each FILL_MODES as m}
                <button type="button" class="btn btn-sm" aria-pressed={fill.mode === m} onclick={() => { fill.mode = m; }}>{m}</button>
              {/each}
            </div>
          </div>

        {:else if activeCmd === 'particle'}
          <div class="field-group">
            <span class="label">Particule</span>
            <input class="input" type="search" placeholder="Rechercher…" aria-label="Rechercher" bind:value={particleSearch} />
            <div class="id-grid sunken">
              {#each filteredParticles as p}
                <button type="button" class="btn btn-sm" aria-pressed={particle.name === p} onclick={() => { particle.name = p; }}>{p}</button>
              {/each}
            </div>
          </div>
          <div class="field-group">
            <span class="label">Position</span>
            <div class="coord-row">
              <Input label="X" bind:value={particle.x} placeholder="~" />
              <Input label="Y" bind:value={particle.y} placeholder="~" />
              <Input label="Z" bind:value={particle.z} placeholder="~" />
            </div>
          </div>
          <div class="field-group">
            <span class="label">Delta (zone)</span>
            <div class="coord-row">
              <Input label="dX" bind:value={particle.dx} placeholder="0" />
              <Input label="dY" bind:value={particle.dy} placeholder="0" />
              <Input label="dZ" bind:value={particle.dz} placeholder="0" />
            </div>
          </div>
          <div class="coord-row">
            <Input label="Vitesse" bind:value={particle.speed} placeholder="0" />
            <Input label="Nombre" bind:value={particle.count} placeholder="1" />
          </div>

        {:else if activeCmd === 'effect'}
          <div class="field-group">
            <span class="label">Cible</span>
            <div class="seg choices" role="group">
              {#each TARGETS as t}
                <button type="button" class="btn btn-sm" aria-pressed={effect.target === t} onclick={() => { effect.target = t; }}>{t}</button>
              {/each}
            </div>
          </div>
          <div class="field-group">
            <span class="label">Effet</span>
            <input class="input" type="search" placeholder="Rechercher…" aria-label="Rechercher" bind:value={effectSearch} />
            <div class="id-grid sunken">
              {#each filteredEffects as e}
                <button type="button" class="btn btn-sm" aria-pressed={effect.effect === e} onclick={() => { effect.effect = e; }}>{e}</button>
              {/each}
            </div>
          </div>
          <div class="coord-row">
            <Input label="Durée (s)" bind:value={effect.duration} placeholder="30" />
            <Input label="Amplificateur" bind:value={effect.amplifier} placeholder="0" />
          </div>

        {:else if activeCmd === 'tp'}
          <div class="field-group">
            <span class="label">Cible</span>
            <div class="seg choices" role="group">
              {#each TARGETS as t}
                <button type="button" class="btn btn-sm" aria-pressed={tp.target === t} onclick={() => { tp.target = t; }}>{t}</button>
              {/each}
            </div>
          </div>
          <div class="coord-row">
            <Input label="X" bind:value={tp.x} placeholder="0" />
            <Input label="Y" bind:value={tp.y} placeholder="100" />
            <Input label="Z" bind:value={tp.z} placeholder="0" />
          </div>

        {:else if activeCmd === 'gamemode'}
          <div class="field-group">
            <span class="label">Mode</span>
            <div class="seg choices" role="group">
              {#each GAMEMODES as m}
                <button type="button" class="btn btn-sm" aria-pressed={gamemode.mode === m} onclick={() => { gamemode.mode = m; }}>{m}</button>
              {/each}
            </div>
          </div>
          <div class="field-group">
            <span class="label">Cible</span>
            <div class="seg choices" role="group">
              {#each TARGETS as t}
                <button type="button" class="btn btn-sm" aria-pressed={gamemode.target === t} onclick={() => { gamemode.target = t; }}>{t}</button>
              {/each}
            </div>
          </div>

        {:else if activeCmd === 'time'}
          <div class="field-group">
            <span class="label">Heure</span>
            <div class="seg choices" role="group">
              {#each TIME_PRESETS as tp}
                <button type="button" class="btn btn-sm" aria-pressed={time.value === tp.value} onclick={() => { time.value = tp.value; }}>{tp.label}</button>
              {/each}
            </div>
            <Input label="Valeur personnalisée" bind:value={time.value} placeholder="day" />
          </div>

        {:else if activeCmd === 'weather'}
          <div class="field-group">
            <span class="label">Type</span>
            <div class="seg choices" role="group">
              {#each WEATHER_TYPES as w}
                <button type="button" class="btn btn-sm" aria-pressed={weather.type === w} onclick={() => { weather.type = w; }}>{w}</button>
              {/each}
            </div>
          </div>
          <Input label="Durée (s, optionnel)" bind:value={weather.duration} placeholder="" />
        {/if}
      </div>
    </section>

    <!-- Commande générée -->
    <section class="tool-panel">
      <h3>Commande générée</h3>
      <div>
        <span class="label">Syntaxe</span>
        <code class="syntax">{cmdDef.syntax}</code>
      </div>
      <pre class="code-box">{command}</pre>
      <div>
        <CopyButton text={command} label="Copier la commande" oncopied={trackCopy} class="btn btn-primary" />
      </div>
    </section>
  </div>
</div>

<style>
  /* Choix → réglages : écart de panneau. */
  .cmd-root {
    display: grid;
    gap: var(--s4);
    min-width: 0;
  }

  /* Boutons collés qui passent à la ligne : chaque bouton recouvre le trait de son voisin de
     gauche et de celui du dessus, le retrait de 2 px du conteneur compense le premier. */
  .choices {
    flex-wrap: wrap;
    padding-left: 2px;
    min-width: 0;
  }

  .choices > .btn {
    margin: 0 0 -2px -2px;
  }

  .fields {
    display: grid;
    gap: var(--s3);
    min-width: 0;
  }

  .field-group {
    min-width: 0;
  }

  .field-group > * + * {
    margin-top: var(--s2);
  }

  .coord-row {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--s2);
  }

  .id-grid {
    display: flex;
    flex-wrap: wrap;
    gap: var(--s1);
    max-height: 180px;
    padding: var(--s2);
    overflow-y: auto;
  }

  .syntax {
    display: block;
    color: var(--muted);
    overflow-wrap: anywhere;
  }
</style>
