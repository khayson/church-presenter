<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { listen } from '@tauri-apps/api/event'
  import { ref, type Verse } from './verse'

  let query = $state('')
  let results: Verse[] = $state.raw([]) // raw: plain objects, no deep proxy needed
  let selected: Verse | null = $state.raw(null)
  let live: Verse | null = $state.raw(null)
  let error = $state('')

  invoke<Verse | null>('get_live').then((v) => (live = v))
  listen<Verse | null>('live', (e) => (live = e.payload))

  async function search(e: SubmitEvent) {
    e.preventDefault()
    error = ''
    try {
      results = await invoke<Verse[]>('search', { query })
      selected = results[0] ?? null
      if (!results.length) error = 'No verses found.'
    } catch (err) {
      error = String(err)
    }
  }

  const goLive = (verse: Verse | null) => invoke('go_live', { verse })

  async function step(forward: boolean) {
    if (!live) return
    const verse = await invoke<Verse | null>('adjacent', { verse: live, forward })
    if (verse) {
      live = verse // update now so a quick second press steps from here
      goLive(verse)
    }
  }

  // Enter (in the search box) = search + preview; Ctrl+Enter = Go Live; Esc = Clear; Up/Down = step Live.
  function onkeydown(e: KeyboardEvent) {
    if (e.key === 'Enter' && e.ctrlKey) goLive(selected)
    else if (e.key === 'Escape') goLive(null)
    else if (e.key === 'ArrowUp') step(false)
    else if (e.key === 'ArrowDown') step(true)
    else return
    e.preventDefault()
  }
</script>

<svelte:window {onkeydown} />

<main class="operator">
  <section class="left">
    <form onsubmit={search}>
      <!-- svelte-ignore a11y_autofocus -->
      <input bind:value={query} placeholder="John 3:16, Yohane 3:16, or words to search" aria-label="Search" autofocus />
      <button type="submit">Search</button>
    </form>
    {#if error}<p class="error" role="alert">{error}</p>{/if}
    <ul class="results" aria-label="Results">
      {#each results as v (ref(v))}
        <li>
          <button class:active={v === selected} onclick={() => (selected = v)} ondblclick={() => goLive(v)}>
            <strong>{ref(v)}</strong> {v.text}
          </button>
        </li>
      {/each}
    </ul>
  </section>

  <section class="right">
    <h2>Preview</h2>
    <div class="screen">
      {#if selected}<p>{selected.text}</p><small>{ref(selected)}</small>{/if}
    </div>
    <div class="actions">
      <button class="go" disabled={!selected} onclick={() => goLive(selected)}>Go Live</button>
      <button onclick={() => goLive(null)}>Clear</button>
    </div>
    <p class="keys">Enter search · Ctrl+Enter go live · Esc clear · ↑↓ previous/next verse</p>
    <h2>Live</h2>
    <div class="screen">
      {#if live}<p>{live.text}</p><small>{ref(live)}</small>{/if}
    </div>
  </section>
</main>
