<script lang="ts">
  /** Jauge : la classe `.meter` de app.css, remplie à proportion de `value / max`. */
  export let value = 0;
  export let max = 100;

  $: safeMax = max > 0 ? max : 1;
  $: percent = Math.max(0, Math.min(100, (value / safeMax) * 100));
</script>

<div class="meter" role="progressbar" aria-valuenow={Math.round(value)} aria-valuemin={0} aria-valuemax={safeMax}>
  <i style={`width: ${percent}%;`}></i>
</div>
