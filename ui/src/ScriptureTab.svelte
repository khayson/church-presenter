<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { tick } from 'svelte'
  import { inContext, type Where } from './context'
  import Icon from './Icon.svelte'
  import { load, save } from './store'
  import { ref, scriptureItem, type Item, type Verse } from './types'

  // onshow: put an item in Preview at a slide; onlive: send it straight to Live.
  // onsend: Enter was pressed a second time, or Space, after a verse was typed. wide: the Bible screen, with the books always beside the text.
  // liveVerse and nextVerse: the one on the projector and the one that comes next, so the list can mark them. used: passages shown before.
  let { onshow, onlive, onsend, onadd, addTo = '', liveVerse, nextVerse = null, used = [], wide = false }: {
    onshow: (item: Item, at: number) => void; onlive: (item: Item, at: number) => void; liveVerse: Verse | null; nextVerse?: Verse | null; used?: Item[]
    onsend?: () => void; wide?: boolean; onadd?: (item: Item) => void; addTo?: string // the part of the service it would be added to
  } = $props()

  type Bible = { id: string; title: string; credit: string; language: number }
  type Book = [number: number, names: [english: string, asante: string, fante: string, akuapem: string], chapters: number]
  type Topic = { name: string; reference: string }
  // guessed: not what was typed but what was probably meant; topics: passages known by that name
  type Result = { passage: boolean; verses: Verse[]; books: number[]; guessed: boolean; topics: Topic[] }

  let query = $state('')
  let result = $state.raw<Result | null>(null) // null = nothing searched, so the tab is the Bible itself: pick a book, then a chapter
  let picked = $state(-1)
  let sought = $state(-1) // one verse was asked for: the list is its whole chapter, and this is its place in it
  let error = $state('')
  let books: Book[] = $state.raw([])
  let book = $state.raw<Book | null>(null)
  let bibles: Bible[] = $state.raw([])
  let bible: string = $state(load('bible', 'kjv')) // id of the one verses come from
  let second: string = $state(load('secondBible', '')) // the Bible shown under it, or '' for one language
  $effect(() => save('secondBible', second))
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
    if (id === second) second = bible // the two change places
    bible = id
    language = current!.language
    try {
      books = await invoke<Book[]>('books', { bible })
      if (query.trim()) search(true)
    } catch (e) {
      error = String(e)
    }
  }

  // Preview is changed too, so the operator sees at once what two languages look like. Live stays as it is.
  async function chooseSecond(id: string) {
    second = id
    const was = picked
    if (!query.trim()) return
    await search(true)
    if (was >= 0 && was < verses.length) pick(was)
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

  // Where the Bible is open: the book that was chosen or the chapter in the list, or else what the church sees.
  let open_ = $state.raw<{ book: Book; chapter: number | null; last: number } | null>(null)
  const at = $derived.by(() => {
    const v = liveVerse ?? nextVerse, b = v && books.find(([n]) => n === v.book)
    return open_ ?? (b ? { book: b, chapter: v.chapter, last: 176 } : null)
  })
  const where = $derived<Where | null>(at && { name: nameOf(at.book), chapter: at.chapter, chapters: at.book[2], last: at.last })

  const ask = (q: string) => invoke<Result>('search', { bible, second: second || null, query: q, near: at?.book[0] ?? null })

  // While typing, only the list changes. Enter also puts the first verse in Preview.
  async function search(typing: boolean) {
    clearTimeout(timer)
    const q = inContext(query.trim(), where)
    if (!q) return browse(open_?.book ?? null)
    const mine = ++latest
    try {
      // "John 3:" and "John 3:16-" are on their way to being references, so look up the part that is ready.
      let r = await ask(typing ? q.replace(/[\s:,-]+$/, '') : q)
      if (typing && !r.verses.length && /\d-[\d:]+$/.test(q)) r = await ask(q.replace(/-[\d:]+$/, ''))
      const guessed = r.guessed
      let at = -1
      if (r.passage && r.verses.length === 1) {
        const v = r.verses[0]
        const chapter = await ask(`${v.book_name} ${v.chapter}`)
        at = chapter.verses.findIndex((c) => ref(c) === ref(v))
        if (at >= 0) r = { ...chapter, guessed }
      }
      if (mine !== latest) return
      error = ''
      result = r
      sought = at
      picked = -1
      if (r.passage && r.verses.length) {
        const v = r.verses[at < 0 ? 0 : at], b = books.find(([n]) => n === v.book)
        if (b) open_ = { book: b, chapter: v.chapter, last: at >= 0 || r.verses[0].verse === 1 ? r.verses.at(-1)!.verse : 176 }
      }
      if (!typing && r.verses.length) pick(Math.max(at, 0))
    } catch (e) {
      if (mine === latest) error = String(e)
    }
  }

  // Type, Enter: it is next. Enter or Space again: the church sees it. The words are selected, so the next verse can be typed at once.
  let ready = $state(false)
  async function enter() {
    if (ready && onsend) return onsend()
    await search(true)
    if (result && !passage && found.length) return openBook(found[0])
    // "love is patient" is no verse of this Bible, but everybody knows which one is meant.
    if (result && !passage && result.topics.length && (result.guessed || !verses.length)) return openTopic(result.topics[0])
    if (!verses.length) return
    pick(Math.max(sought, 0))
    if (passage) query = sought >= 0 ? ref(verses[sought]) : passage.title.replace('–', '-') // "9" becomes Matthew 5:9
    await tick()
    ready = true
    field.select()
  }
  async function openTopic(t: Topic) {
    query = t.reference
    await search(true)
    pick(0)
    ready = !!onsend
    field.select()
  }
  // The verse in its chapter, to read on from there.
  function openChapterOf(v: Verse) {
    query = ref(v)
    search(true)
  }
  // The words that were searched for, to see at once why a verse was found.
  const asked = $derived(passage ? [] : query.toLowerCase().match(/[\p{L}\p{N}]{3,}/gu) ?? [])
  function marked(text: string): { text: string; hit: boolean }[] {
    if (!asked.length) return [{ text, hit: false }]
    const plain = (s: string) => s.toLowerCase().replaceAll('ɛ', 'e').replaceAll('ɔ', 'o')
    return text.split(/([\p{L}\p{N}]+)/u).filter(Boolean).map((t) => ({ text: t, hit: asked.some((a) => plain(t).startsWith(plain(a))) }))
  }

  function fieldKey(e: KeyboardEvent) {
    // Space over the whole selected text can only mean: show it.
    const all = !!query && field.selectionStart === 0 && field.selectionEnd === query.length
    if (e.key !== ' ' || !onsend || !(ready || all)) return
    e.preventDefault()
    onsend()
  }

  let wordsToo = $state(false) // the name of a book was typed, and the verses with that word are wanted as well
  let lastTyped = 0
  function typed() {
    ready = wordsToo = false
    lastTyped = Date.now()
    clearTimeout(timer)
    if (query.trim()) timer = setTimeout(() => search(true), 80)
    else browse(open_?.book ?? null)
  }

  function browse(to: Book | null) {
    clearTimeout(timer)
    latest++
    query = error = ''
    result = null
    book = to
    open_ = to && { book: to, chapter: null, last: 0 }
  }

  // On to its chapters; the name stays in the search, so the chapter can be typed after it.
  async function openBook(b: Book) {
    if (b[2] === 1) return openChapter(b, 1)
    browse(b)
    query = `${nameOf(b)} `
    shelf = b
    await tick()
    field.focus()
  }

  // Only opens it. A verse becomes next when it is clicked.
  function openChapter(b: Book, chapter: number) {
    query = `${nameOf(b)} ${chapter}`
    ready = false
    search(true).then(async () => { await tick(); field.focus(); field.select() }) // the next number typed is a verse of it
  }

  // The preacher named this verse: its chapter opens, unless the operator is typing here.
  export function openAt(v: Verse) {
    if (document.activeElement === field && Date.now() - lastTyped < 8000) return
    query = `${v.book_name} ${v.chapter}:${v.verse}`
    search(true)
  }
  let field: HTMLInputElement

  const isIt = (v: Verse, it: Verse | null) => !!it && v.bible === it.bible && ref(v) === ref(it)
  const isLive = (v: Verse) => isIt(v, liveVerse)
  const isNext = (v: Verse) => !isLive(v) && isIt(v, nextVerse)
  const oneChapter = $derived(passage && verses.every((v) => v.chapter === verses[0].chapter))

  // The chapter before or after the one in the list, on into the neighbouring book. Preview stays as it is.
  function turn(by: 1 | -1) {
    let b = passageBook!
    let chapter = verses[0].chapter + by
    if (chapter < 1 || chapter > b[2]) {
      const next = books[books.indexOf(b) + by]
      if (!next) return // before Genesis or after Revelation
      b = next
      chapter = by > 0 ? 1 : b[2]
    }
    query = `${nameOf(b)} ${chapter}`
    search(true)
  }

  // The book that is open on the shelf follows the passage, until another one is opened.
  let shelf = $state.raw<Book | null>(null)
  $effect(() => { if (passageBook) shelf = passageBook })

  // Enter on a verse that is next shows it, like the button under it.
  const verseKey = (e: KeyboardEvent, v: Verse) => {
    if (e.key !== 'Enter' || !onsend || !isNext(v)) return
    e.preventDefault()
    onsend()
  }

  const scrollTo = (wanted: boolean) => (node: HTMLElement) => {
    if (wanted) node.scrollIntoView({ block: 'center' })
  }

  // A passage keeps all its verses as slides; a verse asked for by itself, or found by its words, stands alone.
  const itemAt = (i: number): [Item, number] => (passage && sought < 0 ? [passage, i] : [scriptureItem([verses[i]]), 0])

  function pick(i: number) {
    picked = i
    onshow(...itemAt(i))
  }
</script>

{#snippet booksIn(t: (typeof testaments)[number])}
  <ol class="books">
    {#each t.books as b (b[0])}
      {@const open = wide && b[0] === shelf?.[0]}
      <li class:open><button aria-expanded={wide ? open : undefined} onclick={() => openBook(b)} {@attach scrollTo(open)}>{nameOf(b)}</button>
        {#if open}
          <ol class="chapters">{#each { length: b[2] }, i}
            <li><button class:picked={passageBook?.[0] === b[0] && verses[0]?.chapter === i + 1} aria-label="{nameOf(b)} chapter {i + 1}" onclick={() => openChapter(b, i + 1)}>{i + 1}</button></li>
          {/each}</ol>
        {/if}</li>
    {/each}
  </ol>
{/snippet}

{#snippet chaptersOf(b: Book)}
  <div class="chapters-of">
    <h3>{nameOf(b)}</h3>
    <ol class="chapters">
      {#each { length: b[2] }, i}<li><button aria-label="{nameOf(b)} chapter {i + 1}" onclick={() => openChapter(b, i + 1)}>{i + 1}</button></li>{/each}
    </ol>
  </div>
{/snippet}

{#if wide}
  <nav class="shelf" aria-label="Books of the Bible">
    <div class="languages" role="group" aria-label="Language of the book names">
      {#each languages as [name, i]}<button type="button" aria-pressed={language === i} onclick={() => (language = i)}>{name}</button>{/each}
    </div>
    <div class="scroll">{#each testaments as t}<h3>{t.name}</h3>{@render booksIn(t)}{/each}</div>
  </nav>
{/if}
<form class="searchbar" onsubmit={(e) => { e.preventDefault(); enter() }}>
  <!-- svelte-ignore a11y_autofocus -->
  <input bind:this={field} bind:value={query} oninput={typed} onkeydown={fieldKey} placeholder={at?.chapter ? `A verse of ${where!.name} ${at.chapter}, or anything else` : wide ? 'Type a verse: John 3:16, Yohane 3:16, or any words' : 'John 3:16, or any words'} aria-label="Search the Bible" autofocus />
  {#if !wide && passageBook && passageBook[2] > 1}<button type="button" onclick={() => browse(passageBook)}>{nameOf(passageBook)} chapters</button>{/if}
  {#if !wide && (result || book)}<button type="button" onclick={() => browse(null)}>All books</button>{/if}
  <select aria-label="Bible" title={current?.credit || current?.title} value={bible} onchange={(e) => chooseBible(e.currentTarget.value)}>
    {#each bibles as b}<option value={b.id}>{b.title}</option>{/each}
  </select>
  <select aria-label="Second language" title="Show every verse in two languages, one under the other" value={second} onchange={(e) => chooseSecond(e.currentTarget.value)}>
    <option value="">One language</option>
    {#each bibles.filter((b) => b.id !== bible) as b}<option value={b.id}>With {b.title}</option>{/each}
  </select>
  {#if !result && !wide}
    <div class="languages" role="group" aria-label="Language of the book names">
      {#each languages as [name, i]}
        <button type="button" aria-pressed={language === i} onclick={() => (language = i)}>{name}</button>
      {/each}
    </div>
  {/if}
</form>
{#if onsend}<p class="muted tip" role="status">{ready && nextVerse ? 'Press Enter again and the church sees it.' : result?.guessed && passage ? `Did you mean ${sought >= 0 ? ref(verses[sought]) : passage.title}?` : result?.guessed && verses.length ? 'No verse has exactly these words. These are the nearest.' : passage ? 'Click a verse, or just type its number. 6:3 goes to another chapter.' : found.length ? 'Choose the chapter, or type it.' : result ? `${verses.length} verse${verses.length === 1 ? '' : 's'} found${at && verses.some((v) => v.book === at.book[0]) && verses.some((v) => v.book !== at.book[0]) ? `, ${where!.name} first` : ''}` : book ? 'Choose the chapter, or type it.' : 'Type a verse or any words you remember, and press Enter.'}</p>{/if}
{#if error}<p class="error" role="alert">{error}</p>{/if}
{#if result}
  {#if found.length === 1}
    <!-- Only one book it can be: straight on to its chapters. -->
    {@render chaptersOf(found[0])}
  {:else if found.length}
    <div class="buttons" role="group" aria-label="Matching books">
      {#each found as b}<button onclick={() => openBook(b)}><Icon name="scripture" size={18} />{nameOf(b)}</button>{/each}
    </div>
  {/if}
  {#if found.length && verses.length && !wordsToo}<div class="also"><button onclick={() => (wordsToo = true)}><Icon name="search" size={17} />Look for “{query.trim()}” in the verses</button></div>{/if}
  {#if result.topics.length && !passage}
    <div class="topics" role="group" aria-label="Known passages">
      {#each result.topics as t}<button onclick={() => openTopic(t)}><Icon name="star" /><span><strong>{t.name}</strong><span class="muted">{t.reference.replace('-', '–')}</span></span></button>{/each}
    </div>
  {/if}
  {#if passage}
    <div class="row">
      <h3>{sought < 0 ? passage.title : `${verses[0].book_name} ${verses[0].chapter}`}</h3>
      {#if oneChapter && passageBook}
        <div class="buttons">
          <button onclick={() => turn(-1)} aria-label="Previous chapter" title="Previous chapter"><Icon name="prev" /></button>
          <button onclick={() => turn(1)} aria-label="Next chapter" title="Next chapter"><Icon name="next" /></button>
        </div>
      {/if}
    </div>
  {/if}
  <ul class="rows fill" aria-label="Bible results">
    {#each found.length && !wordsToo ? [] : verses as v, i}
      <li>
        <button class="verse" class:onnow={isLive(v)} class:active={isLive(v)} class:next={isNext(v)} class:picked={i === (picked < 0 ? sought : picked)} aria-label="{ref(v)} {v.text}"
                {@attach scrollTo(i === sought)} onkeydown={(e) => verseKey(e, v)} onclick={(e) => (onsend && isNext(v) && e.detail < 2 ? onsend() : pick(i))} ondblclick={() => onlive(...itemAt(i))}>
          <strong class="num">{oneChapter ? v.verse : ref(v)}</strong><span>{#each marked(v.text) as m}{#if m.hit}<mark>{m.text}</mark>{:else}{m.text}{/if}{/each}</span>{#if isLive(v)}<em>Live</em>{:else if isNext(v)}<em class="soon">Next</em>{/if}
        </button>
        <!-- What can be done with it stands right under it. -->
        {#if onsend && isNext(v)}
          <div class="do">
            <button class="primary" onclick={onsend}><Icon name="monitor" />Show it now<kbd>Enter</kbd></button>
            {#if !passage}<button onclick={() => openChapterOf(v)}><Icon name="scripture" />Open the chapter</button>{/if}
            {#if onadd}<button onclick={() => onadd(itemAt(i)[0])}><Icon name="plus" />{addTo ? `Add to ${addTo}` : 'Add to the service'}</button>{/if}
          </div>
        {/if}
      </li>
    {:else}
      {#if !found.length && !result.topics.length}<li class="empty">No verse found. Try two or three words you are sure of.</li>{/if}
    {/each}
  </ul>
{:else if book}
  <section class="browse">{@render chaptersOf(book)}</section>
{:else if wide}
  <div class="rows fill start">
    <h3>You can type</h3>
    <div class="buttons">
      {#each ['John 3:16', 'rom 8 28', 'the lord is my shepherd', 'fruit of the spirit', 'Yohane 14:6'] as example}
        <button onclick={() => { query = example; enter() }}>{example}</button>{/each}
    </div>
    <p class="muted">Spelling mistakes are fine. Or choose a book on the left.</p>
  </div>
{:else}
  <div class="browse testaments">
    {#each testaments as t}
      <section>
        <h3>{t.name}</h3>
        {@render booksIn(t)}
      </section>
    {/each}
    {#if current?.credit}<p class="credit muted">{current.credit}</p>{/if}
  </div>
{/if}
{#if used.length}
  <div class="used"><span class="muted">Used today</span>{#each used as item (item.title)}<button onclick={() => onshow(item, 0)}>{item.title}</button>{/each}</div>
{/if}
