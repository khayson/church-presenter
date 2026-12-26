<script lang="ts">
  import { onDestroy } from 'svelte'
  import { invoke } from '@tauri-apps/api/core'
  import { listen } from '@tauri-apps/api/event'
  import Icon from './Icon.svelte'
  import { qr } from './qr'

  // The button in the top row, with how many phones have joined while it is on, and the panel with the code they scan (remote.rs answers them).
  let { onpress }: { onpress: (what: string) => void } = $props()

  let addresses: string[] = $state([]) // empty while it is off
  let on = $state(false)
  let phones = $state(0)
  let error = $state('')
  const pressed = listen<string>('remote', (e) => onpress(e.payload))
  onDestroy(() => pressed.then((stop) => stop()))

  // A new key every time it is turned on, so last week's phones don't come back by themselves. No letters that look alike.
  const newKey = () => [...crypto.getRandomValues(new Uint8Array(8))].map((n) => 'abcdefghjkmnpqrstuvwxyz23456789'[n % 31]).join('')
  async function turnOn() {
    error = ''
    try {
      addresses = await invoke<string[]>('start_remote', { key: newKey() })
      on = true
    } catch (e) { error = String(e) }
  }
  async function turnOff() {
    await invoke('stop_remote')
    on = false
    phones = 0
  }
  $effect(() => {
    if (!on) return
    const timer = setInterval(async () => (phones = await invoke<number>('remote_phones')), 2000)
    return () => clearInterval(timer)
  })
  const squares = $derived(addresses.length ? qr(addresses[0]).flatMap((row, y) => row.flatMap((dark, x) => (dark ? [`M${x + 4} ${y + 4}h1v1h-1z`] : []))).join('') : '')
</script>

<button popovertarget="phone" title="Phone remote: change the slides from a phone" aria-label={on ? `Phone remote, ${phones} joined` : 'Phone remote'}><Icon name="phone" />{#if on}<span class="num">{phones}</span>{/if}</button>
<div id="phone" class="popover phone" popover>
  <h2>Phone remote</h2>
  {#if on && squares}
    <svg viewBox="0 0 37 37" shape-rendering="crispEdges" role="img" aria-label="The code to scan"><rect width="37" height="37" fill="#fff" /><path d={squares} fill="#000" /></svg>
    <p>Scan this with the phone's camera. Or type this address:<br /><strong class="address">{addresses[0].replace('http://', '')}</strong></p>
    <p class="muted">The phone must be on the same Wi-Fi as this computer. No internet is needed. If the page doesn't open, press Allow when Windows asks about Celer, then scan again.</p>
    {#if addresses.length > 1}<p class="muted">Still nothing? This computer is on more than one network. Try {#each addresses.slice(1) as a, i}{i ? ' or ' : ''}<span class="address">{a.replace('http://', '')}</span>{/each}.</p>{/if}
    <p class="muted">Everyone with this code can change the screen until you turn it off.</p>
    <button onclick={turnOff}>Turn off for all phones</button>
  {:else if on}
    <p>This computer is not on a network. Connect it to the church Wi-Fi, or turn on its Mobile hotspot in Windows, then try again.</p>
    <button onclick={async () => { await turnOff(); await turnOn() }}>Try again</button>
  {:else}
    <p>The preacher or the song leader moves the slides from their own phone: Next, Back and Black. Nothing to install, and no internet needed.</p>
    {#if error}<p class="error" role="alert">{error}</p>{/if}
    <button class="primary" onclick={turnOn}>Turn on</button>
  {/if}
</div>
