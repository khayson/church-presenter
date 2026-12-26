<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { open as chooseFile } from '@tauri-apps/plugin-dialog'
  import Icon from './Icon.svelte'
  import { sunday } from './notes'
  import { writtenItem, type Item, type Song, type Written } from './types'

  // The song library, and the library of announcements and other texts. Writing happens in Editor.svelte.
  // saved goes up whenever the editor has saved something; editing is the number of the one that is open there.
  let { kind, saved, editing, onshow, onlive, onedit }: {
    kind: Written; saved: number; editing: number
    onshow: (item: Item, at: number) => void; onlive: (item: Item, at: number) => void; onedit: (song: Song) => void
  } = $props()

  const names = $derived(kind === 'song' ? ['song', 'songs'] : ['text', 'texts'])
  let query = $state('')
  let songs: Song[] = $state.raw([])
  let picked = $state(0)
  let error = $state('')
  let notice = $state('')

  let asked = 0
  async function refresh() {
    const mine = ++asked
    try {
      const found = await invoke<Song[]>('list_songs', { kind, query })
      if (mine === asked) songs = found // a slower, older search must not replace a newer one
    } catch (e) {
      error = String(e)
    }
  }
  $effect(() => { void saved; void query; refresh() })

  function pick(song: Song) {
    picked = song.id
    onshow(writtenItem(kind, song), 0)
  }

  const write = (title: string) => onedit({ id: 0, title, lyrics: '', theme: null })
  const words = (song: Song) => writtenItem(kind, song).slides[0]?.text ?? ''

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

  async function addHymns() {
    error = notice = ''
    try {
      const added = await invoke<number>('add_hymns')
      notice = added ? `Added ${added} hymn${added === 1 ? '' : 's'}.` : 'All the hymns are already here.'
      query = ''
      await refresh()
    } catch (e) {
      error = String(e)
    }
  }
</script>

<div class="searchbar">
  <input bind:value={query} placeholder="Search titles and words" aria-label="Search {names[1]}" />
  {#if kind === 'song'}
    <button onclick={() => write('')}><Icon name="plus" />New song</button>
  {:else}
    <!-- The same editor; the title says what it is and for which Sunday, so nobody has to type one. -->
    <button onclick={() => write(`Announcements, ${sunday()}`)}><Icon name="plus" />New announcements</button>
    <button onclick={() => write(`Sermon, ${sunday()}`)}><Icon name="plus" />New sermon</button>
  {/if}
</div>
{#if error}<p class="error" role="alert">{error}</p>{/if}
<ul class="rows fill words" aria-label={names[1]}>
  {#each songs as s (s.id)}
    <li class="found">
      <button class:picked={s.id === picked} disabled={!words(s)} onclick={() => pick(s)} ondblclick={() => onlive(writtenItem(kind, s), 0)}
              title="Click to look at it, double-click to add it to the service">
        <strong>{s.title}</strong><span class="muted">{words(s)}</span>
      </button>
      <button class="now" aria-pressed={s.id === editing} onclick={() => onedit(s)} aria-label="Edit {s.title}" title="Edit"><Icon name="edit" size={16} /></button>
    </li>
  {:else}
    <li class="empty">{query ? `No ${names[1]} match.` : kind === 'song' ? 'The song library is empty. Press New song to write or paste one, or add the hymn book below.'
      : 'Announcements and sermons are kept here. Press New, then paste the message you were given, or open the Word file.'}</li>
  {/each}
</ul>
<div class="row">
  <span class="muted" role="status">{notice || `${songs.length} ${names[songs.length === 1 ? 0 : 1]}`}</span>
  {#if kind === 'song'}
    <button onclick={addHymns} title="Old hymns whose words are free to use. Your own songs stay as they are.">Add the hymn book</button>
    <button onclick={importSongs}>Import from EasyWorship</button>
  {/if}
</div>
