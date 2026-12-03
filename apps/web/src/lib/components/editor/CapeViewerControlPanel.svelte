<script lang="ts">
  import Checkbox from '$lib/components/ui/Checkbox.svelte';
  import Icon from '$lib/components/ui/Icon.svelte';
  import { capeState } from '$lib/stores/cape-editor.svelte';
</script>

<section class="tool-panel">
  <h3>Affichage</h3>

  <div>
    <span class="label">Équipement</span>
    <div class="seg" role="group" aria-label="Équipement">
      <button
        type="button"
        class="btn btn-sm"
        aria-pressed={capeState.backEquipment === 'cape'}
        onclick={() => (capeState.backEquipment = 'cape')}
      >Cape</button>
      <button
        type="button"
        class="btn btn-sm"
        aria-pressed={capeState.backEquipment === 'elytra'}
        onclick={() => (capeState.backEquipment = 'elytra')}
      >Élytres</button>
    </div>
  </div>

  <div>
    <span class="label">Montrer</span>
    <div class="options">
      <Checkbox bind:checked={capeState.showBody} label="Personnage" />
      <Checkbox bind:checked={capeState.showGrid} label="Grille" />
      <Checkbox bind:checked={capeState.showFaceOverlay} label="Faces de la cape" />
      <Checkbox bind:checked={capeState.wireframeMode} label="Fil de fer" />
      <Checkbox bind:checked={capeState.animationPaused} label="Animation en pause" />
    </div>
  </div>

  <button type="button" class="btn btn-sm reset" onclick={() => capeState.cameraResetTrigger++}>
    <Icon name="reload" size={16} />
    Réinitialiser la caméra
  </button>
</section>

<style>
  .options {
    display: grid;
    gap: var(--s2);
    justify-items: start;
  }

  .reset {
    justify-self: start;
  }
</style>
