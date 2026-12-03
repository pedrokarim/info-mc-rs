<script lang="ts">
  import Select from '$lib/components/ui/Select.svelte';
  import Switch from '$lib/components/ui/Switch.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import { captureToolUsed } from '$lib/analytics';
  import {
    mapState, setSeed, setVersion, setDimension, setEdition, setCenter, zoomIn, zoomOut,
  } from '$lib/stores/seed-map.svelte';

  let seedInput = $state(mapState.seedInput || '');
  let goToX = $state('0');
  let goToZ = $state('0');

  // Sync seedInput when mapState changes (e.g. after restore from URL/localStorage)
  $effect(() => {
    if (mapState.seedInput && mapState.seedInput !== seedInput) {
      seedInput = mapState.seedInput;
    }
  });

  // Detect if the input is text (not a number) to show the hash
  let isTextSeed = $derived(seedInput.trim() !== '' && isNaN(Number(seedInput.trim())));
  let textSeedHash = $derived.by(() => {
    if (!isTextSeed) return '';
    let hash = 0;
    for (const ch of seedInput.trim()) {
      hash = (Math.imul(hash, 31) + ch.charCodeAt(0)) | 0;
    }
    return hash.toString();
  });

  // Structure types grouped by dimension.
  // spriteY = y-offset in chunk-finders-tn-17.png (22x22 icons, step 22px)
  const ALL_STRUCTURES = [
    // Overworld
    { id: 0,  name: 'Village',              spriteY: 22,  dim: 'overworld' },
    { id: 1,  name: 'Temple du désert',     spriteY: 616, dim: 'overworld' },
    { id: 2,  name: 'Temple de jungle',     spriteY: 418, dim: 'overworld' },
    { id: 3,  name: 'Cabane de sorcière',   spriteY: 0,   dim: 'overworld' },
    { id: 4,  name: 'Igloo',                spriteY: 440, dim: 'overworld' },
    { id: 5,  name: 'Monument océanique',   spriteY: 308, dim: 'overworld' },
    { id: 6,  name: 'Manoir',               spriteY: 374, dim: 'overworld' },
    { id: 7,  name: 'Avant-poste',          spriteY: 220, dim: 'overworld' },
    { id: 8,  name: 'Forteresse',           spriteY: 88,  dim: 'overworld' },
    { id: 9,  name: 'Ruine océanique',      spriteY: 286, dim: 'overworld' },
    { id: 10, name: 'Épave',                spriteY: 154, dim: 'overworld' },
    { id: 11, name: 'Trésor enfoui',        spriteY: 660, dim: 'overworld' },
    { id: 12, name: 'Portail en ruines',    spriteY: 176, dim: 'overworld' },
    { id: 13, name: 'Cité antique',         spriteY: 704, dim: 'overworld' },
    { id: 14, name: 'Ruines du sentier',    spriteY: 66,  dim: 'overworld' },
    { id: 15, name: 'Chambre d’épreuve',   spriteY: 44,  dim: 'overworld' },
    { id: 18, name: 'Mine abandonnée',      spriteY: 352, dim: 'overworld' },
    { id: 19, name: 'Donjon',               spriteY: 572, dim: 'overworld' },
    { id: 20, name: 'Puits du désert',      spriteY: 594, dim: 'overworld' },
    { id: 21, name: 'Fossile',              spriteY: 484, dim: 'overworld' },
    // Nether
    { id: 16, name: 'Forteresse du Nether', spriteY: 330, dim: 'nether' },
    { id: 17, name: 'Bastion',              spriteY: 242, dim: 'nether' },
    { id: 12, name: 'Portail en ruines',    spriteY: 176, dim: 'nether' },
    // End
    { id: 23, name: 'Cité de l\'End',       spriteY: 528, dim: 'end' },
    { id: 25, name: 'Vaisseau de l\'End',   spriteY: 550, dim: 'end' },
    { id: 24, name: 'Portail de l\'End',    spriteY: 506, dim: 'end' },
  ];

  // Filter structures by current dimension
  let STRUCTURE_TYPES = $derived(
    ALL_STRUCTURES.filter(s => s.dim === mapState.dimension)
  );

  function toggleStructure(id: number) {
    if (mapState.enabledStructures.has(id)) {
      mapState.enabledStructures.delete(id);
    } else {
      mapState.enabledStructures.add(id);
    }
    // Force reactivity
    mapState.enabledStructures = new Set(mapState.enabledStructures);
  }

  function toggleAllStructures() {
    if (mapState.enabledStructures.size === STRUCTURE_TYPES.length) {
      mapState.enabledStructures = new Set();
    } else {
      mapState.enabledStructures = new Set(STRUCTURE_TYPES.map(s => s.id));
    }
  }

  const MC_VERSIONS = [
    { value: '1.21', label: '1.21 (Tricky Trials)' },
    { value: '1.20', label: '1.20 (Trails & Tales)' },
    { value: '1.19', label: '1.19 (The Wild Update)' },
    { value: '1.18', label: '1.18 (Caves & Cliffs II)' },
    { value: '1.17', label: '1.17 (Caves & Cliffs I)' },
    { value: '1.16', label: '1.16 (Nether Update)' },
    { value: '1.15', label: '1.15 (Buzzy Bees)' },
    { value: '1.14', label: '1.14 (Village & Pillage)' },
    { value: '1.13', label: '1.13 (Update Aquatic)' },
    { value: '1.12', label: '1.12 (World of Color)' },
    { value: '1.7',  label: '1.7 (The Update that Changed the World)' },
  ];

  /**
   * La seed elle-même n'est pas transmise.
   *
   * C'est une valeur saisie par le visiteur, et une seed est un identifiant
   * de monde : deux personnes qui explorent la même sont reliables. La
   * version, l'édition et la dimension suffisent à savoir comment l'outil
   * sert, et ne désignent personne.
   */
  function trackUsage(origin: 'saisie' | 'aleatoire') {
    // La clé `origine` et ses valeurs restent telles quelles : les événements déjà enregistrés
    // les portent.
    captureToolUsed('seed-map', {
      origine: origin,
      version: mapState.mcVersion,
      edition: mapState.edition,
      dimension: mapState.dimension,
    });
  }

  function handleSeedSubmit() {
    if (seedInput.trim()) {
      setSeed(seedInput.trim());
      trackUsage('saisie');
    }
  }

  function handleGoTo() {
    const x = parseInt(goToX) || 0;
    const z = parseInt(goToZ) || 0;
    setCenter(x, z);
  }

  // Find closest structure to cursor
  let nearestStructure = $derived.by(() => {
    if (!mapState.hoverActive || mapState.structures.length === 0) return null;
    const hx = mapState.hoverWorldX;
    const hz = mapState.hoverWorldZ;
    let best: { name: string; x: number; z: number; dist: number } | null = null;
    for (const s of mapState.structures) {
      const dx = s.x - hx;
      const dz = s.z - hz;
      const dist = Math.sqrt(dx * dx + dz * dz);
      if (dist < 256 && (!best || dist < best.dist)) {
        best = { name: s.name, x: s.x, z: s.z, dist: Math.round(dist) };
      }
    }
    return best;
  });

  function handleRandomSeed() {
    const lo = Math.floor(Math.random() * 0xFFFFFFFF) - 0x80000000;
    const hi = Math.floor(Math.random() * 0xFFFFFFFF) - 0x80000000;
    const seed = BigInt(hi) * BigInt(0x100000000) + BigInt(lo >>> 0);
    seedInput = seed.toString();
    setSeed(seedInput);
    trackUsage('aleatoire');
  }
