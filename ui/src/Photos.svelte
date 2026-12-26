<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog'
  import { PHOTOS } from './photos'

  // Choosing a picture: one that comes with the app, or a file on this PC.
  let { onpick }: { onpick: (path: string) => void } = $props()

  async function fromPc() {
    const path = await open({ title: 'Choose a picture', filters: [{ name: 'Pictures', extensions: ['png', 'jpg', 'jpeg', 'webp', 'bmp', 'gif'] }] })
    if (path) onpick(path)
  }
</script>

<div class="buttons"><button type="button" class="primary" onclick={fromPc}>From this PC</button></div>
<div class="photos">
  {#each PHOTOS as name}
    <button type="button" class="mini" onclick={() => onpick(`photo:${name}`)}>
      <img src="/photos/small/{name}.jpg" alt="" loading="lazy" /><span class="strip">{name[0].toUpperCase() + name.slice(1).replaceAll('-', ' ').replace('bible', 'Bible')}</span>
    </button>
  {/each}
</div>
