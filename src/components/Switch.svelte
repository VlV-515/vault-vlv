<script lang="ts">
  let { label, on, disabled = false, onchange }: { label: string; on: boolean; disabled?: boolean; onchange: (on: boolean) => unknown } = $props();
</script>

<button type="button" role="switch" aria-checked={on} aria-label={label} {disabled} onclick={() => onchange(!on)}><span></span></button>

<style>
  button { width: 42px; height: 25px; flex: none; padding: 1.5px; border: 1.5px solid var(--muted); border-radius: 13px; background: var(--muted); }
  /* Gold alone is hard to see on a light background. */
  button[aria-checked='true'] { border-color: var(--accent-ink); background: var(--accent); }
  span { display: block; width: 19px; height: 19px; border-radius: 50%; background: var(--knob); box-shadow: 0 1px 3px #00000050; transition: translate 0.15s; }
  button[aria-checked='true'] span { translate: 17px; }
  @media (prefers-reduced-motion: reduce) { span { transition: none; } }
</style>
