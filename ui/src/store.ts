// The schedule, media list, logo and panel sizes live in the webview's local storage, which Tauri keeps between runs.
// A copy is kept in a file beside the libraries (keepCopy), and read when the storage is found empty.
export function load<T>(key: string, fallback: T): T {
  try {
    const saved = localStorage.getItem(key)
    return saved === null ? fallback : JSON.parse(saved)
  } catch {
    return fallback // unreadable or from an older version: start fresh rather than fail to open
  }
}

// The USB version: pictures and videos on the stick keep working when this computer gives the stick another letter.
// Gives back how to change such a path in other places, or null when the letter is the same.
export function moveDrive(drive: string | null): ((json: string) => string) | null {
  const before = load<string | null>('drive', null)
  if (!drive || drive === before) return null
  // Saved as JSON, where E:\Pictures is written "E:\\Pictures"
  const moved = (json: string) => json.replaceAll(`"${before}\\\\`, `"${drive}\\\\`)
  if (before) for (const [key, value] of Object.entries(localStorage)) localStorage.setItem(key, moved(value))
  save('drive', drive)
  return before ? moved : null
}

// Puts the copy back when the webview has lost its storage. Before anything saved is read.
export function bringBack(copy: string | null) {
  if (!copy || localStorage.length) return
  try {
    for (const [key, value] of Object.entries(JSON.parse(copy))) localStorage.setItem(key, String(value))
  } catch { /* an unreadable copy is no copy */ }
}

// Gives the whole storage to `write` whenever it has changed, looking every 10 seconds.
export function keepCopy(write: (copy: string) => Promise<unknown>) {
  let last = ''
  const look = () => {
    const now = JSON.stringify({ ...localStorage })
    if (now !== last) write(now).then(() => (last = now), () => {}) // tried again the next time
  }
  look()
  setInterval(look, 10_000)
}

export const save = (key: string, value: unknown) => localStorage.setItem(key, JSON.stringify(value))
