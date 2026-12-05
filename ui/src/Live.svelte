<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { listen } from '@tauri-apps/api/event'
  import Screen from './Screen.svelte'
  import type { Live } from './types'

  let live: Live | null = $state.raw(null)

  invoke<Live | null>('get_live').then((v) => (live = v))
  listen<Live | null>('live', (e) => (live = e.payload))
</script>

<!-- No hint: the congregation sees plain black when nothing is live. -->
<main class="live"><Screen slide={live?.slide ?? null} /></main>
