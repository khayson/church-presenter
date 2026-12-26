<script lang="ts" module>
  import { ICONS } from './icons'
  export type IconName = keyof typeof ICONS
</script>

<script lang="ts">
  let { name, size = 20 }: { name: IconName; size?: number } = $props()
</script>

<!-- Decorative: every icon sits next to a visible label or inside a control with an accessible name. -->
<svg class="icon" width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7"
     stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">{@html ICONS[name]}</svg>
