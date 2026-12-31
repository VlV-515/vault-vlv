<script lang="ts">
  import { kinds } from '../lib/kinds';
  import type { Kind } from '../lib/types';
  let { kind, big = false }: { kind: Kind; big?: boolean } = $props();
  const look = $derived(kinds[kind]);
</script>

<span class={{ big }} style:--color={look.color} aria-hidden="true"><look.icon size={big ? 25 : 18} /></span>

<style>
  span { display: grid; place-items: center; flex: none; width: 36px; height: 36px; border-radius: 10px; background: color-mix(in srgb, var(--color) 16%, var(--panel)); color: var(--color); }
  .big { width: 52px; height: 52px; border-radius: 14px; }
</style>
