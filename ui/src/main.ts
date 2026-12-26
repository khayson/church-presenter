import { mount } from 'svelte'
import { invoke } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import '@fontsource-variable/source-sans-3'
import '@fontsource-variable/noto-sans'
import '@fontsource-variable/noto-serif'
import './app.css'
import Operator from './Operator.svelte'
import Live from './Live.svelte'
import Stage from './Stage.svelte'
import { moveDrive } from './store'

// All windows load this page; the window label (set in Rust) picks the view.
const views = { live: Live, stage: Stage }
const view = views[getCurrentWindow().label as keyof typeof views] ?? Operator

if (view === Operator) moveDrive(await invoke<string | null>('usb_drive').catch(() => null)) // before anything saved is read

export default mount(view, { target: document.getElementById('app')! })
