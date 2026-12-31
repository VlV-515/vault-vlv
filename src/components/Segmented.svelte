<script lang="ts" generics="T extends string">
  import type { Snippet } from 'svelte';
  interface Props {
    label: string;
    value: T;
    options: { value: T; label: string }[];
    onchange: (value: T) => unknown;
    before?: Snippet<[T]>;
  }
  let { label, value, options, onchange, before }: Props = $props();
</script>

<div class="group" role="group" aria-label={label}>
  {#each options as option (option.value)}
    <button type="button" aria-pressed={option.value === value} onclick={() => onchange(option.value)}>{@render before?.(option.value)}{option.label}</button>
  {/each}
</div>

<style>
  .group { display: flex; flex: none; padding: 3px; gap: 2px; border-radius: 10px; background: var(--raised); }
  button { display: flex; align-items: center; gap: 8px; height: 28px; padding: 0 12px; white-space: nowrap; }
  button[aria-pressed='true'] { background: var(--accent); color: var(--on-accent); font-weight: 600; }
</style>
