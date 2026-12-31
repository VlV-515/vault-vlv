<script lang="ts">
  import { api, asError } from '../lib/api';
  import { app } from '../lib/app.svelte';
  import { errorText, t } from '../lib/i18n.svelte';
  import Password from './Password.svelte';

  let { id, answer }: { id: string; answer: (ok: boolean) => void } = $props();
  let dialog: HTMLDialogElement;
  let password = $state('');
  let error = $state('');
  let busy = $state(false);
  $effect(() => dialog.showModal());

  function close(ok: boolean) {
    const tell = answer;
    app.dialog = null;
    tell(ok);
  }
  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (busy) return;
    busy = true;
    try {
      await api.confirm(id, password);
      close(true);
    } catch (failure) {
      error = errorText(asError(failure).code);
      document.getElementById('confirm')?.focus();
    } finally {
      busy = false;
    }
  }
</script>

<dialog class="box" bind:this={dialog} aria-labelledby="confirm-title" oncancel={(event) => { event.preventDefault(); close(false); }}>
  <form onsubmit={submit}>
    <h2 id="confirm-title">{t('confirmTitle')}</h2>
    <p>{t('confirmText')}</p>
    <Password id="confirm" label={t('master')} bind:value={password} autofocus {error} oninput={() => (error = '')} />
    <div class="buttons">
      <button type="button" class="plain" onclick={() => close(false)}>{t('cancel')}</button>
      <button class="primary" disabled={busy || !password}>{t('continue')}</button>
    </div>
  </form>
</dialog>

<style>
  h2 + p { margin-top: 8px; }
</style>
