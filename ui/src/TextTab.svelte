<script lang="ts">
  import { textItem, type Item } from './types'

  let { onshow }: { onshow: (item: Item, at: number) => void } = $props()

  let title = $state('')
  let body = $state('')
  const item = $derived(textItem(title, body))
</script>

<div class="textform">
  <input bind:value={title} placeholder="Title, e.g. Announcements" aria-label="Title" />
  <textarea bind:value={body} aria-label="Text"
    placeholder={'Type the text to show.\n\nLeave an empty line to start a new slide.'}></textarea>
  <div class="row">
    <span class="muted">{item.slides.length} slide{item.slides.length === 1 ? '' : 's'}</span>
    <button class="primary" disabled={!item.slides.length} onclick={() => onshow(item, 0)}>Show in Preview</button>
  </div>
</div>
