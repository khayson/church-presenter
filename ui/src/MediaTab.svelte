<script lang="ts">
  import { convertFileSrc } from '@tauri-apps/api/core'
  import { open } from '@tauri-apps/plugin-dialog'
  import Icon from './Icon.svelte'
  import { load, save } from './store'
  import { fileName, isVideo, mediaItem, type Item } from './types'

  let { onshow, onlive, onlogo }: {
    onshow: (item: Item, at: number) => void; onlive: (item: Item, at: number) => void; onlogo: (path: string) => void
  } = $props()

  // Files stay where they are on disk; the list only remembers their paths.
  let files: string[] = $state.raw(load('media', []))
  let picked = $state('')
  $effect(() => save('media', files))

  async function add() {
    const chosen = await open({
      multiple: true,
      title: 'Add pictures and videos',
      filters: [{ name: 'Pictures and videos', extensions: ['png', 'jpg', 'jpeg', 'gif', 'webp', 'bmp', 'mp4', 'webm', 'mov', 'm4v', 'mkv'] }],
    })
    if (chosen) files = [...files, ...chosen.filter((p) => !files.includes(p))]
  }

  function pick(path: string) {
    picked = path
    onshow(mediaItem(path), 0)
  }
</script>

<div class="media-tab">
  <ul class="tiles" aria-label="Pictures and videos">
    {#each files as path (path)}
      <li>
        <button class="tile" class:active={path === picked} onclick={() => pick(path)} ondblclick={() => onlive(mediaItem(path), 0)} title={path}>
          <span class="thumb">
            {#if isVideo(path)}<video src={`${convertFileSrc(path)}#t=0.1`} preload="metadata" muted></video>
            {:else}<img src={convertFileSrc(path)} alt="" loading="lazy" />{/if}
          </span>
          <span class="name"><Icon name={isVideo(path) ? 'play' : 'media'} size={14} />{fileName(path)}</span>
        </button>
      </li>
    {:else}
      <li class="empty">
        <p>Add pictures and videos from this PC. They stay where they are; this list just remembers them.</p>
        <button class="primary" onclick={add}><Icon name="plus" />Add files</button>
      </li>
    {/each}
  </ul>
  <div class="row">
    <span class="muted">{files.length} file{files.length === 1 ? '' : 's'}</span>
    <div class="buttons">
      <button disabled={!picked || isVideo(picked)} onclick={() => onlogo(picked)}>Use as logo</button>
      <button disabled={!picked} onclick={() => { files = files.filter((f) => f !== picked); picked = '' }}><Icon name="x" />Remove from list</button>
      <button class="primary" onclick={add}><Icon name="plus" />Add files</button>
    </div>
  </div>
</div>
