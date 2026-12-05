<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { listen } from '@tauri-apps/api/event'
  import { fit, type Live } from './types'

  let live: Live | null = $state.raw(null)
  let now = $state(new Date())

  invoke<Live | null>('get_live').then((v) => (live = v))
  listen<Live | null>('live', (e) => (live = e.payload))
  setInterval(() => (now = new Date()), 1000)
</script>

<main class="stage">
  <time>{now.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}</time>
  <section class="current">
    {#if live}<small>{live.slide.caption}</small><p style:--f={fit(live.slide.text)}>{live.slide.text}</p>{/if}
  </section>
  <section class="next">
    {#if live?.next}<small>Next{live.next.caption ? `: ${live.next.caption}` : ''}</small><p style:--f={fit(live.next.text)}>{live.next.text}</p>{/if}
  </section>
</main>
