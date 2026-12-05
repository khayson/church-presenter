<script lang="ts">
  import { convertFileSrc } from '@tauri-apps/api/core'
  import { fit, isVideo, type Slide } from './types'

  // One renderer for the projector and both operator monitors, so Preview and Live look exactly like the real screen.
  // video: 'sound' on the projector, 'muted' in the operator's Live monitor, 'still' (first frame) everywhere else.
  let { slide, hint = '', video = 'still', black = false, logo = null, alert = null }: {
    slide: Slide | null; hint?: string; video?: 'sound' | 'muted' | 'still'
    black?: boolean; logo?: string | null; alert?: string | null
  } = $props()

  const src = (path: string) => convertFileSrc(path)
</script>

<div class="screen">
  {#if black}
    <!-- Black hides everything, the alert included. -->
  {:else if logo}
    <img class="media" src={src(logo)} alt="" />
  {:else if slide}
    {#if slide.media && isVideo(slide.media)}
      <!-- #t=0.1 makes a still show a real frame instead of a black one. -->
      <video class="media" src={video === 'still' ? `${src(slide.media)}#t=0.1` : src(slide.media)}
             autoplay={video !== 'still'} muted={video !== 'sound'} preload="auto"></video>
    {:else if slide.media}
      <img class="media" src={src(slide.media)} alt="" />
    {/if}
    {#if slide.text}<p style:--f={fit(slide.text)}>{slide.text}</p>{/if}
    {#if slide.caption}<small>{slide.caption}</small>{/if}
  {:else if hint}
    <span class="hint">{hint}</span>
  {/if}
  {#if alert && !black}
    <div class="alert"><span>{alert}</span></div>
  {/if}
</div>
