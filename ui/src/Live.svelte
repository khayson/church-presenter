<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { listen } from '@tauri-apps/api/event'
  import Screen from './Screen.svelte'
  import type { Output } from './types'

  let out: Output | null = $state.raw(null)

  invoke<Output>('get_output').then((v) => (out = v))
  listen<Output>('output', (e) => (out = e.payload))
</script>

<!-- No hint: the congregation sees plain black when nothing is live. -->
<main class="live">
  <Screen slide={out?.slide ?? null} black={out?.black} logo={out?.logo} alert={out?.alert}
    theme={out?.theme} paused={out?.paused} restarts={out?.restarts} video="sound" />
</main>
