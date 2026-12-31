<script lang="ts">
  import { api, asError } from '../lib/api';
  import { app } from '../lib/app.svelte';
  import { errorText, t } from '../lib/i18n.svelte';
  import type { BackupInfo } from '../lib/types';
  import Password from './Password.svelte';

  let dialog: HTMLDialogElement;
  let name = $state('');
  let secret = $state('');
  let info = $state.raw<BackupInfo | null>(null);
  let error = $state('');
  let busy = $state(false);
  $effect(() => dialog.showModal());
  const count = $derived(info ? info.new + info.newer : 0);

  async function attempt(work: () => Promise<unknown>) {
    if (busy) return;
    [busy, error] = [true, ''];
    try {
      await work();
    } catch (failure) {
      const { code } = asError(failure);
      error = errorText(code === 'password' ? 'backup_password' : code);
    } finally {
      busy = false;
    }
  }
  const choose = () => attempt(async () => (name = (await api.chooseBackup()) ?? name));
  const open = () => attempt(async () => (info = await api.openBackup(secret)));
  const run = () => attempt(async () => { const { count: n, lost } = await api.mergeBackup(); await app.reload(); app.dialog = null; app.sayDone(t('restoreDone', { n }), lost); });
  function close() {
    api.forgetBackup();
    app.dialog = { kind: 'settings', tab: 'files' };
  }
  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!name) choose(); else if (!info) open(); else run();
  }
</script>

<dialog class="box" bind:this={dialog} aria-labelledby="restore-title" oncancel={(event) => { event.preventDefault(); close(); }}>
  <form onsubmit={submit}>
    <h2 id="restore-title">{t('restoreBackup')}</h2>
    <p>{t('restoreText')}</p>
    {#if name}<p class="name cut" title={name}>{name}</p>{/if}
    {#if info}<p>{count ? t('restoreInfo', { total: info.total, new: info.new, newer: info.newer }) : t('restoreNothing')}</p>
    {:else if name}<Password id="backup-secret" label={t('restorePassword')} bind:value={secret} autofocus oninput={() => (error = '')} />{/if}
    {#if error}<p class="wrong small" role="alert">{error}</p>{/if}
    <div class="buttons">
      <button type="button" class="plain" onclick={close}>{t(info && !count ? 'close' : 'cancel')}</button>
      {#if !name}<button class="primary" disabled={busy}>{t('restoreAction')}</button>
      {:else if !info}<button class="primary" disabled={busy || !secret}>{t('open')}</button>
      {:else if count}<button class="primary" disabled={busy}>{t('restoreRun', { n: count })}</button>{/if}
    </div>
  </form>
</dialog>

<style>
  p { margin-top: 10px; }
  .name { color: var(--strong); font-weight: 600; }
</style>
