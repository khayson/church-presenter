<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { onDestroy } from 'svelte'
  import Icon from './Icon.svelte'
  import { Auto, BLOCK, loudness, openMicrophone, Phrases, wav } from './listen'
  import { load, save } from './store'
  import { scriptureItem, type Item, type Verse } from './types'

  // onheard projects by itself, in automatic mode; onsure is a verse that was clearly named while the operator decides;
  // the others are the operator's clicks. isLive and isNext say whether an item is up, or comes next.
  let { isLive, isNext, onshow, onlive, onheard, onsure, onsaved }: {
    isLive: (item: Item) => boolean; isNext: (item: Item) => boolean; onsure: (item: Item) => void
    onshow: (item: Item, at: number) => void; onlive: (item: Item, at: number) => void
    onheard: (item: Item, quoted: boolean) => void; onsaved: () => void
  } = $props()

  type Passage = { item: Item; title: string; quoted: boolean; whole: boolean }

  let status: 'off' | 'starting' | 'on' = $state('off')
  let error = $state('')
  let behind = $state(false)
  let level = $state(0)
  let lines: { text: string; heard: Passage[] }[] = $state.raw([]) // each verse where it was said
  let saying = $state('') // the phrase being spoken now; its words can still change
  let sayingHeard: Passage[] = $state.raw([])
  let automatic: boolean = $state(load('automatic', false))
  $effect(() => save('automatic', automatic))
  let auto = new Auto()
  let microphones: MediaDeviceInfo[] = $state.raw([])
  let microphone: string = $state(load('microphone', ''))
  $effect(() => save('microphone', microphone))

  let place: unknown = {} // the book and chapter the preacher is in; made and read by detect in Rust
  let close: (() => void) | null = null
  let phrases = new Phrases()
  let waiting = 0
  let run = 0 // goes up with every start and stop, so a start that was cancelled halfway notices
  let queue = Promise.resolve()
  let stopped: Promise<unknown> = Promise.resolve() // the engine must be gone before it is started again

  let sinceLook = 0 // blocks since the engine last looked at the unfinished phrase
  function listen(block: Float32Array) {
    level = loudness(block)
    const phrase = phrases.push(block)
    sinceLook++
    if (phrase) return hear(phrase, true)
    // While somebody is still speaking, look every 0.7 seconds, but only when the engine has nothing else to do.
    if (sinceLook < 7 || waiting || status !== 'on') return
    const soFar = phrases.soFar()
    if (soFar && soFar.length >= 8 * BLOCK) hear(soFar, false)
  }

  // Done one after the other, so the transcript stays in order.
  function hear(phrase: Float32Array, finished: boolean) {
    sinceLook = 0
    behind = waiting >= 6
    if (behind) return // the computer can't keep up; the newest words matter less than staying near the preacher
    waiting++
    const mine = run
    queue = queue.then(() => understand(phrase, finished, mine)).catch((e) => { if (mine === run) stop(String(e)) }).finally(() => waiting--)
  }

  async function understand(phrase: Float32Array, finished: boolean, mine: number) {
    if (mine !== run) return // stopped in the meantime
    const text = await invoke<string>('transcribe', wav(phrase))
    const found = await invoke<{ heard: { verses: Verse[]; quoted: boolean; whole: boolean }[]; place: unknown }>(
      'detect', { bible: load('bible', 'kjv'), second: load('secondBible', '') || null, text, place })
    if (mine !== run) return // stop() has kept the words
    const passages = found.heard.map(({ verses, quoted, whole }) => {
      const item = scriptureItem(verses)
      return { item, title: item.title, quoted, whole }
    })
    const next = auto.next(passages, finished)
    if (next && automatic) onheard(next.item, next.quoted)
    else if (next && !next.quoted) onsure(next.item)
    if (!finished) {
      saying = text
      sayingHeard = passages
      return
    }
    saying = ''
    sayingHeard = []
    if (!text) return
    place = found.place
    lines = [...lines, { text, heard: passages }].slice(-300)
    await keep(text, passages)
  }

  // Trouble with the disk is no reason to stop listening.
  const keep = (text: string, passages: Passage[]) => invoke('add_line', { text, verses: passages.map((p) => p.title) })
    .then(onsaved, (e) => { error = `This transcript is not being saved: ${e}` })

  async function start() {
    const mine = ++run
    status = 'starting'
    error = ''
    behind = false
    phrases = new Phrases()
    auto = new Auto()
    const ready = stopped.then(() => invoke('start_speech'))
    queue = ready.then(() => {}, () => {}) // what is said while the model loads waits here, so nothing is lost
    try {
      const opened = await openMicrophone(microphone, listen, () => stop('The microphone was unplugged.'))
      if (mine !== run) return opened()
      close = opened
      // Names are only given once the microphone is allowed.
      microphones = (await navigator.mediaDevices.enumerateDevices()).filter((d) => d.kind === 'audioinput')
      await ready
      if (mine === run) status = 'on' // otherwise stop() has already told the engine to stop
    } catch (e) {
      if (mine !== run) return
      const name = e instanceof DOMException ? e.name : ''
      stop(name === 'NotAllowedError' ? 'The microphone is not allowed. Press Start again and choose Allow, or check Privacy, Microphone in Windows Settings.'
        : name === 'NotFoundError' ? 'No microphone is connected.' : e instanceof Error ? e.message : String(e))
    }
  }

  function stop(why = '') {
    run++
    close?.()
    close = null
    if (status !== 'off') stopped = invoke('stop_speech')
    status = 'off'
    level = 0
    if (saying) { // stopped in the middle of a phrase
      lines = [...lines, { text: saying, heard: sayingHeard }].slice(-300)
      keep(saying, sayingHeard)
    }
    saying = ''
    sayingHeard = []
    if (why) error = why
  }
  onDestroy(() => stop())

  async function change(id: string) {
    microphone = id
    if (status !== 'on') return
    stop()
    start()
  }

  // Keeps the newest words in view, unless the operator scrolled up to read.
  // text is only there to run it again when the words change.
  const newest = (text: string) => (node: HTMLElement) => {
    const box = node.closest('.scroll')!
    if (box.scrollHeight - box.scrollTop - box.clientHeight < 160) node.scrollIntoView({ block: 'nearest' })
  }
