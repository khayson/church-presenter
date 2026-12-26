<script lang="ts">
  import type { Item } from './types'

  // The order of service along the brush stroke of the logo: white behind us, red where we are, grey ahead.
  let { service, now, next, showing, onpick, onlive, onadd }: {
    service: Item[]; now: number; next: number; showing: boolean; onpick: (i: number) => void; onlive: (i: number) => void; onadd: () => void
  } = $props()

  let room = $state(0)
  const step = $derived(Math.max(150, (room - 130) / Math.max(service.length, 1)))
  const width = $derived(Math.max(room, step * service.length + 130))
  const x = (i: number) => 20 + step * (i + 0.5)
  // One slow curve from the left edge to the right, like the stroke through the wordmark.
  const y = (px: number) => { const t = px / Math.max(width, 1); return 56 * (1 - t) ** 2 + 2 * t * (1 - t) * 12 + 34 * t * t }
  const stroke = (from: number, to: number) => 'M' + Array.from({ length: 61 }, (_, i) => from + ((to - from) * i) / 60).map((px) => `${px.toFixed(1)} ${y(px).toFixed(1)}`).join('L')

  const names: Record<Item['kind'], string> = { scripture: 'Scripture', song: 'Song', text: 'Text', design: 'Slides', media: 'Media' }
  const what = (item: Item) => (item.slides.length > 1 ? `${names[item.kind]}, ${item.slides.length} ${item.kind === 'scripture' ? 'verses' : 'slides'}` : names[item.kind])
  const follow = (here: boolean) => (node: HTMLElement) => { if (here) node.scrollIntoView({ block: 'nearest', inline: 'center' }) }
</script>

<nav class="line" aria-label="Order of service" bind:clientWidth={room}>
  <div class="run" style:width="{width}px">
    <svg {width} height="118" aria-hidden="true">
      <path d={stroke(16, width - 16)} class="ahead" />
      {#if now >= 0}<path d={stroke(16, x(now))} class="behind" />{/if}
    </svg>
    <ol>
      {#each service as item, i (item)}
        <li style:left="{x(i)}px" style:top="{y(x(i))}px" style:width="{step - 14}px">
          <button class="stop" class:past={i < now} class:here={i === now} class:next={i === next && i !== now} class:onair={i === now && showing} aria-current={i === now ? 'step' : undefined}
                  title="Click: it waits in Next. Double-click: the church sees it at once" onclick={() => onpick(i)} ondblclick={() => onlive(i)} {@attach follow(i === now)}>
            <i></i><strong>{item.title}</strong><span>{what(item)}</span>
          </button>
        </li>
      {/each}
      <li style:left="{width - 58}px" style:top="{y(width - 58)}px" style:width="90px"><button class="stop more" onclick={onadd} title="Find something to add to the service"><i></i><strong>Add</strong></button></li>
    </ol>
  </div>
</nav>
