<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { onDestroy } from 'svelte'
  import Icon from './Icon.svelte'
  import { Auto, BLOCK, loudness, openMicrophone, Phrases, wav } from './listen'
  import { load, save } from './store'
  import { scriptureItem, type Item, type Verse } from './types'

  // onheard projects by itself, in automatic mode; the others are the operator's clicks.
  let { onshow, onlive, onheard, onsaved }: {
    onshow: (item: Item, at: number) => void; onlive: (item: Item, at: number) => void
    onheard: (item: Item, quoted: boolean) => void; onsaved: () => void
  } = $props()

  type Passage = { item: Item; title: string; quoted: boolean; whole: boolean }

  let status: 'off' | 'starting' | 'on' = $state('off')
  let error = $state('')
  let behind = $state(false)
  let level = $state(0)
  let lines: string[] = $state.raw([])
  let saying = $state('') // the phrase being spoken now; its words can still change
  let sayingHeard: Passage[] = $state.raw([])
  let heard: Passage[] = $state.raw([]) // from finished phrases, newest first
  const shown = $derived(newestFirst(sayingHeard, heard))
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

  function newestFirst(more: Passage[], old: Passage[]) {
    const all = [...more.toReversed(), ...old]
    return all.filter((p, i) => all.findIndex((q) => q.title === p.title) === i).slice(0, 50) // each once
  }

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
    if (!finished) {
      saying = text
      sayingHeard = passages
      return
    }
    saying = ''
    sayingHeard = []
    if (!text) return
    place = found.place
    lines = [...lines, text].slice(-300)
    heard = newestFirst(passages, heard)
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
      lines = [...lines, saying].slice(-300)
      keep(saying, sayingHeard)
    }
    saying = ''
    heard = newestFirst(sayingHeard, heard)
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

<div class="listen">
  <section class="panel" aria-labelledby="said-h">
    <header class="head"><h2 id="said-h">Transcript</h2>
      <span class="muted" role="status">{status === 'on' ? 'Listening' : status === 'starting' ? 'Getting ready…' : ''}</span></header>
    <div class="scroll said">
      {#if error}<p class="error" role="alert">{error}</p>{/if}
      {#if behind}<p class="error" role="alert">This computer can't keep up, so some words were skipped.</p>{/if}
      {#each lines as line}<p {@attach newest(line)}>{line}</p>{/each}
      {#if saying}<p {@attach newest(saying)}>{saying.replace(/[.,…]+$/, '')}…</p>{/if}
      {#if !lines.length && !saying && !error}
        <p class="muted">{status === 'on' ? 'Words appear here as they are spoken.' : 'Press Start to follow the sermon in English. The sound stays on this computer; the words are kept under Sermons.'}</p>
      {/if}
    </div>
    <footer class="mic">
      {#if status === 'off'}
        <button class="primary" onclick={start}><Icon name="mic" />Start</button>
      {:else}
        <button onclick={() => stop()}>Stop</button>
      {/if}
      <meter min="0" max="0.3" value={level} aria-label="Microphone level"></meter>
      {#if microphones.length > 1}
        <select value={microphones.some((m) => m.deviceId === microphone) ? microphone : microphones[0].deviceId} aria-label="Microphone"
                disabled={status === 'starting'} onchange={(e) => change(e.currentTarget.value)}>
          {#each microphones as m}<option value={m.deviceId}>{m.label}</option>{/each}
        </select>
      {/if}
    </footer>
  </section>

  <section class="panel" aria-labelledby="heard-h">
    <header class="head"><h2 id="heard-h">Verses heard</h2>
      <div class="languages" role="group" aria-label="Projecting verses">
        <button aria-pressed={!automatic} onclick={() => (automatic = false)} title="Nothing goes on the screen until you choose it">Manual</button>
        <button aria-pressed={automatic} onclick={() => (automatic = true)} title="Verses go on the screen as soon as they are heard">Auto</button>
      </div></header>
    <div class="scroll">
      {#if shown.length}
        <ul class="rows">
          {#each shown as h (h.title)}
            <li class="found">
              <button onclick={() => onshow(h.item, 0)} ondblclick={() => onlive(h.item, 0)} title="Click to preview, double-click to go live">
                <strong>{h.title}{#if h.quoted}<em>quoted</em>{/if}</strong>
                <span>{h.item.slides[0].text}</span>
              </button>
              <button class="now" onclick={() => onlive(h.item, 0)} aria-label="Go live with {h.title}" title="Go live"><Icon name="play" size={16} /></button>
            </li>
          {/each}
        </ul>
      {:else}
        <p class="empty">Verses the preacher mentions or quotes appear here. {automatic ? 'They go on the screen by themselves.' : 'You choose what goes on the screen.'}</p>
      {/if}
    </div>
  </section>
</div>
