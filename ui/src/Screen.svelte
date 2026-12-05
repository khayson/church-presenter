<script lang="ts">
  import { fit, type Slide } from './types'

  // One renderer for the projector and both operator monitors, so Preview and Live look exactly like the real screen.
  let { slide, hint = '' }: { slide: Slide | null; hint?: string } = $props()
</script>

<div class="screen">
  {#if slide}
    <p style:--f={fit(slide.text)}>{slide.text}</p>
    {#if slide.caption}<small>{slide.caption}</small>{/if}
  {:else if hint}
    <span class="hint">{hint}</span>
  {/if}
</div>
