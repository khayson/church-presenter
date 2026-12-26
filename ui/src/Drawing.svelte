<script lang="ts">
  import { convertFileSrc } from '@tauri-apps/api/core'
  import type { Design, Part } from './design'

  // Draws a design inside a Screen, whose --unit is 1% of the slide's width. hide: the text that is being typed in the designer.
  let { design, hide = -1 }: { design: Design; hide?: number } = $props()
</script>

<script lang="ts" module>
  const u = (n: number) => `calc(${n} * var(--unit))`
  // Shared with the designer, so the frame and the text being typed sit exactly on what is drawn.
  export const placeOf = (p: Part) => `left:${u(p.x)};top:${u(p.y)};width:${u(p.w)};height:${u(p.h)};transform:rotate(${p.turn}deg);`
  export const styleOf = (p: Part) => placeOf(p) + `opacity:${p.opacity};` + (p.type === 'text'
    ? `font-family:'${p.font}','Noto Sans Variable',sans-serif;font-size:${u(p.size)};font-weight:${p.weight};color:${p.color};text-align:${p.align};` +
      `justify-content:${{ top: 'flex-start', center: 'center', bottom: 'flex-end' }[p.place]};` + (p.shadow ? `text-shadow:0 ${u(0.15)} ${u(0.6)} #000c;` : '')
    : `border-radius:${p.type === 'shape' && p.round ? '50%' : u(p.corner)};` + (p.type === 'shape' ? `background:${p.color};` : ''))
</script>

{#if design.picture}
  <img class="media backdrop" src={convertFileSrc(design.picture)} alt="" />
  <div class="media" style:background-color={design.background} style:opacity={design.dim}></div>
{/if}
<div class="drawing">
  {#each design.parts as p, i}
    {#if p.type === 'text'}
      <div class="part words-part" data-i={i} style={styleOf(p)} style:visibility={i === hide ? 'hidden' : null}><span>{p.text}</span></div>
    {:else if p.type === 'picture'}
      <img class="part" data-i={i} style={styleOf(p)} style:object-fit={p.fill ? 'cover' : 'contain'} src={convertFileSrc(p.path)} alt="" />
    {:else}
      <div class="part" data-i={i} style={styleOf(p)}></div>
    {/if}
  {/each}
</div>
