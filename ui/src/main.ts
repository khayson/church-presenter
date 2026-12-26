import { mount } from 'svelte'
import { invoke } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import '@fontsource-variable/source-sans-3'
import '@fontsource-variable/noto-sans'
import '@fontsource-variable/noto-serif'
import '@fontsource/archivo-black/latin.css'
import '@fontsource/archivo-black/latin-ext.css'
import '@fontsource-variable/archivo'
import '@fontsource-variable/inter'
import './fonts.css'
import './app.css'
import Operator from './Operator.svelte'
import Live from './Live.svelte'
import Stage from './Stage.svelte'
import { message } from '@tauri-apps/plugin-dialog'
import { bringBack, keepCopy, moveDrive } from './store'
import type { Song } from './types'

// All windows load this page; the window label (set in Rust) picks the view.
const views = { live: Live, stage: Stage }
const view = views[getCurrentWindow().label as keyof typeof views] ?? Operator

if (view === Operator) {
  bringBack(await invoke<string | null>('kept_settings').catch(() => null))
  const moved = moveDrive(await invoke<string | null>('usb_drive').catch(() => null)) // before anything saved is read
  // The slide library has paths of pictures too.
  if (moved) for (const song of await invoke<Song[]>('list_songs', { kind: 'design', query: '' }))
    await invoke('save_song', { kind: 'design', song: { ...song, lyrics: moved(song.lyrics) } })
}

export default mount(view, { target: document.getElementById('app')! })

if (view === Operator) {
  keepCopy((contents) => invoke('keep_settings', { contents }))
  for (const note of await invoke<string[]>('start_notes')) await message(note, { title: 'Celer', kind: 'warning' })
}
