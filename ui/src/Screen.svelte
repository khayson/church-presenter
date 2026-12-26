<script lang="ts">
  import { untrack } from 'svelte'
  import { convertFileSrc } from '@tauri-apps/api/core'
  import { photoUrl } from './photos'
  import { wide } from './themes'
  import { designFrom, labelSize, ROOM } from './design'
  import Drawing from './Drawing.svelte'
  import { fit, isVideo, type Slide, type Theme } from './types'

  // One renderer for the projector, the Live monitor and every slide miniature, so they all look exactly like the real screen.
  // video: 'sound' on the projector, 'muted' in the operator's Live monitor, 'still' (one frame) everywhere else.
  let { slide, theme = null, video = 'still', black = false, logo = null, alert = null, paused = false, restarts = 0, small = false, taller = 0 }: {
    slide: Slide | null; theme?: Theme | null; video?: 'sound' | 'muted' | 'still'
    black?: boolean; logo?: string | null; alert?: string | null; paused?: boolean; restarts?: number; small?: boolean // small: a miniature, for which the small copy of a photo is enough
    taller?: number // how much higher than 16:9 the screen is, in % of its width: more room for words on an older projector
  } = $props()

  let player: HTMLVideoElement | undefined = $state()

  $effect(() => {
    if (!player || video === 'still') return
    if (paused) player.pause()
    else player.play().catch(() => {}) // rejected only when the video is taken off before it starts
  })
  $effect(() => {
    if (!restarts || !player || video === 'still') return
    player.currentTime = 0
    if (!untrack(() => paused)) player.play().catch(() => {}) // a video that has ended does not start again by itself
  })

  const design = $derived(black || logo ? undefined : slide?.design ?? (slide && !slide.media && (theme?.parts || theme?.layout) ? designFrom(slide, theme, fit) : undefined))
  const themed = $derived(!black && !logo && slide && !slide.media && !design ? theme : null)
  const place = { top: 'flex-start', center: 'center', bottom: 'flex-end' }
</script>

<!-- The brush stroke of the Celer look: drawn, never a font. -->
{#snippet stroke()}<svg class="stroke" viewBox="0 0 200 14" aria-hidden="true"><path d="M3 11C60 1.500 130 1 197 5.500" /></svg>{/snippet}

<div class="screen" class:left={themed?.align === 'left'} class:right={themed?.align === 'right'} class:brush={themed?.brush} class:verse={themed?.brush && !!slide?.caption} style:color={themed?.color} style:background-color={design?.background ?? themed?.background}
     style:font-family={themed && `'${themed.font}', 'Noto Sans Variable', sans-serif`} style:font-weight={themed?.weight}
     style:justify-content={themed && place[themed.place]}>
  {#if black}
    <!-- Black hides everything, the alert included. -->
  {:else if logo}
    <img class="media" src={convertFileSrc(logo)} alt="" />
  {:else if design}
    <Drawing {design} {small} />
  {:else if slide}
    {#if slide.media && isVideo(slide.media)}
      <!-- #t=0.1 makes a still show a real frame instead of a black one. -->
      <!-- svelte-ignore a11y_media_has_caption -->
      <video class="media" bind:this={player} src={convertFileSrc(slide.media) + (video === 'still' ? '#t=0.1' : '')}
             muted={video !== 'sound'} preload={video === 'still' ? 'metadata' : 'auto'}></video>
    {:else if slide.media}
      <img class="media" src={convertFileSrc(slide.media)} alt="" />
    {:else if themed?.picture}
      <img class="media backdrop" src={photoUrl(themed.picture, small) ?? convertFileSrc(themed.picture)} alt="" />
      <div class="media" style:background-color={themed.background} style:opacity={themed.dim}></div>
    {/if}
    {#if themed?.brush && slide.caption}
      <h1 style:--c={labelSize(slide.caption)}>{slide.caption}</h1>
      {@render stroke()}
    {/if}
    {#if slide.text}
      <!-- Both languages have the same size; the empty line stands for the space between them. -->
      {@const size = fit(slide.also ? `${slide.text}\n\n${slide.also}` : slide.text, themed?.size, (themed?.brush && slide.caption ? ROOM.verse.w : 92) / wide(themed?.font ?? 'Noto Sans Variable'),
        (themed?.brush ? (slide.caption ? ROOM.verse.h : ROOM.song.h) * 1.3 / 1.2 : slide.caption ? 40 : 45) + taller)}
      <p style:--f={size}>{slide.text}</p>
      {#if slide.also}<p class="also" style:--f={size}>{slide.also}</p>{/if}
    {/if}
    {#if slide.caption && !themed?.brush}<small>{slide.caption}</small>{/if}
    {#if themed?.brush}
      {#if slide.text && !slide.caption}{@render stroke()}{/if}
      {#if slide.note}<small>{slide.note}</small>{/if}
    {/if}
  {/if}
  {#if alert && !black}
    <div class="alert"><span>{alert}</span></div>
  {/if}
</div>
