<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { lookOf, unpack } from './design'
  import Screen from './Screen.svelte'
  import { TEMPLATES } from './templates'
  import type { Slide, Song, Theme } from './types'

  // Choosing a slide design for words that are already there. Every design is shown with those words in it.
  type Look = Omit<Theme, 'id'>
  let box: HTMLElement
  let shown = $state(false)
  let sample: Slide = $state.raw({ text: '', caption: '' })
  let own: Look[] = $state.raw([])
  let pick: (look: Look | null) => void
  const ready = TEMPLATES.filter((t) => t.name !== 'Blank').map((t) => ({ group: t.group, look: lookOf(t.name, t.make()) }))
  const groups = $derived([['Your slides', own] as const, ...[...new Set(ready.map((r) => r.group))].sort((a, b) => +(a === 'Plain') - +(b === 'Plain')).map((g) => [g, ready.filter((r) => r.group === g).map((r) => r.look)] as const)])

  // onpick gets null for the look of the other songs, texts or verses.
  export function open(slide: Slide, onpick: typeof pick) {
    sample = slide
    pick = onpick
    box.showPopover()
    invoke<Song[]>('list_songs', { kind: 'design', query: '' })
      .then((songs) => (own = songs.flatMap((s) => unpack(s.lyrics).map((d, i, all) => lookOf(all.length > 1 ? `${s.title}, ${i + 1}` : s.title, d)))), () => (own = []))
  }
  function choose(look: Look | null) {
    box.hidePopover()
    pick(look)
  }
</script>

<div class="popover layouts middle" aria-label="Slide designs" popover bind:this={box} ontoggle={(e) => (shown = e.newState === 'open')}>
  {#if shown}
    <div class="bar"><h2>Slide design for these words</h2><button type="button" onclick={() => choose(null)}>Same look as the others</button>
      <button type="button" onclick={() => box.hidePopover()}>Close</button></div>
    {#each groups as [group, looks]}
      {#if looks.length}<h3>{group}</h3>{/if}
      {#each looks as look}
        <button type="button" class="mini" onclick={() => choose(look)}>
          <Screen small slide={sample} theme={{ ...look, id: 0 }} /><span class="strip">{look.name}</span>
        </button>
      {/each}
    {/each}
  {/if}
</div>
