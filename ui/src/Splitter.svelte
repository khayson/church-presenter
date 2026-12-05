<script lang="ts">
  // A drag handle between two sections of a grid. value = size of the section before it, in % of the grid.
  // Arrow keys move it too, and a double-click puts it back to `reset`.
  let { value = $bindable(), min, max, reset, rows = false, label }: {
    value: number; min: number; max: number; reset: number; rows?: boolean; label: string
  } = $props()

  const clamp = (v: number) => Math.min(max, Math.max(min, v))

  function onpointerdown(e: PointerEvent) {
    const handle = e.currentTarget as HTMLElement
    const box = handle.parentElement!.getBoundingClientRect()
    // Pointer capture keeps the drag going even when the mouse runs ahead of the handle.
    handle.setPointerCapture(e.pointerId)
    handle.onpointermove = (m) =>
      (value = clamp(100 * (rows ? (m.clientY - box.top) / box.height : (m.clientX - box.left) / box.width)))
    handle.onpointerup = () => (handle.onpointermove = null)
  }

  function onkeydown(e: KeyboardEvent) {
    const by = ({ ArrowLeft: -2, ArrowUp: -2, ArrowRight: 2, ArrowDown: 2 } as Record<string, number>)[e.key]
    if (!by) return
    e.preventDefault()
    e.stopPropagation() // otherwise the window would also step the live slide
    value = clamp(value + by)
  }
</script>

<!-- A focusable separator is the ARIA "window splitter" widget, which is interactive; the linter only knows plain separators. -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div class="splitter" class:rows role="separator" tabindex="0" aria-label={label} title="Drag to resize, double-click to reset"
     aria-orientation={rows ? 'horizontal' : 'vertical'} aria-valuenow={Math.round(value)} aria-valuemin={min} aria-valuemax={max}
     {onpointerdown} {onkeydown} ondblclick={() => (value = reset)}></div>
