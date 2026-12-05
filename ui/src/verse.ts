// Mirrors the Rust `Verse` struct in src-tauri/src/bible.rs.
export type Verse = { book: number; book_name: string; chapter: number; verse: number; text: string }

export const ref = (v: Verse) => `${v.book_name} ${v.chapter}:${v.verse}`
