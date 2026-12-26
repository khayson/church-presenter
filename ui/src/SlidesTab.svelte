<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { designItem, designSlide } from './design'
  import Icon from './Icon.svelte'
  import { sunday } from './notes'
  import Screen from './Screen.svelte'
  import { TEMPLATES } from './templates'
  import type { Item, Song } from './types'

  // The library of slides made in Designer.svelte. saved goes up whenever one was saved; editing is the number of the open one.
  let { saved, editing, onshow, onlive, onedit }: {
    saved: number; editing: number
    onshow: (item: Item, at: number) => void; onlive: (item: Item, at: number) => void; onedit: (song: Song) => void
  } = $props()

  let query = $state('')
  let all: Song[] = $state.raw([])
  let picked = $state(0)
  let error = $state('')
  $effect(() => {
    void saved
    invoke<Song[]>('list_songs', { kind: 'design', query: '' }).then((found) => (all = found), (e) => (error = String(e)))
  })
  const items = $derived(all.map((song) => ({ song, item: designItem(song) })))
  // Searched here and not in the library, where the colours and sizes would be found too.
  const shown = $derived(items.filter(({ item }) => [item.title, ...item.slides.map((s) => s.text)].join('\n').toLowerCase().includes(query.trim().toLowerCase())))
  const example = designSlide(TEMPLATES.find((t) => t.name === 'Welcome')!.make())
</script>

<div class="searchbar">
  <input bind:value={query} placeholder="Search titles and words" aria-label="Search slides" />
  <button onclick={() => onedit({ id: 0, title: `Slides, ${sunday()}`, lyrics: '', theme: null })}><Icon name="plus" />New slides</button>
</div>
{#if error}<p class="error" role="alert">{error}</p>{/if}
<ul class="tiles" aria-label="Slides">
  {#each shown as { song, item } (song.id)}
    <li class="design-tile">
      <button class="mini" class:here={song.id === picked} disabled={!item.slides.length} title="Click to preview, double-click to go live"
              onclick={() => { picked = song.id; onshow(item, 0) }} ondblclick={() => onlive(item, 0)}>
        <Screen small slide={item.slides[0] ?? null} />
        <span class="strip"><span class="grow">{item.title}</span><span class="muted">{item.slides.length}</span></span>
      </button>
      <button class="open" aria-pressed={song.id === editing} onclick={() => onedit(song)} aria-label="Edit {item.title}" title="Edit"><Icon name="edit" size={16} /></button>
    </li>
  {:else}
    {#if query}<li class="empty">No slides match.</li>
    {:else}<li><div class="mini"><Screen small slide={example} /></div></li>
      <li class="empty">Make slides like this one here, with your own words, colours and pictures. Press New slides to start.</li>{/if}
  {/each}
</ul>
