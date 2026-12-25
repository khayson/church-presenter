<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { load, save } from './store'
  import { ref, scriptureItem, type Item, type Verse } from './types'

  // onshow: put an item in Preview at a slide; onlive: send it straight to Live.
  // liveVerse: the verse on the projector, so the list can mark it.
  let { onshow, onlive, liveVerse }: {
    onshow: (item: Item, at: number) => void; onlive: (item: Item, at: number) => void; liveVerse: Verse | null
  } = $props()

  type Bible = { id: string; title: string; credit: string; language: number }
  type Book = [number: number, names: [english: string, asante: string, fante: string, akuapem: string], chapters: number]
  type Result = { passage: boolean; verses: Verse[]; books: number[] }

  let query = $state('')
  let result = $state.raw<Result | null>(null) // null = nothing searched, so the tab is the Bible itself: pick a book, then a chapter
  let picked = $state(-1)
  let error = $state('')
  let books: Book[] = $state.raw([])
  let book = $state.raw<Book | null>(null)
  let bibles: Bible[] = $state.raw([])
  let bible: string = $state(load('bible', 'kjv')) // id of the one verses come from
  let language: number = $state(load('bookLanguage', 0)) // index into a book's names
  $effect(() => save('bible', bible))
  $effect(() => save('bookLanguage', language))
  const current = $derived(bibles.find((b) => b.id === bible))
  // "Twi" means the spelling of the Bible in use, Asante unless it is the Akuapem one.
  const languages = $derived<[string, number][]>([['English', 0], ['Twi', current?.language === 3 ? 3 : 1], ['Fante', 2]])

  async function start() {
    try {
      bibles = await invoke<Bible[]>('bibles')
      if (!current) bible = bibles[0].id // the one used last time is no longer installed
      books = await invoke<Book[]>('books', { bible })
    } catch (e) {
      error = String(e)
    }
  }
  start()

  // The names and the list follow the Bible; Preview and Live keep the verses they have until the operator changes them.
  async function chooseBible(id: string) {
    bible = id
    language = current!.language
    try {
      books = await invoke<Book[]>('books', { bible })
      if (query.trim()) search(true)
    } catch (e) {
      error = String(e)
    }
  }

  const testaments = $derived([
    { name: 'Old Testament', books: books.filter(([n]) => n <= 39) },
    { name: 'New Testament', books: books.filter(([n]) => n > 39) },
  ])
  const nameOf = (b: Book) => b[1][language]
  const verses = $derived(result?.verses ?? [])
  const passage = $derived(result?.passage && verses.length ? scriptureItem(verses) : null) // a reference: the verses form one item
  const passageBook = $derived(passage ? books.find(([n]) => n === verses[0].book) : null)
  const found = $derived(books.filter(([n]) => result?.books.includes(n)))

  let latest = 0 // the newest search; answers to older ones are thrown away
  let timer: ReturnType<typeof setTimeout>

  const ask = (q: string) => invoke<Result>('search', { bible, query: q })

  // While typing, only the list changes. Enter also puts the first verse in Preview.
  async function search(typing: boolean) {
    clearTimeout(timer)
    const q = query.trim()
    if (!q) return browse(null)
    const mine = ++latest
    try {
      // "John 3:" and "John 3:16-" are on their way to being references, so look up the part that is ready.
      let r = await ask(typing ? q.replace(/[\s:,-]+$/, '') : q)
      if (typing && !r.verses.length && /\d-[\d:]+$/.test(q)) r = await ask(q.replace(/-[\d:]+$/, ''))
      if (mine !== latest) return
      error = ''
      result = r
      picked = -1
      if (!typing && r.verses.length) pick(0)
    } catch (e) {
      if (mine === latest) error = String(e)
    }
  }

  function typed() {
    clearTimeout(timer)
    if (query.trim()) timer = setTimeout(() => search(true), 80)
    else browse(null)
  }

  function browse(to: Book | null) {
    clearTimeout(timer)
    latest++
    query = error = ''
    result = null
    book = to
  }

  function openBook(b: Book) {
    if (b[2] === 1) openChapter(b, 1)
    else browse(b)
  }

  function openChapter(b: Book, chapter: number) {
    query = `${nameOf(b)} ${chapter}`
    search(false)
  }

  const isLive = (v: Verse) => !!liveVerse && v.bible === liveVerse.bible && ref(v) === ref(liveVerse)
  const oneChapter = $derived(passage && verses.every((v) => v.chapter === verses[0].chapter))

  // A passage keeps all its verses as slides; a word-search hit stands alone.
  const itemAt = (i: number): [Item, number] => (passage ? [passage, i] : [scriptureItem([verses[i]]), 0])

  function pick(i: number) {
    picked = i
    onshow(...itemAt(i))
  }
</script>

<form class="searchbar" onsubmit={(e) => { e.preventDefault(); search(false) }}>
  <!-- svelte-ignore a11y_autofocus -->
  <input bind:value={query} oninput={typed} placeholder="Type a reference like John 3:16 or Yohane 3:16, or any words" aria-label="Search the Bible" autofocus />
  {#if passageBook && passageBook[2] > 1}<button type="button" onclick={() => browse(passageBook)}>{nameOf(passageBook)} chapters</button>{/if}
  {#if result || book}<button type="button" onclick={() => browse(null)}>All books</button>{/if}
  <select aria-label="Bible" title={current?.credit || current?.title} value={bible} onchange={(e) => chooseBible(e.currentTarget.value)}>
    {#each bibles as b}<option value={b.id}>{b.title}</option>{/each}
  </select>
  <div class="languages" role="group" aria-label="Language of the book names">
    {#each languages as [name, i]}
      <button type="button" aria-pressed={language === i} onclick={() => (language = i)}>{name}</button>
    {/each}
  </div>
</form>
{#if error}<p class="error" role="alert">{error}</p>{/if}
{#if result}
  {#if found.length}
    <div class="buttons" role="group" aria-label="Matching books">
      {#each found as b}<button onclick={() => openBook(b)}>{nameOf(b)}</button>{/each}
    </div>
  {/if}
  {#if passage}<h3>{passage.title}</h3>{/if}
  <ul class="rows fill" aria-label="Bible results">
    {#each verses as v, i}
      <li>
        <button class="verse" class:onnow={isLive(v)} class:active={isLive(v)} class:picked={i === picked} aria-label="{ref(v)} {v.text}"
                onclick={() => pick(i)} ondblclick={() => onlive(...itemAt(i))}>
          <strong class="num">{oneChapter ? v.verse : ref(v)}</strong><span>{v.text}</span>{#if isLive(v)}<em>Live</em>{/if}
        </button>
      </li>
    {:else}
      {#if !found.length}<li class="empty">No verses found. Try fewer words or check the spelling.</li>{/if}
    {/each}
  </ul>
{:else if book}
  <section class="browse">
    <h3>{nameOf(book)}</h3>
    <ol class="chapters">
      {#each { length: book[2] }, i}
        <li><button aria-label="{nameOf(book)} chapter {i + 1}" onclick={() => openChapter(book!, i + 1)}>{i + 1}</button></li>
      {/each}
    </ol>
  </section>
{:else}
  <div class="browse testaments">
    {#each testaments as t}
      <section>
        <h3>{t.name}</h3>
        <ol class="books">
          {#each t.books as b}<li><button onclick={() => openBook(b)}>{nameOf(b)}</button></li>{/each}
        </ol>
      </section>
    {/each}
    {#if current?.credit}<p class="credit muted">{current.credit}</p>{/if}
  </div>
{/if}
