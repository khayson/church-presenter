<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import Icon from './Icon.svelte'
  import { ref, scriptureItem, type Item, type Verse } from './types'

  // onshow: put an item in Preview at a slide; onlive: send it straight to Live.
  let { onshow, onlive }: { onshow: (item: Item, at: number) => void; onlive: (item: Item, at: number) => void } = $props()

  let query = $state('')
  let verses: Verse[] = $state.raw([])
  let passage: Item | null = $state.raw(null) // set when the query was a reference: the verses form one item
  let picked = $state(-1)
  let error = $state('')

  // With nothing searched, the tab is the Bible itself: pick a book, then a chapter.
  type Book = [number: number, name: string, chapters: number]
  let books: Book[] = $state.raw([])
  let book: Book | null = $state.raw(null)
  invoke<Book[]>('books').then((b) => (books = b), (e) => (error = String(e)))
  const testaments = $derived([
    { name: 'Old Testament', books: books.filter(([n]) => n <= 39) },
    { name: 'New Testament', books: books.filter(([n]) => n > 39) },
  ].filter((t) => t.books.length))
  const passageBook = $derived(passage ? books.find(([n]) => n === verses[0].book) : null)

  function browse(to: Book | null) {
    query = error = ''
    verses = []
    passage = null
    book = to
  }

  function openBook(b: Book) {
    if (b[2] === 1) openChapter(b, 1)
    else book = b
  }

  function openChapter([, name]: Book, chapter: number) {
    query = `${name} ${chapter}`
    search()
  }

  async function search(e?: SubmitEvent) {
    e?.preventDefault()
    if (!query.trim()) return browse(null)
    error = ''
    try {
      const r = await invoke<{ passage: boolean; verses: Verse[] }>('search', { query })
      verses = r.verses
      passage = r.passage && r.verses.length ? scriptureItem(r.verses) : null
      if (!verses.length) error = 'No verses found.'
      else pick(0)
    } catch (err) {
      error = String(err)
    }
  }

  // A passage keeps all its verses as slides; a word-search hit stands alone.
  const itemAt = (i: number): [Item, number] => (passage ? [passage, i] : [scriptureItem([verses[i]]), 0])

  function pick(i: number) {
    picked = i
    onshow(...itemAt(i))
  }
</script>

<form class="searchbar" onsubmit={search}>
  <!-- svelte-ignore a11y_autofocus -->
  <input bind:value={query} placeholder="A reference like John 3:16 or Yohane 3:16, or any words" aria-label="Search the Bible" autofocus
    oninput={() => { if (!query) browse(null) }} />
  <button type="submit"><Icon name="search" />Search</button>
  {#if passageBook && passageBook[2] > 1}<button type="button" onclick={() => browse(passageBook)}>{passageBook[1]} chapters</button>{/if}
  {#if verses.length || book}<button type="button" onclick={() => browse(null)}>All books</button>{/if}
</form>
{#if error}<p class="error" role="alert">{error}</p>{/if}
{#if verses.length}
  <ul class="list" aria-label="Bible results">
    {#each verses as v, i}
      <li>
        <button class:active={i === picked} onclick={() => pick(i)} ondblclick={() => onlive(...itemAt(i))}>
          <strong>{ref(v)}</strong> {v.text}
        </button>
      </li>
    {/each}
  </ul>
{:else if book}
  <section class="browse">
    <h3>{book[1]}</h3>
    <ol class="chapters">
      {#each { length: book[2] }, i}
        <li><button aria-label="{book[1]} chapter {i + 1}" onclick={() => openChapter(book!, i + 1)}>{i + 1}</button></li>
      {/each}
    </ol>
  </section>
{:else}
  <div class="browse testaments">
    {#each testaments as t}
      <section>
        <h3>{t.name}</h3>
        <ol class="books">
          {#each t.books as b}<li><button onclick={() => openBook(b)}>{b[1]}</button></li>{/each}
        </ol>
      </section>
    {/each}
  </div>
{/if}
