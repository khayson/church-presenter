<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { listen } from '@tauri-apps/api/event'
  import { fileName, fit, type Output, type Slide } from './types'

  let out: Output | null = $state.raw(null)
  let now = $state(new Date())

  invoke<Output>('get_output').then((v) => (out = v))
  listen<Output>('output', (e) => (out = e.payload))
  setInterval(() => (now = new Date()), 1000)

  // What the preacher and singers need to know about a slide: its name and its words (or the file for a picture or video).
  const name = (s: Slide) => [s.label, s.caption].filter(Boolean).join(', ')
  const words = (s: Slide) => s.text || (s.media ? fileName(s.media) : '')
</script>

<main class="stage">
  <header>
    <span class="state">{out?.black ? 'Projector is black' : out?.logo ? 'Logo is showing' : ''}</span>
    <time>{now.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}</time>
  </header>
  <section class="current">
    {#if out?.slide}<small>{name(out.slide)}</small><p style:--f={fit(words(out.slide), 6, 108, 33)}>{words(out.slide)}</p>{/if}
  </section>
  <section class="next">
    {#if out?.next}<small>Next{name(out.next) ? `: ${name(out.next)}` : ''}</small><p style:--f={fit(words(out.next), 6, 160, 28)}>{words(out.next)}</p>{/if}
  </section>
</main>
