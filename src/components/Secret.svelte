<script lang="ts">
  import { Eye, EyeOff } from '@lucide/svelte';
  import { t } from '../lib/i18n.svelte';
  /** A field with a hidden value, to write in it. */
  let { id, label, value = $bindable() }: { id: string; label: string; value: string } = $props();
  let seen = $state(false);
</script>

<div>
  <input {id} class="field mono" type={seen ? 'text' : 'password'} aria-label={label} autocomplete="off" spellcheck="false" bind:value />
  <button type="button" class="square" aria-label={t(seen ? 'hideField' : 'showField', { name: label })} title={t(seen ? 'hideField' : 'showField', { name: label })} onclick={() => (seen = !seen)}>{#if seen}<EyeOff size={16} />{:else}<Eye size={16} />{/if}</button>
</div>

<style>
  div { position: relative; flex: 1; }
  input { padding-right: 40px; }
  button { position: absolute; right: 2px; top: 2px; }
</style>
