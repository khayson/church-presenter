import { invoke } from '@tauri-apps/api/core'
import { ask, message } from '@tauri-apps/plugin-dialog'
import type { Song } from './types'

// Saves what is being written or designed by itself, half a second after the last change. Used by Editor and Designer.
export class Keeper {
  id = $state(0) // 0 until it is first saved
  status = $state('')
  error = $state('')

  kind: string
  now: () => Song | null // what to keep, or null while it is empty
  onsaved: (song: Song, was: string) => void // was: the title it had until now
  was: string
  timer = 0
  unsaved = false
  deleted = false
  closed = false
  queue = Promise.resolve() // one after the other, so a new one is never added twice

  constructor(kind: string, opened: Song, now: () => Song | null, onsaved: (song: Song, was: string) => void) {
    this.kind = kind
    this.id = opened.id
    this.was = opened.title.trim()
    this.now = now
    this.onsaved = onsaved
  }

  change() {
    this.unsaved = true
    this.status = this.now() ? 'Saving…' : 'Not saved: it is empty'
    clearTimeout(this.timer)
    this.timer = setTimeout(() => this.keep(), 500)
  }

  // Saves what is not saved yet. Done when everything is on disk.
  keep(): Promise<void> {
    clearTimeout(this.timer)
    const now = this.unsaved ? this.now() : null
    if (!now) return this.queue
    this.unsaved = false
    this.queue = this.queue.then(async () => {
      if (this.deleted) return
      try {
        now.id = this.id = await invoke<number>('save_song', { kind: this.kind, song: { ...now, id: this.id } })
        if (!this.unsaved) this.status = 'Saved'
        this.error = ''
        this.onsaved(now, this.was)
        this.was = now.title
      } catch (e) {
        this.unsaved = true // the next change, or closing, tries again
        this.error = `Not saved: ${e}`
        this.status = ''
        if (this.closed) message(`"${now.title}" was not saved: ${e}`, { title: 'Church Presenter', kind: 'error' }) // no editor left to say it in
      }
    })
    return this.queue
  }

  close() {
    this.closed = true
    this.keep()
  }

  // Asks first. True when it is gone.
  async remove(title: string): Promise<boolean> {
    if ((this.id || this.unsaved) && !(await ask(`Delete "${title}"? This cannot be undone.`, { title: 'Delete', kind: 'warning' }))) return false
    this.deleted = true
    clearTimeout(this.timer)
    this.unsaved = false
    try {
      await this.queue
      if (this.id) await invoke('delete_song', { kind: this.kind, id: this.id })
      return true
    } catch (e) {
      this.deleted = false
      this.error = String(e)
      return false
    }
  }
}
