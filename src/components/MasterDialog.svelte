<script lang="ts">
  import { api, asError } from '../lib/api';
  import { app } from '../lib/app.svelte';
  import { errorText, t } from '../lib/i18n.svelte';
  import MasterFields from './MasterFields.svelte';
  import Password from './Password.svelte';

  let dialog: HTMLDialogElement;
  let current = $state('');
  let error = $state('');
  let busy = $state(false);
  let fields = $state<MasterFields>();
  $effect(() => dialog.showModal());
  const close = () => { if (!busy) app.dialog = { kind: 'settings', tab: 'security' }; };

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    const password = fields?.check();
    if (!password || busy) return;
    busy = true;
    try {
      const key = await api.changePassword(current, password);
      app.dialog = null;
      app.recovery = { key, changed: true };
    } catch (failure) {
      error = errorText(asError(failure).code);
      document.getElementById('master-current')?.focus();
    } finally {
      busy = false;
    }
  }
</script>

<dialog class="box" bind:this={dialog} aria-labelledby="master-title" oncancel={(event) => { event.preventDefault(); close(); }}>
  <form onsubmit={submit}>
    <h2 id="master-title">{t('changeMaster')}</h2>
    <p>{t('changeText')}</p>
    <Password id="master-current" label={t('masterCurrent')} bind:value={current} autofocus {error} oninput={() => (error = '')} />
    <MasterFields bind:this={fields} autofocus={false} />
    <div class="buttons">
      <button type="button" class="plain" onclick={close}>{t('cancel')}</button>
      <button class="primary" disabled={busy || !current}>{t('change')}</button>
    </div>
  </form>
</dialog>

<style>
  h2 + p { margin-top: 8px; }
</style>
