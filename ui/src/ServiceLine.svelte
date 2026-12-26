<script lang="ts">
  import Icon from './Icon.svelte'
  import type { Part } from './service'

  // The order of service along the brush stroke of the logo: white behind us, red where we are, grey ahead.
  let { parts, now, next, showing, onpick, onlive, onadd, ongrab, before }: {
    parts: Part[]; now: number; next: number; showing: boolean; onpick: (i: number) => void; onlive: (i: number) => void; onadd: () => void
    ongrab: (e: PointerEvent, i: number) => void; before: number // dragging a part; before: where it would land, or -1
  } = $props()

  let room = $state(0)
  const step = $derived(Math.max(150, (room - 130) / Math.max(parts.length, 1)))
  const width = $derived(Math.max(room, step * parts.length + 130))
  const x = (i: number) => 20 + step * (i + 0.5)
  // One slow curve from the left edge to the right, like the stroke through the wordmark.
  const y = (px: number) => { const t = px / Math.max(width, 1); return 56 * (1 - t) ** 2 + 2 * t * (1 - t) * 12 + 34 * t * t }
  const stroke = (from: number, to: number) => 'M' + Array.from({ length: 61 }, (_, i) => from + ((to - from) * i) / 60).map((px) => `${px.toFixed(1)} ${y(px).toFixed(1)}`).join('L')

  // What is in a part: its only thing by name, or how many.
  const what = ({ name, items }: Part) => (!items.length ? 'Nothing added yet' : items.length > 1 ? `${items.length} things` : items[0].title === name ? 'Ready' : items[0].title)
  const follow = (here: boolean) => (node: HTMLElement) => { if (here) node.scrollIntoView({ block: 'nearest', inline: 'center' }) }
</script>

<nav class="line" aria-label="Order of service" bind:clientWidth={room}>
  <div class="run" style:width="{width}px">
    <svg {width} height="118" aria-hidden="true">
      <path d={stroke(16, width - 16)} class="ahead" />
      {#if now >= 0}<path d={stroke(16, x(now))} class="behind" />{/if}
    </svg>
    {#if before >= 0}<div class="here-line" style:left="{x(before - 0.5)}px" style:top="{y(x(before - 0.5)) - 22}px"></div>{/if}
    <ol>
      {#each parts as part, i (part.id)}
        <li data-part={i} style:left="{x(i)}px" style:top="{y(x(i))}px" style:width="{step - 14}px">
          <button class="stop" class:past={i < now} class:here={i === now} class:next={i === next && i !== now} class:onair={i === now && showing} class:empty={!part.items.length} aria-current={i === now ? 'step' : undefined}
                  title="Click to see what is in it. Double-click: the church sees it at once. Drag to move it" onclick={() => onpick(i)} ondblclick={() => onlive(i)} onpointerdown={(e) => ongrab(e, i)} {@attach follow(i === now)}>
            <i></i><strong>{part.name}</strong><span>{what(part)}</span>
          </button>
        </li>
      {/each}
      <li style:left="{width - 58}px" style:top="{y(width - 58)}px" style:width="90px"><button class="stop more" onclick={onadd} title="Add a part to the service"><i><Icon name="plus" size={16} /></i><strong>Add</strong></button></li>
    </ol>
  </div>
</nav>
