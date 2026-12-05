import { mount } from 'svelte'
import { getCurrentWindow } from '@tauri-apps/api/window'
import './app.css'
import Operator from './Operator.svelte'
import Live from './Live.svelte'
import Stage from './Stage.svelte'

// All windows load this page; the window label (set in Rust) picks the view.
const views = { live: Live, stage: Stage }
const view = views[getCurrentWindow().label as keyof typeof views] ?? Operator

export default mount(view, { target: document.getElementById('app')! })
