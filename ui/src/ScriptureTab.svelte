<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { tick, untrack } from 'svelte'
  import { inContext, type Where } from './context'
  import Icon from './Icon.svelte'
  import { load, save } from './store'
  import { fit, ref, scriptureItem, selectionItem, versesTitle, type Item, type Verse } from './types'

  // onshow: put an item in Preview at a slide; onlive: send it straight to Live.
  // onsend: Enter was pressed a second time, or Space, after a verse was typed. wide: the Bible screen, with the books always beside the text.
  // up and soon: the verses on the projector and the ones that come next, so the list can mark them. used: passages shown before.
  // active: its screen is in front. It is only hidden otherwise, so it is found again as it was left.
  let { active, onshow, onlive, onsend, onadd, addTo = '', up = [], soon = [], used = [], wide = false }: {
    active: boolean; onshow: (item: Item, at: number) => void; onlive: (item: Item, at: number) => void; up?: Verse[]; soon?: Verse[]; used?: Item[]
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
      await again()
    } catch (e) {
      error = String(e)
    }
  }

  // Preview is changed too, so the operator sees at once what two languages look like. Live stays as it is.
  async function chooseSecond(id: string) {
    second = id
    await again()
  }

  // Another Bible, or a second one: the list and what is chosen or next are taken from it as well, to compare them at once.
  async function again() {
    const was = verses[picked]
    await renew()
    const { found, missing } = await fresh(chosen.length ? chosen : was ? [was] : [])
    if (chosen.length) choose(found)
    else if (found.length) {
      // By its number, not its place in the list: newer translations leave a few verses out.
      const i = verses.findIndex((v) => isIt(v, found[0]))
      if (i >= 0) pick(i)
    }
    if (missing.length) error = `${missing.map(ref).join(', ')} is not in this Bible. Some newer translations leave out verses that the oldest copies don't have.`
  }
  // The list, from the Bible that is chosen now.
  async function renew() {
    if (several(query)) result = { ...result!, verses: (await fresh(verses)).found }
    else if (query.trim()) await search(true)
  }
  // Prepare has a Bible page of its own. When another Bible was chosen there, this one follows; what is Next stays as it is.
  async function follow() {
    const now = load('bible', bible), under = load('secondBible', second)
    language = load('bookLanguage', language)
    if (now === bible && under === second) return
    bible = now
    second = under
    try {
      books = await invoke<Book[]>('books', { bible })
      await renew()
      chosen = (await fresh(chosen)).found
    } catch (e) {
      error = String(e)
    }
  }
  $effect(() => { if (active) untrack(follow) })
  // The same verses from the Bible that is chosen now.
  async function fresh(list: Verse[]) {
    const name = (v: Verse) => books.find(([n]) => n === v.book)![1][0]
    const got = await Promise.all(list.map(async (v) =>
      (await ask(`${name(v)} ${v.chapter}:${v.verse}`)).verses.find((n) => n.book === v.book && n.chapter === v.chapter && n.verse === v.verse)))
    return { found: got.filter((v) => !!v), missing: list.filter((_, i) => !got[i]) }
  }

  const testaments = $derived([
    { name: 'Old Testament', books: books.filter(([n]) => n <= 39) },
    { name: 'New Testament', books: books.filter(([n]) => n > 39) },
  ])
  const nameOf = (b: Book) => b[1][language]
  const verses = $derived(result?.verses ?? [])
  let mixed = $state(false) // the list is not one run of verses
  const passage = $derived(result?.passage && verses.length ? { ...scriptureItem(verses), ...(mixed ? { title: versesTitle(verses) } : {}) } : null) // a reference: the verses form one item
  const passageBook = $derived(passage ? books.find(([n]) => n === verses[0].book) : null)
  const found = $derived(books.filter(([n]) => result?.books.includes(n)))

  let latest = 0 // the newest search; answers to older ones are thrown away
  let timer: ReturnType<typeof setTimeout>

  // Where the Bible is open: the book that was chosen or the chapter in the list, or else what the church sees.
  let open_ = $state.raw<{ book: Book; chapter: number | null; last: number } | null>(null)
  const at = $derived.by(() => {
    const v = up[0] ?? soon[0], b = v && books.find(([n]) => n === v.book)
    return open_ ?? (b ? { book: b, chapter: v.chapter, last: 176 } : null)
  })
  const where = $derived<Where | null>(at && { name: nameOf(at.book), chapter: at.chapter, chapters: at.book[2], last: at.last })

  const ask = (q: string) => invoke<Result>('search', { bible, second: second || null, query: q, near: at?.book[0] ?? null })

  // While typing, only the list changes. Enter also puts the first verse in Preview.
  async function search(typing: boolean) {
    clearTimeout(timer)
    // Of "rom 8:28; john 3:16" the last one is being typed.
    const parts = several(query)
    const q = inContext((parts?.at(-1) ?? query).trim(), where)
    mixed = q.includes(',')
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
  // "rom 8:28; john 3:16", "john 3:16 and 18": several references at once, or null.
  function several(typed: string): string[] | null {
    const parts = typed.split(/\s*(?:;|&|\+|\band\b)\s*/i).filter(Boolean)
    return parts.length > 1 && parts.every((p) => /\d/.test(p)) ? parts : null
  }
  async function enterSeveral(parts: string[]) {
    const all: Verse[] = []
    let here = where
    for (const part of parts) {
      const r = await ask(inContext(part.trim(), here))
      if (!r.passage) { error = `“${part.trim()}” is no reference.`; return }
      all.push(...r.verses)
      const v = r.verses.at(-1)!, b = books.find(([n]) => n === v.book)!
      here = { name: nameOf(b), chapter: v.chapter, chapters: b[2], last: 176 }
    }
    latest++
    error = ''
    mixed = true
    sought = picked = -1
    result = { passage: true, verses: arranged(all), books: [], guessed: false, topics: [] }
    choose([...chosen, ...all])
    ready = !!onsend
    field.select()
  }

  // Several verses, from one chapter or from anywhere. They are Next together, on one slide or on one each.
  let chosen: Verse[] = $state.raw([])
  let together: boolean = $state(load('together', true))
  $effect(() => save('together', together))
  let lastChosen = -1
  const isChosen = (v: Verse) => chosen.some((c) => isIt(v, c))
  // Each once; those of one chapter in the order of the Bible, the chapters in the order they were chosen.
  function arranged(list: Verse[]): Verse[] {
    const once = list.filter((v, i) => list.findIndex((o) => isIt(v, o)) === i)
    const place = (v: Verse) => once.findIndex((o) => o.book === v.book && o.chapter === v.chapter)
    return once.toSorted((a, b) => place(a) - place(b) || a.verse - b.verse)
  }
  function choose(list: Verse[]) {
    chosen = arranged(list)
    if (chosen.length) onshow(selectionItem(chosen, together), 0)
  }
  function toggle(i: number) {
    const v = verses[i]
    // The verse that was clicked before is meant too, so "click one, Ctrl+click another" gives two.
    const start = !chosen.length && picked >= 0 && picked !== i ? [verses[picked]] : chosen
    lastChosen = i
    if (isChosen(v)) choose(chosen.filter((c) => !isIt(v, c)))
    else choose([...start, v])
    picked = -1
  }
  function upTo(i: number) {
    const from = lastChosen >= 0 ? lastChosen : picked >= 0 ? picked : i
    choose([...chosen, ...verses.slice(Math.min(from, i), Math.max(from, i) + 1)])
    lastChosen = i
    picked = -1
  }
  function clicked(e: MouseEvent, i: number) {
    if (e.shiftKey) upTo(i)
    else if (e.ctrlKey || chosen.length) toggle(i)
    else if (onsend && isNext(verses[i]) && e.detail < 2) onsend()
    else pick(i)
  }
  // Once the church sees them, the next click starts anew. Only when what is up changes, or a verse that is up could not be chosen again.
  $effect(() => {
    const now = up
    untrack(() => { if (now.length && now.every(isChosen)) chosen = [] })
  })
  const crowded = $derived(together && chosen.length > 1 && fit(selectionItem(chosen, true).slides[0].text, 10, 74, 40) < 3.2)

  async function enter() {
    if (ready && onsend) return onsend()
    const parts = several(query)
    if (parts) return enterSeveral(parts).catch((e) => (error = String(e)))
    await search(true)
    if (result && !passage && found.length) return openBook(found[0])
    // "love is patient" is no verse of this Bible, but everybody knows which one is meant.
    if (result && !passage && result.topics.length && (result.guessed || !verses.length)) return openTopic(result.topics[0])
    if (!verses.length) return
    // A few verses typed at once ("8:28-30") are a selection too, and so is one more while others are chosen.
    const few = passage && sought < 0 && verses.length <= 4 && /[-,–]/.test(query)
    if (passage && (chosen.length || few)) choose([...chosen, ...(sought >= 0 ? [verses[sought]] : verses)])
    else pick(Math.max(sought, 0))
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
  const isLive = (v: Verse) => up.some((u) => isIt(v, u))
  const isNext = (v: Verse) => soon.some((s) => isIt(v, s)) && (!isLive(v) || soon.length > 1)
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
    if (e.key !== 'Enter' || !onsend || !isNext(v) || (chosen.length && !isChosen(v))) return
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
  <select aria-label="Second Bible" title="Show every verse from two Bibles, one under the other" value={second} onchange={(e) => chooseSecond(e.currentTarget.value)}>
    <option value="">One Bible</option>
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
{#if onsend}<p class="muted tip" role="status">{chosen.length ? `${chosen.length} chosen. Click more, or type another and press Enter.` : ready && soon.length ? 'Press Enter again and the church sees it.' : result?.guessed && passage ? `Did you mean ${sought >= 0 ? ref(verses[sought]) : passage.title}?` : result?.guessed && verses.length ? 'No verse has exactly these words. These are the nearest.' : passage ? 'Click a verse, or type its number. For several, tick their circles.' : found.length ? 'Choose the chapter, or type it.' : result ? `${verses.length} verse${verses.length === 1 ? '' : 's'} found${at && verses.some((v) => v.book === at.book[0]) && verses.some((v) => v.book !== at.book[0]) ? `, ${where!.name} first` : ''}` : book ? 'Choose the chapter, or type it.' : 'Type a verse or any words you remember, and press Enter.'}</p>{/if}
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
      <li class:ticked={isChosen(v)}>
        <button class="tick" aria-pressed={isChosen(v)} aria-label="Choose {ref(v)}" title="Choose this one too (Ctrl+click; Shift+click for all up to here)" onclick={() => toggle(i)}>{#if isChosen(v)}<Icon name="done" size={16} />{/if}</button>
        <button class="verse" class:onnow={isLive(v)} class:active={isLive(v)} class:next={isNext(v)} class:picked={i === (picked < 0 ? sought : picked)} aria-label="{ref(v)} {v.text}"
                {@attach scrollTo(i === sought)} onkeydown={(e) => verseKey(e, v)} onclick={(e) => clicked(e, i)} ondblclick={(e) => { if (!chosen.length && !e.ctrlKey && !e.shiftKey) onlive(...itemAt(i)) }}>
          <strong class="num">{oneChapter ? v.verse : ref(v)}</strong><span>{#each marked(v.text) as m}{#if m.hit}<mark>{m.text}</mark>{:else}{m.text}{/if}{/each}</span>{#if isLive(v)}<em>Live</em>{:else if isNext(v)}<em class="soon">Next</em>{/if}
        </button>
        <!-- What can be done with it stands right under it. -->
        {#if onsend && isNext(v) && !chosen.length}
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
{#if chosen.length}
  <div class="tray" role="group" aria-label="Chosen verses">
    <div class="names">
      {#each chosen as v (v.bible + ref(v))}<button onclick={() => choose(chosen.filter((c) => c !== v))} title="Take it out">{ref(v)}<Icon name="x" size={14} /></button>{/each}
    </div>
    {#if chosen.length > 1}
      <div class="languages" role="group" aria-label="On the screen">
        <button aria-pressed={together} onclick={() => { together = true; choose(chosen) }}>On one slide</button>
        <button aria-pressed={!together} onclick={() => { together = false; choose(chosen) }}>One after another</button>
      </div>
      {#if crowded}<p class="muted">So many words get small on one slide. One after another is easier to read.</p>{/if}
    {/if}
    <div class="buttons">
      {#if onsend}<button class="primary" onclick={onsend}><Icon name="monitor" />{chosen.length > 1 ? 'Show them now' : 'Show it now'}</button>{/if}
      {#if onadd}<button onclick={() => { onadd(selectionItem(chosen, together)) }}><Icon name="plus" />{addTo ? `Add to ${addTo}` : 'Add to the service'}</button>{/if}
      <button onclick={() => (chosen = [])}>Choose none</button>
    </div>
  </div>
{/if}
{#if used.length}
  <div class="used"><span class="muted">Used today</span>{#each used as item (item.title)}<button onclick={() => onshow(item, 0)}>{item.title}</button>{/each}</div>
{/if}