</script>

<aside class="controls tool-panel">
  <!-- Seed -->
  <div class="section">
    <label class="label" for="seed-map-seed">Seed</label>
    <form class="seed-row" onsubmit={(e) => { e.preventDefault(); handleSeedSubmit(); }}>
      <input
        id="seed-map-seed"
        type="text"
        class="input"
        placeholder="12345 ou un texte"
        bind:value={seedInput}
      />
      <button type="submit" class="btn btn-primary" disabled={!seedInput.trim()}>Afficher</button>
      <button type="button" class="btn btn-icon" onclick={handleRandomSeed} aria-label="Tirer une seed au hasard" title="Tirer une seed au hasard">
        <Icon name="reload" size={16} />
      </button>
    </form>
    {#if isTextSeed}
      <span class="hint">Hash Java : <strong class="hash">{textSeedHash}</strong></span>
    {:else}
      <span class="hint">Un nombre, un mot ou une phrase</span>
    {/if}
  </div>

  <!-- Version -->
  <div class="section">
    <Select
      label="Version de Minecraft"
      options={MC_VERSIONS}
      bind:value={mapState.mcVersion}
      onchange={(v) => setVersion(v)}
    />
    {#if parseFloat(mapState.mcVersion) >= 1.18}
      <span class="status" style="color: var(--ok)">Génération multi-noise</span>
    {:else}
      <span class="status" style="color: var(--warn)">Génération par couches (ancienne)</span>
    {/if}
  </div>

  <!-- Édition -->
  <div class="section">
    <span class="label">Édition</span>
    <div class="seg seg-fill" role="group" aria-label="Édition">
      <button
        type="button"
        class="btn btn-sm" aria-pressed={mapState.edition === 'java'}
        onclick={() => setEdition('java')}
      >Java</button>
      <button
        type="button"
        class="btn btn-sm" aria-pressed={mapState.edition === 'bedrock'}
        onclick={() => setEdition('bedrock')}
      >Bedrock</button>
    </div>
  </div>

  <!-- Dimension -->
  <div class="section">
    <span class="label">Dimension</span>
    <div class="seg seg-fill" role="group" aria-label="Dimension">
      <button
        type="button"
        class="btn btn-sm" aria-pressed={mapState.dimension === 'overworld'}
        onclick={() => setDimension('overworld')}
      >Overworld</button>
      <button
        type="button"
        class="btn btn-sm" aria-pressed={mapState.dimension === 'nether'}
        onclick={() => setDimension('nether')}
      >Nether</button>
      <button
        type="button"
        class="btn btn-sm" aria-pressed={mapState.dimension === 'end'}
        onclick={() => setDimension('end')}
      >End</button>
    </div>
  </div>

  <!-- Couches -->
  <div class="section">
    <span class="label">Couches</span>
    <div class="switches">
      <Switch label="Biomes" bind:checked={mapState.showBiomes} />
      <Switch label="Chunks à slimes" bind:checked={mapState.showSlimeChunks} />
      <Switch label="Grille" bind:checked={mapState.showGrid} />
      <Switch label="Coordonnées" bind:checked={mapState.showCoordinates} />
    </div>
  </div>

  <!-- Structures -->
  <div class="section">
    <div class="section-head">
      <span class="label">Structures</span>
      <button type="button" class="btn btn-sm" onclick={toggleAllStructures}>
        {mapState.enabledStructures.size === STRUCTURE_TYPES.length ? 'Tout masquer' : 'Tout afficher'}
      </button>
    </div>
    <div class="struct-grid">
      {#each STRUCTURE_TYPES as st}
        <button
          type="button"
          class="struct-btn"
          aria-pressed={mapState.enabledStructures.has(st.id)}
          aria-label={st.name}
          title={st.name}
          onclick={() => toggleStructure(st.id)}
          style="background-position: 2px -{st.spriteY - 2}px;"
        ></button>
      {/each}
    </div>
  </div>

  <!-- Zoom -->
  <div class="section">
    <span class="label">Zoom</span>
    <div class="zoom-row">
      <button type="button" class="btn btn-sm btn-icon" onclick={zoomOut} aria-label="Dézoomer">
        <Icon name="zoom-out" size={16} />
      </button>
      <span class="zoom-value">×{mapState.zoom}</span>
      <button type="button" class="btn btn-sm btn-icon" onclick={zoomIn} aria-label="Zoomer">
        <Icon name="zoom-in" size={16} />
      </button>
    </div>
  </div>

  <!-- Aller à -->
  <div class="section">
    <span class="label">Aller à</span>
    <div class="goto-row">
      <label class="field">
        <span class="coord-prefix">X</span>
        <input type="number" bind:value={goToX} aria-label="Coordonnée X" />
      </label>
      <label class="field">
        <span class="coord-prefix">Z</span>
        <input type="number" bind:value={goToZ} aria-label="Coordonnée Z" />
      </label>
      <button type="button" class="btn" onclick={handleGoTo}>Aller</button>
    </div>
    <button type="button" class="btn btn-sm spawn-btn" onclick={() => setCenter(0, 0)}>
      Revenir au spawn (0, 0)
    </button>
  </div>

  <!-- Sous le curseur -->
  {#if mapState.hoverActive && mapState.seedValid}
    <div class="section">
      <span class="label">Sous le curseur</span>
      <dl class="facts">
        <dt>Bloc</dt>
        <dd>{mapState.hoverWorldX}, {mapState.hoverWorldZ}</dd>
        <dt>Chunk</dt>
        <dd>{mapState.hoverChunkX}, {mapState.hoverChunkZ}</dd>
        {#if mapState.hoverBiome}
          <dt>Biome</dt>
          <dd>{mapState.hoverBiome}</dd>
        {/if}
        <dt>Slimes</dt>
        <dd class:slime-yes={mapState.hoverIsSlime}>{mapState.hoverIsSlime ? 'Oui' : 'Non'}</dd>
        {#if nearestStructure}
          <dt>Structure</dt>
          <dd class="struct-near">
            <span>{nearestStructure.name}</span>
            <span class="struct-dist">à {nearestStructure.dist} blocs</span>
          </dd>
        {/if}
      </dl>
    </div>
  {/if}

  {#if mapState.structures.length > 0}
    <div class="section">
      <span class="label">Structures trouvées</span>
      <span class="struct-count">{mapState.structures.length} structures</span>
    </div>
  {/if}

  {#if mapState.computing}
    <span class="status loading">Calcul en cours…</span>
  {/if}
</aside>

<style>
  .controls {
    flex-shrink: 0;
    align-self: start;
    width: 320px;
    max-height: calc(100vh - 140px);
    overflow-y: auto;
  }

  .section {
    display: grid;
    gap: var(--s2);
    min-width: 0;
  }

  /* L'écart étiquette → champ est déjà le gap de la section. */
  .section > .label + * {
    margin-top: 0;
  }

  .section-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s2);
  }

  .seed-row {
    display: flex;
    gap: var(--s2);
    min-width: 0;
  }

  .seed-row .input {
    flex: 1;
    min-width: 0;
  }

  .seed-row .btn {
    flex: none;
  }

  .hint {
    color: var(--muted);
    font-size: 0.85rem;
    overflow-wrap: anywhere;
  }

  .hash {
    color: var(--ink-strong);
    font-variant-numeric: tabular-nums;
  }

  .status {
    font-size: 0.88rem;
  }


  .switches {
    display: grid;
    gap: var(--s2);
  }

  .struct-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, 30px);
    gap: var(--s1);
  }

  /* Icônes des structures : planche chunk-finders-tn-17.png, cases de 22 × 22 px tous les 22 px. */
  .struct-btn {
    width: 30px;
    height: 30px;
    padding: 0;
    border: 2px solid var(--edge);
    background-color: var(--btn);
    background-image: url('/images/ui/chunk-finders-sprite.png');
    background-repeat: no-repeat;
    box-shadow: var(--bevel-raised);
    image-rendering: pixelated;
    opacity: 0.4;
    filter: grayscale(0.8);
    cursor: pointer;
  }

  .struct-btn:hover {
    opacity: 1;
    filter: none;
  }

  .struct-btn[aria-pressed='true'] {
    background-color: var(--selected);
    box-shadow: var(--bevel-pressed);
    opacity: 1;
    filter: none;
  }

  .zoom-row {
    display: flex;
    align-items: center;
    gap: var(--s2);
  }

  .zoom-value {
    min-width: var(--s6);
    color: var(--ink-strong);
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    text-align: center;
  }

  .goto-row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr) auto;
    gap: var(--s2);
  }

  .goto-row .field {
    padding: 0 var(--s2);
  }

  .coord-prefix {
    flex: none;
    color: var(--muted);
    font-weight: 700;
  }

  .spawn-btn {
    width: 100%;
  }

  .facts dt,
  .facts dd {
    padding: var(--s1) 0;
    font-size: 0.9rem;
  }

  .slime-yes {
    color: var(--ok);
  }

  .struct-near {
    flex-wrap: wrap;
    color: var(--accent);
  }

  .struct-dist {
    color: var(--muted);
    font-size: 0.85rem;
    font-weight: 400;
  }

  .struct-count {
    color: var(--ink);
    font-variant-numeric: tabular-nums;
  }

  @media (max-width: 768px) {
    .controls {
      width: 100%;
      max-height: none;
    }
  }
</style>
