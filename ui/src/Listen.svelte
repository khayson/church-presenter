<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { onDestroy } from 'svelte'
  import Icon from './Icon.svelte'
  import { loudness, openMicrophone, Phrases, wav } from './listen'
  import { load, save } from './store'
  import { scriptureItem, type Item, type Verse } from './types'

  // Nothing heard goes live by itself: the operator picks it, as with any other item.
  let { onshow, onlive, onsaved }: { onshow: (item: Item, at: number) => void; onlive: (item: Item, at: number) => void; onsaved: () => void } = $props()

  type Heard = { verses: Verse[]; quoted: boolean }

  let status: 'off' | 'starting' | 'on' = $state('off')
  let error = $state('')
  let behind = $state(false)
  let level = $state(0)
  let lines: string[] = $state.raw([])
  let heard: { item: Item; quoted: boolean }[] = $state.raw([]) // newest first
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

  // Phrases are done one after the other, so the transcript stays in order.
  function hear(phrase: Float32Array | null) {
    if (!phrase) return
    behind = waiting >= 6
    if (behind) return // the computer can't keep up; the newest words matter less than staying near the preacher
    waiting++
    const mine = run
    queue = queue.then(() => understand(phrase, mine)).catch((e) => { if (mine === run) stop(String(e)) }).finally(() => waiting--)
  }

  async function understand(phrase: Float32Array, mine: number) {
    if (mine !== run) return // stopped in the meantime
    const text = await invoke<string>('transcribe', wav(phrase))
    if (!text) return
    lines = [...lines, text].slice(-300)
    const found = await invoke<{ heard: Heard[]; place: unknown }>('detect', { bible: load('bible', 'kjv'), text, place })
    place = found.place
    const items = found.heard.map((h) => ({ item: scriptureItem(h.verses), quoted: h.quoted }))
    for (const { item, quoted } of items) {
      heard = [{ item, quoted }, ...heard.filter((o) => o.item.title !== item.title)].slice(0, 50)
    }
    // Trouble with the disk is no reason to stop listening.
    await invoke('add_line', { text, verses: items.map((i) => i.item.title) }).then(onsaved, (e) => (error = `This transcript is not being saved: ${e}`))
  }

  async function start() {
    const mine = ++run
    status = 'starting'
    error = ''
    behind = false
    phrases = new Phrases()
    const ready = stopped.then(() => invoke('start_speech'))
    queue = ready.then(() => {}, () => {}) // what is said while the model loads waits here, so nothing is lost
    try {
      const opened = await openMicrophone(microphone, (block) => {
        level = loudness(block)
        hear(phrases.push(block))
      }, () => stop('The microphone was unplugged.'))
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
  const newest = (node: HTMLElement) => {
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
      {#each lines as line}<p {@attach newest}>{line}</p>{/each}
      {#if !lines.length && !error}
        <p class="muted">{status === 'on' ? 'Words appear here after each phrase.' : 'Press Start to follow the sermon in English. The sound stays on this computer; the words are kept under Sermons.'}</p>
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
    <header class="head"><h2 id="heard-h">Verses heard</h2></header>
    <div class="scroll">
      {#if heard.length}
        <ul class="rows">
          {#each heard as h (h.item.title)}
            <li class="found">
              <button onclick={() => onshow(h.item, 0)} ondblclick={() => onlive(h.item, 0)} title="Click to preview, double-click to go live">
                <strong>{h.item.title}{#if h.quoted}<em>quoted</em>{/if}</strong>
                <span>{h.item.slides[0].text}</span>
              </button>
              <button class="now" onclick={() => onlive(h.item, 0)} aria-label="Go live with {h.item.title}" title="Go live"><Icon name="play" size={16} /></button>
            </li>
          {/each}
        </ul>
      {:else}
        <p class="empty">Verses the preacher mentions or quotes appear here. You choose what goes on the screen.</p>
      {/if}
    </div>
  </section>
</div>
