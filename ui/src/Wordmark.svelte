<script lang="ts">
  import { C, ELER, PRESENT, SWEEP } from './wordmark'

  // The Celer wordmark, white. draw: the brush draws it, as when the app opens; small: without PRESENT, which can't be read then.
  let { draw = false, small = false }: { draw?: boolean; small?: boolean } = $props()
  const id = $props.id()
</script>

<svg class="wordmark" class:draw viewBox="230 275 805 315" role="img" aria-label="Celer">
  <mask {id}><rect x="200" y="240" width="880" height="380" fill="#fff" /><path class="sweep" d={SWEEP} pathLength="1" stroke="#000" stroke-width="42" /></mask>
  <path class="c" d={C} pathLength="1" stroke-width="40" />
  <path class="letters" mask="url(#{id})" d={ELER} />
  <path class="sweep" d={SWEEP} pathLength="1" stroke-width="18" />
  {#if !small}<path class="letters present" d={PRESENT} />{/if}
</svg>
