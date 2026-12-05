import { mount } from 'svelte'
import { getCurrentWindow } from '@tauri-apps/api/window'
import './app.css'
import Operator from './Operator.svelte'
import Live from './Live.svelte'

// Both windows load this page; the window label (set in Rust) picks the view.
const view = getCurrentWindow().label === 'live' ? Live : Operator

export default mount(view, { target: document.getElementById('app')! })
