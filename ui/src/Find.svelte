<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { designItem, pack } from './design'
  import Icon from './Icon.svelte'
  import Screen from './Screen.svelte'
  import { load } from './store'
  import { TEMPLATES } from './templates'
  import { fileName, mediaItem, scriptureItem, writtenItem, type Item, type Slide, type Song, type Theme, type Verse } from './types'

  // One search for everything the church has. lately: what was shown before, and ready: ready-made slides for the part of the
  // service that is open, for when nothing is searched. addTo: the name of that part.
  let { lately, ready: forPart, addTo, saved, look, onshow, onlive, onadd }: {
    ready: Item[]; addTo: string; lately: Item[]; saved: number; look: (item: Item, slide: Slide) => Theme | null
    onshow: (item: Item, at: number) => void; onlive: (item: Item, at: number) => void; onadd: (item: Item) => void
  } = $props()

  const KINDS = [['all', 'All'], ['song', 'Songs'], ['text', 'Text'], ['design', 'Slides'], ['media', 'Media']] as const
  let query = $state('')
  let kind: (typeof KINDS)[number][0] = $state('all')
  let found: Item[] = $state.raw([])
  let error = $state('')
  const asked = $derived(!!query.trim() || kind !== 'all')

  const ready = TEMPLATES.filter((t) => t.group !== 'Plain').map((t) => designItem({ id: 0, title: t.name, lyrics: pack([t.make()]), theme: null }))
  const has = (item: Item, q: string) => [item.title, ...item.slides.map((s) => s.text)].join('\n').toLowerCase().includes(q.toLowerCase())

  async function search(q: string, only: typeof kind): Promise<Item[]> {
    const want = (k: typeof kind) => only === 'all' || only === k
    const most = only === 'all' ? 8 : 60
    const [verses, songs, texts, designs] = await Promise.all([
      only === 'all' && q ? invoke<{ passage: boolean; verses: Verse[] }>('search', { bible: load('bible', 'kjv'), second: load('secondBible', '') || null, query: q }) : null,
      want('song') ? invoke<Song[]>('list_songs', { kind: 'song', query: q }) : [],
      want('text') ? invoke<Song[]>('list_songs', { kind: 'text', query: q }) : [],
      want('design') ? invoke<Song[]>('list_songs', { kind: 'design', query: '' }) : [],
    ])
    const bible = !verses?.verses.length ? [] : verses.passage ? [scriptureItem(verses.verses)] : verses.verses.slice(0, 5).map((v) => scriptureItem([v]))
    const written = [...songs.slice(0, most).map((s) => writtenItem('song', s)), ...texts.slice(0, most).map((s) => writtenItem('text', s))]
    // Searched here and not in the library, where the colours and sizes would be found too.
    const slides = want('design') ? [...designs.map(designItem), ...ready].filter((i) => has(i, q)).slice(0, most) : []
    const media = want('media') ? load<string[]>('media', []).filter((p) => fileName(p).toLowerCase().includes(q.toLowerCase())).slice(0, most).map(mediaItem) : []
    // A reference first; otherwise the church's own songs and texts before the Bible's verses.
    return (verses?.passage ? [...bible, ...written, ...slides, ...media] : [...written, ...slides, ...media, ...bible]).filter((i) => i.slides.length)
  }

  let latest = 0
  $effect(() => {
    void saved
    const q = query.trim(), only = kind, mine = ++latest
    if (!asked) { found = []; return }
    const timer = setTimeout(() => search(q, only).then((items) => { if (mine === latest) { found = items; error = '' } }, (e) => (error = String(e))), 100)
    return () => clearTimeout(timer)
  })

  const names: Record<Item['kind'], string> = { scripture: 'Bible', song: 'Song', text: 'Text', design: 'Slides', media: 'Media', part: '' }
</script>

<form class="searchbar" onsubmit={(e) => { e.preventDefault(); if (found[0]) onshow(found[0], 0) }}>
  <input class="big" bind:value={query} placeholder="Find anything" aria-label="Find a verse, song, text, slide or picture" />
</form>
<div class="kinds" role="group" aria-label="What to find">
  {#each KINDS as [k, name]}<button aria-pressed={kind === k} onclick={() => (kind = k)}>{name}</button>{/each}
</div>
{#if error}<p class="error" role="alert">{error}</p>{/if}
{#snippet hit(item: Item)}
  <li>
    <button class="hit" title="Click: it waits in Next. Double-click: the church sees it at once" onclick={() => onshow(item, 0)} ondblclick={() => onlive(item, 0)}>
      <span class="thumb"><Screen small slide={item.slides[0]} theme={look(item, item.slides[0])} /></span>
      <span class="about"><strong>{item.title}</strong><span>{names[item.kind]}{item.slides[0].text ? `: ${item.slides[0].text}` : ''}</span></span>
    </button>
    <button class="add" onclick={() => onadd(item)} aria-label="Add {item.title} to {addTo}" title="Add to {addTo}"><Icon name="plus" size={18} /></button>
  </li>
{/snippet}

<div class="found-list">
  {#if asked}
    <ul aria-label="Found">{#each found as item, i (i + item.kind + item.title)}{@render hit(item)}{:else}<li class="empty">Nothing found.</li>{/each}</ul>
  {:else}
    {#if forPart.length}<h3>Ready for {addTo}</h3><ul>{#each forPart as item (item.title)}{@render hit(item)}{/each}</ul>{/if}
    {#if lately.length}<h3>Used lately</h3><ul>{#each lately as item, i (i + item.kind + item.title)}{@render hit(item)}{/each}</ul>{/if}
    {#if !forPart.length && !lately.length}<p class="empty">Type a verse like John 3:16, a song title, or any words. Songs, texts, slides, pictures and the Bible are searched together.</p>{/if}
  {/if}
</div>
