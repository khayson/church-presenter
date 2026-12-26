<script lang="ts">
  import { ask } from '@tauri-apps/plugin-dialog'
  import Designs from './Designs.svelte'
  import Photos from './Photos.svelte'
  import Screen from './Screen.svelte'
  import { FONTS, fontName, themeWith, type ThemeFor } from './themes'
  import type { Slide, Theme } from './types'

  let { themes = $bindable(), themeFor = $bindable(), onstyle }: { themes: Theme[]; themeFor: ThemeFor; onstyle: (theme: Theme, slide: Slide) => void } = $props()

  let picked = $state(themeFor.scripture)
  let designs: Designs
  const theme = $derived(themes.find((t) => t.id === picked) ?? themes[0])

  // Real words in both languages, so the letters that matter here are on show.
  const sample = { note: 'King James Version',
    text: 'For God so loved the world\nYɛda wo ase, Ɔsoro Hene', caption: 'John 3:16' }
  const kinds: [keyof ThemeFor, string][] = [['scripture', 'Scripture'], ['song', 'Songs'], ['text', 'Text']]

  function copy() {
    const id = Math.max(...themes.map((t) => t.id)) + 1
    themes.push({ ...$state.snapshot(theme), id, name: `${theme.name} copy` })
    picked = id
  }

  async function remove() {
    if (!(await ask(`Delete the theme "${theme.name}"?`, { title: 'Delete theme', kind: 'warning' }))) return
    const gone = theme.id
    themes = themes.filter((t) => t.id !== gone)
    for (const [kind] of kinds) if (themeFor[kind] === gone) themeFor[kind] = themes[0].id
    picked = themes[0].id
  }

</script>

<div class="themes">
  <ul class="tiles" aria-label="Themes">
    <li><button onclick={() => designs.open(() => [[sample, null]], null, (look) => { if (look) picked = themeWith(themes, look) })}>Add from a slide design</button></li>
    {#each themes as t (t.id)}
      {@const uses = kinds.filter(([kind]) => themeFor[kind] === t.id).map(([, name]) => name)}
      <li>
        <button class="mini" class:here={t.id === theme.id} aria-pressed={t.id === theme.id} onclick={() => (picked = t.id)}>
          <Screen small slide={sample} theme={t} />
          <span class="strip"><span class="grow">{t.name}</span>{uses.join(', ')}</span>
        </button>
      </li>
    {/each}
  </ul>

  <div class="stand">
    <div class="easel"><Screen slide={sample} {theme} /></div>
    {#if !theme.layout}<section class="backgrounds" aria-label="Background pictures">
      <h3>Background picture for {theme.name}</h3>
      <Photos current={theme.picture} onpick={(path) => (theme.picture = path)} />
    </section>{/if}
  </div>

  <form class="fields" onsubmit={(e) => e.preventDefault()}>
    <label>Name <input bind:value={theme.name} /></label>
    <fieldset>
      <legend>Use for</legend>
      {#each kinds as [kind, name]}
        <!-- Every kind always has a theme, so the box that is in use can only be moved by ticking it on another theme. -->
        <label class="check"><input type="checkbox" checked={themeFor[kind] === theme.id} disabled={themeFor[kind] === theme.id}
          onchange={() => (themeFor[kind] = theme.id)} />{name}</label>
      {/each}
    </fieldset>
    <div class="buttons"><button type="button" class="primary" onclick={() => onstyle(theme, sample)}>Edit the slide freely</button></div>
    {#if theme.layout}<p class="muted">This theme was laid out by hand. Its letters, colours and picture are changed there.</p>{:else}
    <label>Font
      <select bind:value={theme.font}>{#each FONTS as f}<option value={f}>{fontName(f)}</option>{/each}</select>
    </label>
    <label>Thickness <input type="range" min="300" max="900" step="100" bind:value={theme.weight} /></label>
    <label>Largest text size <input type="range" min="3" max="11" step="0.5" bind:value={theme.size} /></label>
    <label>Lines start
      <select bind:value={theme.align}><option value="center">Centred</option><option value="left">On the left</option><option value="right">On the right</option></select>
    </label>
    <label>Text sits
      <select bind:value={theme.place}><option value="top">At the top</option><option value="center">In the middle</option><option value="bottom">At the bottom</option></select>
    </label>
    <label>Text colour <input type="color" bind:value={theme.color} /></label>
    <label>Background colour <input type="color" bind:value={theme.background} /></label>
    {#if theme.picture}
      <label>Cover the picture <input type="range" min="0" max="1" step="0.05" bind:value={theme.dim} /></label>
    {/if}
    {#if !theme.parts}<label class="check"><input type="checkbox" bind:checked={() => !!theme.brush, (on) => (theme.brush = on)} />Celer style: reference on top, brush stroke, song or Bible at the bottom</label>{/if}
    {/if}
    <div class="buttons">
      <button type="button" onclick={copy}>Make a copy</button>
      <button type="button" disabled={themes.length === 1} onclick={remove}>Delete theme</button>
    </div>
  </form>
  <Designs bind:this={designs} />
</div>
