<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog'
  import { PHOTOS } from './photos'

  // Choosing a picture: one that comes with the app, or a file on this PC.
  // current: the one in use, where that is known; then there can also be none.
  let { onpick, current }: { onpick: (path: string | null) => void; current?: string | null } = $props()

  async function fromPc() {
    const path = await open({ title: 'Choose a picture', filters: [{ name: 'Pictures', extensions: ['png', 'jpg', 'jpeg', 'webp', 'bmp', 'gif'] }] })
    if (path) onpick(path)
  }
</script>

<div class="buttons"><button type="button" class="primary" onclick={fromPc}>From this PC</button>
  {#if current !== undefined}<button type="button" disabled={!current} onclick={() => onpick(null)}>No picture</button>{/if}
</div>
<div class="photos">
  {#each PHOTOS as name}
    <button type="button" class="mini" class:here={current === `photo:${name}`} aria-pressed={current === undefined ? undefined : current === `photo:${name}`} onclick={() => onpick(`photo:${name}`)}>
      <img src="/photos/small/{name}.jpg" alt="" loading="lazy" /><span class="strip">{name[0].toUpperCase() + name.slice(1).replaceAll('-', ' ').replace('bible', 'Bible')}</span>
    </button>
  {/each}
</div>
