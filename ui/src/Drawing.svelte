<script lang="ts">
  import { convertFileSrc } from '@tauri-apps/api/core'
  import { photoUrl } from './photos'
  import type { Design, Part } from './design'
  import { GRAPHICS } from './graphics'

  // Draws a design inside a Screen, whose --unit is 1% of the slide's width. hide: the text that is being typed in the designer.
  // small: for a miniature, where the full photos would be slow.
  let { design, hide = -1, small = false }: { design: Design; hide?: number; small?: boolean } = $props()
  const url = (path: string) => photoUrl(path, small) ?? convertFileSrc(path)
</script>

<script lang="ts" module>
  const u = (n: number) => `calc(${n} * var(--unit))`
  // Shared with the designer, so the frame and the text being typed sit exactly on what is drawn.
  export const placeOf = (p: Part) => `left:${u(p.x)};top:${u(p.y)};width:${u(p.w)};height:${u(p.h)};transform:rotate(${p.turn}deg);`
  export const styleOf = (p: Part) => placeOf(p) + `opacity:${p.opacity};` + (p.type === 'text'
    ? `font-family:'${p.font}','Noto Sans Variable',sans-serif;font-size:${u(p.size)};font-weight:${p.weight};color:${p.color};text-align:${p.align};` +
      `justify-content:${{ top: 'flex-start', center: 'center', bottom: 'flex-end' }[p.place]};` + (p.shadow ? `text-shadow:0 ${u(0.15)} ${u(0.6)} #000c;` : '') +
      (p.lines ? `line-height:${p.lines};` : '') + (p.gap ? `letter-spacing:${p.gap}em;` : '') + (p.caps ? 'text-transform:uppercase;' : '') +
      (p.italic ? 'font-style:italic;font-synthesis:style;' : '') + (p.underline ? 'text-decoration:underline;' : '')
    : p.type === 'graphic' ? '' : `border-radius:${p.type === 'shape' && p.round ? '50%' : u(p.corner)};` + (p.type === 'shape' ? `background:${p.fade ? `linear-gradient(to ${p.fade},${p.color},transparent)` : p.color};` : ''))
</script>

{#if design.picture}
  <img class="media backdrop" src={url(design.picture)} alt="" />
  <div class="media" style:background-color={design.background} style:opacity={design.dim}></div>
{/if}
<div class="drawing">
  {#each design.parts as p, i}
    {#if p.type === 'text'}
      <div class="part words-part" data-i={i} style={styleOf(p)} style:visibility={i === hide ? 'hidden' : null}><span style:white-space={p.underline ? 'pre-line' : null}>{p.text}</span></div>
    {:else if p.type === 'picture'}
      <img class="part" data-i={i} style={styleOf(p)} style:object-fit={p.fill ? 'cover' : 'contain'} src={url(p.path)} alt="" />
    {:else if p.type === 'graphic'}
      {@const g = GRAPHICS[p.name]}
      {#if g}
        <svg class="part" data-i={i} viewBox="0 0 {g.size[0]} {g.size[1]}" preserveAspectRatio={{ whole: 'xMidYMid meet', fill: 'xMidYMid slice', stretch: 'none' }[g.fit]}
             style={styleOf(p) + g.colors.map((c, n) => `--${'abcd'[n]}:${p.colors[n] ?? c};`).join('')} aria-hidden="true">{@html g.svg}</svg>
      {/if}
    {:else}
      <div class="part" data-i={i} style={styleOf(p)}></div>
    {/if}
  {/each}
</div>