</script>

{#snippet verse(h: Passage)}
  <button class="heard" class:next={isNext(h.item)} class:onair={isLive(h.item)} onclick={() => onshow(h.item, 0)} ondblclick={() => onlive(h.item, 0)}
          title="Click: it waits in Next. Double-click: the church sees it at once">
    <span class="top"><strong>{h.title}</strong>{#if isLive(h.item)}<em>Live</em>{:else if isNext(h.item)}<em class="soon">Next</em>{:else}<span class="muted">Make next</span>{/if}</span>
    <span class="words">{(h.quoted ? 'Quoted: ' : '') + h.item.slides[0].text}</span>
  </button>
{/snippet}

<section class="listening" aria-labelledby="said-h">
  <header><h2 id="said-h">Listening</h2><span class="muted" role="status">{status === 'on' ? 'On' : status === 'starting' ? 'Getting ready…' : 'Off'}</span>
    <meter min="0" max="0.3" value={level} aria-label="Microphone level"></meter></header>
  <div class="scroll said">
    {#if error}<p class="error" role="alert">{error}</p>{/if}
    {#if behind}<p class="error" role="alert">This computer can't keep up, so some words were skipped.</p>{/if}
    {#each lines as line}<p {@attach newest(line.text)}>{line.text}</p>{#each line.heard as h}{@render verse(h)}{/each}{/each}
    {#if saying}<p {@attach newest(saying)}>{saying.replace(/[.,…]+$/, '')}…</p>{#each sayingHeard as h}{@render verse(h)}{/each}{/if}
    {#if !lines.length && !saying && !error}
      <p class="muted">{status === 'on' ? 'Words appear here as they are spoken.' : 'Press Start when the sermon begins. The words appear here, and every verse the preacher names is found for you.'}</p>
    {/if}
  </div>
  <footer>
    {#if status === 'off'}
      <button class="primary" onclick={start}><Icon name="mic" />Start</button>
    {:else}
      <button onclick={() => stop()}>Stop</button>
    {/if}
    <div class="languages" role="group" aria-label="Verses that are heard">
      <span class="muted">Verses heard</span>
      <button aria-pressed={!automatic} onclick={() => (automatic = false)} title="A verse that is heard waits in Next until you send it">Wait in Next</button>
      <button aria-pressed={automatic} onclick={() => (automatic = true)} title="Verses go on the screen as soon as they are heard">Show at once</button>
    </div>
    {#if microphones.length > 1}
      <select value={microphones.some((m) => m.deviceId === microphone) ? microphone : microphones[0].deviceId} aria-label="Microphone"
              disabled={status === 'starting'} onchange={(e) => change(e.currentTarget.value)}>
        {#each microphones as m}<option value={m.deviceId}>{m.label}</option>{/each}
      </select>
    {/if}
  </footer>
</section>
