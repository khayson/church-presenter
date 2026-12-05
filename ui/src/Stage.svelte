<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { listen } from '@tauri-apps/api/event'
  import { ref, type Verse } from './verse'

  let live: Verse | null = $state.raw(null)
  let next: Verse | null = $state.raw(null)
  let now = $state(new Date())

  async function show(v: Verse | null) {
    live = v
    const n = v && (await invoke<Verse | null>('adjacent', { verse: v, forward: true }))
    if (live === v) next = n // ignore a slow answer if the operator has already moved on
  }

  invoke<Verse | null>('get_live').then(show)
  listen<Verse | null>('live', (e) => show(e.payload))
  setInterval(() => (now = new Date()), 1000)
</script>

<main class="stage">
  <time>{now.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}</time>
  <section class="current">
    {#if live}<small>{ref(live)}</small><p>{live.text}</p>{/if}
  </section>
  <section class="next">
    {#if next}<small>Next: {ref(next)}</small><p>{next.text}</p>{/if}
  </section>
</main>
