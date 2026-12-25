<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import Icon from './Icon.svelte'
  import { ref, scriptureItem, type Item, type Verse } from './types'

  // onshow: put an item in Preview at a slide; onlive: send it straight to Live.
  let { onshow, onlive }: { onshow: (item: Item, at: number) => void; onlive: (item: Item, at: number) => void } = $props()

  let query = $state('')
  let verses: Verse[] = $state.raw([])
  let passage: Item | null = $state.raw(null) // set when the query was a reference: the verses form one item
  let picked = $state(-1)
  let error = $state('')

  const examples = ['John 3:16', 'Ps 23', 'Rom 8:28-39', 'Yohane 3:16', 'Ndwom 23', 'loved the world']

  async function search(e?: SubmitEvent) {
    e?.preventDefault()
    error = ''
    try {
      const r = await invoke<{ passage: boolean; verses: Verse[] }>('search', { query })
      verses = r.verses
      passage = r.passage && r.verses.length ? scriptureItem(r.verses) : null
      if (!verses.length) error = 'No verses found.'
      else pick(0)
    } catch (err) {
      error = String(err)
    }
  }

  // A passage keeps all its verses as slides; a word-search hit stands alone.
  const itemAt = (i: number): [Item, number] => (passage ? [passage, i] : [scriptureItem([verses[i]]), 0])

  function pick(i: number) {
    picked = i
    onshow(...itemAt(i))
  }
</script>

<form class="searchbar" onsubmit={search}>
  <!-- svelte-ignore a11y_autofocus -->
  <input bind:value={query} placeholder="A reference like John 3:16 or Yohane 3:16, or any words" aria-label="Search the Bible" autofocus />
  <button type="submit"><Icon name="search" />Search</button>
</form>
{#if error}<p class="error" role="alert">{error}</p>{/if}
<ul class="list" aria-label="Bible results">
  {#each verses as v, i}
    <li>
      <button class:active={i === picked} onclick={() => pick(i)} ondblclick={() => onlive(...itemAt(i))}>
        <strong>{ref(v)}</strong> {v.text}
      </button>
    </li>
  {:else}
    {#if !error}
      <li class="empty">
        <p>Type a reference or a few words you remember. For example:</p>
        <div class="examples">
          {#each examples as example}
            <button onclick={() => { query = example; search() }}>{example}</button>
          {/each}
        </div>
      </li>
    {/if}
  {/each}
</ul>
