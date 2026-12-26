<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { lookOf, unpack } from './design'
  import Icon from './Icon.svelte'
  import Screen from './Screen.svelte'
  import { TEMPLATES } from './templates'
  import type { Slide, Song, Theme } from './types'

  // Choosing a slide design for words that are already there: one for all of them, or another one for every slide.
  // Every design is shown with those words in it.
  type Look = Omit<Theme, 'id'>
  let box: HTMLElement
  let shown = $state(false)
  let slides: Slide[] = $state.raw([])
  let at = $state(0)
  let one = $state(false) // only for the slide at this place
  let busy = $state(false)
  const sample = $derived(slides[at])
  let own: Look[] = $state.raw([])
  let pick: (look: Look | null, at: number | null) => unknown
  const ready = TEMPLATES.filter((t) => t.name !== 'Blank').map((t) => ({ group: t.group, look: lookOf(t.name, t.make()) }))
  const groups = $derived([['Your slides', own] as const, ...[...new Set(ready.map((r) => r.group))].sort((a, b) => +(a === 'Plain') - +(b === 'Plain')).map((g) => [g, ready.filter((r) => r.group === g).map((r) => r.look)] as const)])

  // onpick gets a look, or null for that of the others, and the slide it is for, or null for all of them. It gives back the slide's new look.
  export function open(words: Slide[], from: number, onpick: typeof pick) {
    slides = words
    at = from
    if (words.length < 2) one = false
    pick = onpick
    box.showPopover()
    invoke<Song[]>('list_songs', { kind: 'design', query: '' })
      .then((songs) => (own = songs.flatMap((s) => unpack(s.lyrics).map((d, i, all) => lookOf(all.length > 1 ? `${s.title}, ${i + 1}` : s.title, d)))), () => (own = []))
  }
  async function choose(look: Look | null) {
    if (!one) {
      box.hidePopover()
      return void pick(look, null)
    }
    // Stays open, to go on with the next slide. One at a time, because each is saved.
    busy = true
    const mine = at
    const name = (await pick(look, mine)) as string | undefined
    slides = slides.map((s, i) => (i === mine ? { ...s, look: name } : s))
    busy = false
  }
</script>

<div class="popover layouts middle" aria-label="Slide designs" popover bind:this={box} ontoggle={(e) => (shown = e.newState === 'open')}>
  {#if shown}
    <div class="bar"><h2>Slide design</h2>
      {#if slides.length > 1}
        <div class="languages" role="group" aria-label="Use it for">
          <button type="button" aria-pressed={!one} onclick={() => (one = false)}>All slides</button>
          <button type="button" aria-pressed={one} onclick={() => (one = true)}>One slide</button>
        </div>
        {#if one}
          <button type="button" disabled={at === 0} onclick={() => at--} aria-label="Previous slide"><Icon name="prev" /></button>
          <span class="num" role="status">Slide {at + 1} of {slides.length}{sample.look ? `: ${sample.look}` : ''}</span>
          <button type="button" disabled={at === slides.length - 1} onclick={() => at++} aria-label="Next slide"><Icon name="next" /></button>
        {/if}
      {/if}
      <span class="grow"></span>
      <button type="button" disabled={busy} onclick={() => choose(null)}>{one ? 'Same as the other slides' : 'Same look as the others'}</button>
      <button type="button" class="primary" onclick={() => box.hidePopover()}>Done</button></div>
    {#each groups as [group, looks]}
      {#if looks.length}<h3>{group}</h3>{/if}
      {#each looks as look}
        <button type="button" class="mini" class:here={one && sample.look === look.name} disabled={busy} onclick={() => choose(look)}>
          <Screen small slide={sample} theme={{ ...look, id: 0 }} /><span class="strip">{look.name}</span>
        </button>
      {/each}
    {/each}
  {/if}
</div>
