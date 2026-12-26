// The schedule, media list, logo and panel sizes live in the webview's local storage, which Tauri keeps between runs.
// shortcut: one PC only and no backup; move them to a file in the app data folder when schedules need to be shared.
export function load<T>(key: string, fallback: T): T {
  try {
    const saved = localStorage.getItem(key)
    return saved === null ? fallback : JSON.parse(saved)
  } catch {
    return fallback // unreadable or from an older version: start fresh rather than fail to open
  }
}

// The USB version: pictures and videos on the stick keep working when this computer gives the stick another letter.
export function moveDrive(drive: string | null) {
  const before = load<string | null>('drive', null)
  if (!drive || drive === before) return
  // Saved as JSON, where E:\Pictures is written "E:\\Pictures"
  if (before) for (const [key, value] of Object.entries(localStorage)) localStorage.setItem(key, value.replaceAll(`"${before}\\\\`, `"${drive}\\\\`))
  save('drive', drive)
}

export const save = (key: string, value: unknown) => localStorage.setItem(key, JSON.stringify(value))
