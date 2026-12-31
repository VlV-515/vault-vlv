<script lang="ts">
  import { ShieldCheck, ShieldX } from '@lucide/svelte';
  import { strengthText } from '../lib/i18n.svelte';
  let { score, bits }: { score: number; bits?: string } = $props();
</script>

<div class={['strength small', score < 3 && 'weak']}>
  <span class="bars" aria-hidden="true">{#each [1, 2, 3, 4] as n (n)}<i class={{ on: n <= Math.max(1, score) }}></i>{/each}</span>
  {#if score < 3}<ShieldX size={15} />{:else}<ShieldCheck size={15} />{/if}{bits ?? strengthText(score)}
</div>

<style>
  .strength { display: flex; align-items: center; gap: 7px; color: var(--good); }
  .weak { color: var(--danger); }
  .bars { display: flex; gap: 3px; margin-right: 4px; }
  i { width: 22px; height: 4px; border-radius: 2px; background: var(--line); }
  .on { background: currentColor; }
</style>
