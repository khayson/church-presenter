<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { ask, open as chooseFile } from '@tauri-apps/plugin-dialog'
  import Icon from './Icon.svelte'
  import { songItem, type Item, type Song } from './types'

  let { onshow, onlive }: { onshow: (item: Item, at: number) => void; onlive: (item: Item, at: number) => void } = $props()

  const blank = (): Song => ({ id: 0, title: '', lyrics: '' })
  let query = $state('')
  let songs: Song[] = $state.raw([])
  let song: Song = $state(blank()) // the song in the editor
  let changed = $state(false)
  let error = $state('')
  let notice = $state('')
  const slides = $derived(songItem(song).slides.length)

  async function refresh() {
    try {
      songs = await invoke<Song[]>('list_songs', { query })
    } catch (e) {
      error = String(e)
    }
  }
  refresh()

  function open(s: Song) {
    song = { ...s }
    changed = false
    error = ''
    onshow(songItem(s), 0)
  }

  function newSong() {
    song = blank()
    changed = false
    error = ''
  }

  async function saveSong() {
    try {
      song.id = await invoke<number>('save_song', { song })
      changed = false
      error = ''
      await refresh()
      onshow(songItem(song), 0)
    } catch (e) {
      error = String(e)
    }
  }

  async function importSongs() {
    const path = await chooseFile({
      title: 'Choose Songs.db from EasyWorship',
      defaultPath: String.raw`C:\Users\Public\Documents\Softouch\EasyWorship`,
      filters: [{ name: 'EasyWorship songs', extensions: ['db'] }],
    })
    if (!path) return
    error = notice = ''
    try {
      const [found, added] = await invoke<[number, number]>('import_easyworship', { path })
      notice = `Added ${added} song${added === 1 ? '' : 's'} from EasyWorship.${found > added ? ` ${found - added} were already here.` : ''}`
      query = ''
      await refresh()
    } catch (e) {
      error = String(e)
    }
  }

  async function remove() {
    if (!(await ask(`Delete "${song.title}" from the song library? This cannot be undone.`, { title: 'Delete song', kind: 'warning' }))) return
    try {
      await invoke('delete_song', { id: song.id })
      newSong()
      await refresh()
    } catch (e) {
      error = String(e)
    }
  }
</script>

<div class="songs">
  <div class="songlist">
    <div class="searchbar">
      <input bind:value={query} oninput={refresh} placeholder="Search titles and lyrics" aria-label="Search songs" />
      <button onclick={newSong}><Icon name="plus" />New song</button>
    </div>
    <ul class="rows fill" aria-label="Songs">
      {#each songs as s (s.id)}
        <li><button class:picked={s.id === song.id} onclick={() => open(s)} ondblclick={() => onlive(songItem(s), 0)}>{s.title}</button></li>
      {:else}
        <li class="empty">{query ? 'No songs match.' : 'The song library is empty. Type a song on the right and save it.'}</li>
      {/each}
    </ul>
    <div class="row">
      <span class="muted" role="status">{notice || `${songs.length} song${songs.length === 1 ? '' : 's'}`}</span>
      <button onclick={importSongs}>Import from EasyWorship</button>
    </div>
  </div>

  <div class="textform">
    <input bind:value={song.title} oninput={() => (changed = true)} placeholder="Song title" aria-label="Song title" />
    <textarea bind:value={song.lyrics} oninput={() => (changed = true)} aria-label="Lyrics"
      placeholder={'Verse 1\nAmazing grace, how sweet the sound\n\nChorus\nMy chains are gone\n\nLeave an empty line between slides. A first line like Verse 1, Chorus or Bridge names the slide.'}></textarea>
    {#if error}<p class="error" role="alert">{error}</p>{/if}
    <div class="row">
      <span class="muted">{slides} slide{slides === 1 ? '' : 's'}{changed ? ', not saved' : ''}</span>
      <div class="buttons">
        <button disabled={!song.id} onclick={remove}>Delete</button>
        <button disabled={!slides} onclick={() => onshow(songItem(song), 0)}>Show in Preview</button>
        <button class="primary" disabled={!changed || !song.title.trim()} onclick={saveSong}>Save song</button>
      </div>
    </div>
  </div>
</div>
