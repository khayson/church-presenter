<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { load, save } from './store'
  import { ref, scriptureItem, type Item, type Verse } from './types'

  // onshow: put an item in Preview at a slide; onlive: send it straight to Live.
  let { onshow, onlive }: { onshow: (item: Item, at: number) => void; onlive: (item: Item, at: number) => void } = $props()

  type Book = [number: number, names: [english: string, twi: string, fante: string], chapters: number]
  type Result = { passage: boolean; verses: Verse[]; books: number[] }

  let query = $state('')
  let result = $state.raw<Result | null>(null) // null = nothing searched, so the tab is the Bible itself: pick a book, then a chapter
  let picked = $state(-1)
  let error = $state('')
  let books: Book[] = $state.raw([])
  let book = $state.raw<Book | null>(null)
  let language: number = $state(load('bookLanguage', 0)) // index into a book's names
  $effect(() => save('bookLanguage', language))

  invoke<Book[]>('books').then((b) => (books = b), (e) => (error = String(e)))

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

  const ask = (q: string) => invoke<Result>('search', { query: q })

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
  <div class="languages" role="group" aria-label="Language of the book names">
    {#each ['English', 'Twi', 'Fante'] as name, i}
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
  <ul class="list" aria-label="Bible results">
    {#each verses as v, i}
      <li>
        <button class:active={i === picked} onclick={() => pick(i)} ondblclick={() => onlive(...itemAt(i))}>
          <strong>{ref(v)}</strong> {v.text}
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
  </div>
{/if}
