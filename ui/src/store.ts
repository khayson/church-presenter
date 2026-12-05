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

export const save = (key: string, value: unknown) => localStorage.setItem(key, JSON.stringify(value))
