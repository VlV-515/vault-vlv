<script lang="ts">
  import type { Snippet } from 'svelte';
  /** A setting: what it is at the left, and its control at the right. */
  let { title, text = '', id, children }: { title: string; text?: string; id?: string; children: Snippet } = $props();
</script>

<div class="option">
  <label for={id}>{title}{#if text}<span class="small muted">{text}</span>{/if}</label>
  {@render children()}
</div>

<style>
  .option { display: flex; align-items: center; justify-content: space-between; gap: 20px; min-height: 54px; padding: 8px 0; }
  .option + :global(.option) { border-top: 1px solid var(--line); }
  label { flex: 1; color: var(--strong); font-weight: 600; }
  label span { display: block; font-weight: 400; }
  .option > :global(select) { width: 190px; flex: none; cursor: pointer; }
</style>
