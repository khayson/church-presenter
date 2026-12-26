<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { designItem, pack } from './design'
  import Icon from './Icon.svelte'
  import { sunday } from './notes'
  import Screen from './Screen.svelte'
  import { TEMPLATES } from './templates'
  import type { Item, Song } from './types'

  // The library of slides made in Designer.svelte, and under it the ready-made ones. saved goes up whenever one was saved; editing is the number of the open one.
  let { saved, editing, onshow, onlive, onedit }: {
    saved: number; editing: number
    onshow: (item: Item, at: number) => void; onlive: (item: Item, at: number) => void; onedit: (song: Song) => void
  } = $props()

  let query = $state('')
  let all: Song[] = $state.raw([])
  let picked: number | string = $state(0) // the number of one's own, or the name of a ready-made one
  let error = $state('')
  $effect(() => {
    void saved
    invoke<Song[]>('list_songs', { kind: 'design', query: '' }).then((found) => (all = found), (e) => (error = String(e)))
  })
  const items = $derived(all.map((song) => ({ song, item: designItem(song) })))
  // Searched here and not in the library, where the colours and sizes would be found too.
  const shown = $derived(items.filter(({ item }) => [item.title, ...item.slides.map((s) => s.text)].join('\n').toLowerCase().includes(query.trim().toLowerCase())))
  // Used as they are, or opened with the pencil as new slides of one's own.
  const ready = TEMPLATES.filter((t) => t.name !== 'Blank').map((t) => {
    const song: Song = { id: 0, title: t.name, lyrics: pack([t.make()]), theme: null }
    return { group: t.group, song, item: designItem(song) }
  })
  // Plain ones are for making slides, not for showing at once, so they come last.
  const groups = [...new Set(ready.map((r) => r.group))].sort((a, b) => +(a === 'Plain') - +(b === 'Plain'))
  const found = $derived(ready.filter(({ group, item }) => [group, item.title, item.slides[0].text].join('\n').toLowerCase().includes(query.trim().toLowerCase())))
</script>

<div class="searchbar">
  <input bind:value={query} placeholder="Search titles and words" aria-label="Search slides" />
  <button onclick={() => onedit({ id: 0, title: `Slides, ${sunday()}`, lyrics: '', theme: null })}><Icon name="plus" />New slides</button>
</div>
{#if error}<p class="error" role="alert">{error}</p>{/if}
{#snippet tile(song: Song, item: Item, key: number | string, own: boolean)}
    <li class="design-tile">
      <button class="mini" class:here={key === picked} disabled={!item.slides.length} title="Click to look at it, double-click to add it to the service"
              onclick={() => { picked = key; onshow(item, 0) }} ondblclick={() => onlive(item, 0)}>
        <Screen small slide={item.slides[0] ?? null} />
        <span class="strip"><span class="grow">{item.title}</span>{#if own}<span class="muted">{item.slides.length}</span>{/if}</span>
      </button>
      <button class="open" aria-pressed={own && song.id === editing} onclick={() => onedit(song)} aria-label="Edit {item.title}" title={own ? 'Edit' : 'Make it your own'}><Icon name="edit" size={16} /></button>
    </li>
{/snippet}

<ul class="tiles" aria-label="Slides">
  {#if shown.length}<li class="group"><h3>Your slides</h3></li>{/if}
  {#each shown as { song, item } (song.id)}{@render tile(song, item, song.id, true)}{/each}
  {#each groups as group}
    {@const some = found.filter((r) => r.group === group)}
    {#if some.length}<li class="group"><h3>{group}</h3></li>{/if}
    {#each some as { song, item }}{@render tile(song, item, item.title, false)}{/each}
  {/each}
  {#if !shown.length && !found.length}<li class="empty">No slides match.</li>{/if}
</ul>
