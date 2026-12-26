<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { listen } from '@tauri-apps/api/event'
  import { fade } from 'svelte/transition'
  import Screen from './Screen.svelte'
  import type { Output } from './types'

  const calm = matchMedia('(prefers-reduced-motion: reduce)').matches
  let out: Output | null = $state.raw(null)
  let width = $state(16), height = $state(9)

  invoke<Output>('get_output').then((v) => (out = v))
  listen<Output>('output', (e) => (out = e.payload))
</script>

<svelte:window bind:innerWidth={width} bind:innerHeight={height} />
<!-- No hint: the congregation sees plain black when nothing is live. The new slide fades in over the old one, which stays until it is covered. -->
<main class="live">
  {#each [{ slide: out?.slide ?? null, theme: out?.theme ?? null }] as now (JSON.stringify(now))}
    <div class="layer" in:fade={{ duration: calm ? 0 : 350 }} out:fade={{ delay: calm ? 0 : 350, duration: 0 }}>
      <Screen slide={now.slide} black={out?.black} logo={out?.logo} alert={out?.alert}
        theme={now.theme} paused={out?.paused} restarts={out?.restarts} video="sound" taller={Math.max(0, (100 * height) / width - 56.25)} />
    </div>
  {/each}
</main>
