<script lang="ts">
  import { Eye, EyeOff } from '@lucide/svelte';
  import { t } from '../lib/i18n.svelte';

  interface Props { id: string; label: string; value: string; autofocus?: boolean; fresh?: boolean; text?: boolean; error?: string; oninput?: () => void }
  let { id, label, value = $bindable(), autofocus = false, fresh = false, text = false, error = '', oninput }: Props = $props();
  let seen = $state(false);
</script>

<label for={id}>{label}</label>
<div>
  <!-- svelte-ignore a11y_autofocus -->
  <input {id} class="field" type={seen || text ? 'text' : 'password'} {autofocus} autocomplete={fresh ? 'new-password' : 'off'} spellcheck="false" bind:value aria-invalid={!!error} aria-describedby={error ? `${id}-error` : undefined} {oninput} />
  {#if !text}<button type="button" class="square" aria-pressed={seen} aria-label={t(seen ? 'hidePassword' : 'showPassword')} title={t(seen ? 'hidePassword' : 'showPassword')} onclick={() => (seen = !seen)}>{#if seen}<EyeOff size={16} />{:else}<Eye size={16} />{/if}</button>{/if}
</div>
{#if error}<p id="{id}-error" class="small" role="alert">{error}</p>{/if}

<style>
  label { display: block; margin: 16px 0 6px; font-weight: 600; text-align: left; }
  div { position: relative; }
  input { padding-right: 40px; }
  .square { position: absolute; right: 2px; top: 2px; }
  p { margin-top: 6px; color: var(--danger); text-align: left; }
</style>
