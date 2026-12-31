<script lang="ts">
  import { Check, Copy } from '@lucide/svelte';
  import icon from '../../docs/images/app-icon.png';
  import { api, asError } from '../lib/api';
  import { app } from '../lib/app.svelte';
  import { errorText, t } from '../lib/i18n.svelte';
  import MasterFields from './MasterFields.svelte';
  import Password from './Password.svelte';

  /** Everything before the vault is open. */
  let way = $state<'password' | 'recovery' | 'backup'>('password');
  let secret = $state('');
  let fields = $state<MasterFields>();
  let backup = $state('');
  let error = $state('');
  let busy = $state(false);
  let copied = $state(false);

  const making = $derived(app.state === 'new' && way !== 'backup');
  const reset = $derived(app.state === 'recovered');

  function to(next: typeof way) {
    [way, secret, error] = [next, '', ''];
  }
  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (busy) return;
    error = '';
    const password = making || reset ? fields?.check() : '';
    if (password === null || password === undefined) return;
    busy = true;
    try {
      if (making) app.recovery = { key: await api.create(password), changed: false };
      else if (reset) {
        app.recovery = { key: await api.changePassword(null, password), changed: true };
        await app.look();
      } else if (way === 'backup') { const { count, lost } = await api.adoptBackup(secret); app.sayDone(t('restoreDone', { n: count }), lost); }
      else await api.unlock(secret);
      secret = '';
    } catch (failure) {
      const { code } = asError(failure);
      error = code !== 'password' ? errorText(code) : way === 'recovery' ? t('wrongRecovery') : errorText(way === 'backup' ? 'backup_password' : code);
      document.getElementById('secret')?.focus();
    } finally {
      busy = false;
    }
  }
  async function choose() {
    const name = await app.run(api.chooseBackup);
    if (!name) return;
    backup = name;
    to('backup');
  }
  const startOver = () => app.ask({ title: t('startOverTitle'), text: t('startOverText'), action: t('startOverAction'), run: async () => { if ((await app.run(async () => (await api.startOver(), true)))) to('password'); } });
  async function copy() {
    if (app.recovery) await app.run(() => api.copyText(app.recovery!.key));
    copied = true;
  }
</script>

<main data-tauri-drag-region>
  {#if app.recovery}
    <section aria-labelledby="door-title">
      <img src={icon} width="84" height="84" alt="" />
      <h1 id="door-title">{t('recoveryTitle')}</h1>
      <p>{t('recoveryText')}</p>
      {#if app.recovery.changed}<p class="muted">{t('recoveryNew')}</p>{/if}
      <p class="key mono can-select">{app.recovery.key}</p>
      <div class="two">
        <button class="plain wide" onclick={copy}>{#if copied}<Check size={16} />{t('copied')}{:else}<Copy size={16} />{t('copy')}{/if}</button>
        <button class="primary" onclick={() => (app.recovery = null)}>{t('recoveryKept')}</button>
      </div>
    </section>
  {:else}
    <form onsubmit={submit} aria-labelledby="door-title">
      <img src={icon} width="84" height="84" alt="" />
      {#if making || reset}
        <h1 id="door-title">{t(reset ? 'resetTitle' : 'welcomeTitle')}</h1>
        <p>{t(reset ? 'resetText' : 'welcomeText')}</p>
        <MasterFields bind:this={fields} />
        {#if error}<p class="wrong small" role="alert">{error}</p>{/if}
        <button class="primary go" disabled={busy}>{t(reset ? 'continue' : 'createVault')}</button>
        {#if !reset}<button type="button" class="link" onclick={choose}>{t('haveBackup')}</button>{/if}
      {:else}
        <h1 id="door-title">{t(way === 'backup' ? 'restoreBackup' : way === 'recovery' ? 'forgotTitle' : 'lockedTitle')}</h1>
        <p class="cut" title={way === 'backup' ? backup : undefined}>{way === 'backup' ? backup : t(way === 'recovery' ? 'forgotText' : 'lockedText')}</p>
        {#key way}<Password id="secret" label={t(way === 'backup' ? 'restorePassword' : way === 'recovery' ? 'recoveryKey' : 'master')} bind:value={secret} autofocus text={way === 'recovery'} {error} oninput={() => (error = '')} />{/key}
        <button class="primary go" disabled={busy || !secret}>{busy ? t('opening') : t(way === 'backup' ? 'restore' : 'unlock')}</button>
        {#if way === 'password'}<button type="button" class="link" onclick={() => to('recovery')}>{t('forgot')}</button>
        {:else if way === 'recovery'}
          <button type="button" class="link" onclick={() => to('password')}>{t('useMaster')}</button>
          <button type="button" class="link quiet" onclick={startOver}>{t('startOver')}</button>
        {:else}<button type="button" class="link" onclick={() => { api.forgetBackup(); to('password'); }}>{t('back')}</button>{/if}
      {/if}
    </form>
  {/if}
</main>

<style>
  main { display: grid; place-items: center; height: 100%; padding: 32px 20px 20px; overflow-y: auto; }
  form, section { display: flex; flex-direction: column; align-items: center; width: 380px; max-width: 100%; text-align: center; }
  img { display: block; }
  h1 { margin: 10px 0 4px; font-size: 22px; line-height: 1.25; color: var(--strong); }
  p { max-width: 100%; }
  form > :global(div), form > :global(label) { width: 100%; }
  .go { width: 100%; margin: 18px 0 8px; }
  .quiet { color: var(--muted); font-weight: 400; }
  .key { width: 100%; margin: 16px 0; padding: 14px; border: 1px solid var(--line); border-radius: 10px; background: var(--panel); color: var(--strong); font-size: 16px; line-height: 1.6; -webkit-user-select: text; user-select: text; }
  .two { display: flex; flex-wrap: wrap; justify-content: center; gap: 8px; }
</style>
