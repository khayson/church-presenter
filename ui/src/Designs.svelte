<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { lookOf, unpack, wordsOf } from './design'
  import Screen from './Screen.svelte'
  import { TEMPLATES } from './templates'
  import type { Slide, Song, Theme } from './types'

  // Choosing a slide design for words that are already there: one for all of them, or another one for every slide.
  // Every design is shown with those words in it.
  type Look = Omit<Theme, 'id'>
  let box: HTMLElement
  let shown = $state(false)
  type Words = [Slide, Theme | null][] // the slides, and how each looks now
  let words: () => Words = $state.raw(() => [])
  let at: number | null = $state(null) // the slide a design is for, or null for all of them
  let busy = $state(false)
  const slides = $derived(words())
  const sample = $derived.by(() => {
    const slide = slides[at ?? 0]?.[0] ?? { text: '', caption: '' }
    return slide.design ? wordsOf(slide.design) : slide
  })
  let own: Look[] = $state.raw([])
  let pick: (look: Look | null, at: number | null) => unknown
  const ready = TEMPLATES.filter((t) => t.name !== 'Blank').map((t) => ({ group: t.group, look: lookOf(t.name, t.make()) }))
  const groups = $derived([['Your slides', own] as const, ...[...new Set(ready.map((r) => r.group))].sort((a, b) => +(a === 'Plain') - +(b === 'Plain')).map((g) => [g, ready.filter((r) => r.group === g).map((r) => r.look)] as const)])

  // onpick gets a look, or null for that of the others, and the slide it is for, or null for all of them.
  export function open(of: () => Words, from: number | null, onpick: typeof pick) {
    words = of
    at = slides.length > 1 ? from : null
    pick = onpick
    box.showPopover()
    invoke<Song[]>('list_songs', { kind: 'design', query: '' })
      .then((songs) => (own = songs.flatMap((s) => unpack(s.lyrics).map((d, i, all) => lookOf(all.length > 1 ? `${s.title}, ${i + 1}` : s.title, d)))), () => (own = []))
  }
  // Stays open while there are more slides to go on with. One at a time, because each is saved.
  async function choose(look: Look | null) {
    if (slides.length < 2) box.hidePopover()
    busy = true
    try {
      await pick(look, at)
    } finally {
      busy = false
    }
  }
</script>

<div class="popover layouts middle" aria-label="Slide designs" popover bind:this={box} ontoggle={(e) => (shown = e.newState === 'open')}>
  {#if shown}
    <div class="bar"><h2>Slide design</h2>
      <span class="grow muted">{slides.length < 2 ? '' : at === null ? 'Choose a design for all slides, or click one slide first.' : `Choose a design for slide ${at + 1}.`}</span>
      <button type="button" disabled={busy} onclick={() => choose(null)}>No design</button>
      <button type="button" class="primary" onclick={() => box.hidePopover()}>Done</button>
      {#if slides.length > 1}
        <div class="steps" role="group" aria-label="Which slide the design is for">
          <button type="button" class="every" aria-pressed={at === null} onclick={() => (at = null)}>All slides</button>
          {#each slides as [slide, theme], i}
            <button type="button" class="mini" class:here={at === i} aria-pressed={at === i} aria-label="Slide {i + 1}" onclick={() => (at = i)}>
              <Screen small {slide} {theme} /><span class="strip num">{i + 1}</span>
            </button>
          {/each}
        </div>
      {/if}
    </div>
    {#each groups as [group, looks]}
      {#if looks.length}<h3>{group}</h3>{/if}
      {#each looks as look}
        <button type="button" class="mini" class:here={at !== null && slides[at]?.[1]?.name === look.name} disabled={busy} onclick={() => choose(look)}>
          <Screen small slide={sample} theme={{ ...look, id: 0 }} /><span class="strip">{look.name}</span>
        </button>
      {/each}
    {/each}
  {/if}
</div>
