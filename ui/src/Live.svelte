<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { listen } from '@tauri-apps/api/event'
  import { ref, type Verse } from './verse'

  let live: Verse | null = $state(null)

  invoke<Verse | null>('get_live').then((v) => (live = v))
  listen<Verse | null>('live', (e) => (live = e.payload))
</script>

<main class="live">
  {#if live}
    <p>{live.text}</p>
    <small>{ref(live)}</small>
  {/if}
</main>
