<script lang="ts">
  // The top row of the operator window is also its title bar: these take the place of the buttons Windows puts there.
  import { getCurrentWindow } from '@tauri-apps/api/window'
  import { ask } from '@tauri-apps/plugin-dialog'
  import Icon from './Icon.svelte'

  let { showing }: { showing: string } = $props() // what the church sees now, or ''
  const win = getCurrentWindow()
  let full = $state(true)
  const look = async () => (full = await win.isMaximized())
  look()

  async function close() {
    if (showing && !(await ask(`The church is looking at "${showing}". Closing Celer takes it off the projector.`, { title: 'Close Celer?', kind: 'warning', okLabel: 'Close Celer', cancelLabel: 'Keep it open' }))) return
    win.close()
  }
  // A click leaves the keyboard where it was, or Space would press this button instead of showing what is next.
  const stay = (e: MouseEvent) => e.preventDefault()
</script>

<svelte:window onresize={look} />
<div class="window-buttons" role="group" aria-label="Window">
  <button onmousedown={stay} onclick={() => win.minimize()} aria-label="Minimise" title="Minimise"><Icon name="line" size={18} /></button>
  <button onmousedown={stay} onclick={() => win.toggleMaximize()} aria-label={full ? 'Make the window smaller' : 'Maximise'} title={full ? 'Make the window smaller' : 'Maximise'}><Icon name={full ? 'restore' : 'black'} size={16} /></button>
  <button onmousedown={stay} onclick={close} aria-label="Close Celer" title="Close Celer"><Icon name="x" size={18} /></button>
</div>
