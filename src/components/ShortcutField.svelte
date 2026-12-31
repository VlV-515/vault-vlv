<script lang="ts">
  import { t } from '../lib/i18n.svelte';
  import { shortcut } from '../lib/shortcut';
  import type { Shortcut } from '../lib/types';

  let { label, value, onchange }: { label: string; value: string; onchange: (value: Shortcut) => void } = $props();
  let recording = $state(false);

  function keys(event: KeyboardEvent) {
    if (!recording) return;
    event.preventDefault();
    event.stopPropagation();
    if (event.key === 'Escape') return void (recording = false);
    const pressed = shortcut(event);
    if (!pressed) return;
    recording = false;
    onchange(pressed);
  }
</script>

<button type="button" class={{ recording }} aria-label="{label}: {value}" aria-pressed={recording} onclick={() => (recording = !recording)} onkeydown={keys} onblur={() => (recording = false)}>
  {recording ? t('pressKeys') : value}
</button>

<style>
  button { flex: none; min-width: 150px; height: 34px; padding: 0 12px; border: 1px solid var(--muted); background: var(--bg); color: var(--strong); font-weight: 600; text-align: center; }
  .recording { border-color: var(--accent); color: var(--accent-ink); }
</style>
