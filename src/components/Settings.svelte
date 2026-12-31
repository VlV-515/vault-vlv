<script lang="ts">
  import { ArrowUpRight, CircleArrowDown, DatabaseBackup, Info, PanelTop, Settings, ShieldCheck, X } from '@lucide/svelte';
  import { version } from '../../package.json';
  import icon from '../../docs/images/app-icon.png';
  import { api, asError } from '../lib/api';
  import { app, type Tab } from '../lib/app.svelte';
  import { day, errorText, t } from '../lib/i18n.svelte';
  import type { LoginItem, Page, Shortcut } from '../lib/types';
  import Flag from './Flag.svelte';
  import Option from './Option.svelte';
  import Segmented from './Segmented.svelte';
  import ShortcutField from './ShortcutField.svelte';
  import Switch from './Switch.svelte';
  import Updates from './Updates.svelte';

  let { tab }: { tab: Tab } = $props();
  let dialog: HTMLDialogElement;
  $effect(() => dialog.showModal());
  const close = () => { [app.dialog, app.error] = [null, null]; };
  const isOpen = $derived(app.state === 'open');

  const tabs = $derived([
    { tab: 'general', icon: Settings, label: t('general') },
    // While it is closed, nobody can make it less safe.
    ...(isOpen ? [{ tab: 'security' as const, icon: ShieldCheck, label: t('security') }] : []),
    { tab: 'quick', icon: PanelTop, label: t('quick') },
    ...(isOpen ? [{ tab: 'files' as const, icon: DatabaseBackup, label: t('filesTab') }] : []),
    { tab: 'updates', icon: CircleArrowDown, label: t('updates') },
    { tab: 'about', icon: Info, label: t('about') },
  ] satisfies { tab: Tab; icon: unknown; label: string }[]);
  const pages = $derived<{ page: Page; label: string }[]>([
    { page: 'project', label: 'GitHub' },
    { page: 'sourceforge', label: 'SourceForge' },
    { page: 'author', label: t('author') },
    { page: 'license', label: t('license') },
  ]);
  const usual: Shortcut = { keys: 'control+alt+KeyV', label: '⌃⌥V' };

  let login = $state<LoginItem>('off');
  let failed = $state('');
  let trusted = $state(true);
  $effect(() => void api.loginStatus().then((status) => (login = status)));
  // The permission is given in another window, so it is asked for again when this one comes back.
  const look = () => api.isTrusted().then((now) => (trusted = now));
  $effect(() => void look());
  async function setLogin(on: boolean) {
    failed = '';
    try {
      login = await api.setLogin(on);
    } catch (error) {
      failed = errorText(asError(error).code);
    }
  }
  async function setPaste(paste: boolean) {
    await app.set({ paste });
    if (paste && !trusted) await api.askForTrust();
  }
</script>

<svelte:window onfocus={look} />

<dialog class="box" bind:this={dialog} aria-label={t('settings')} oncancel={(event) => { event.preventDefault(); close(); }}>
  <nav aria-label={t('settings')}>
    {#each tabs as one (one.tab)}
      <button aria-current={one.tab === tab ? 'page' : undefined} onclick={() => (app.dialog = { kind: 'settings', tab: one.tab })}><one.icon size={16} /><span class="cut">{one.label}</span></button>
    {/each}
  </nav>
  <div class="side">
    <header><h2>{tabs.find((one) => one.tab === tab)?.label}</h2><button class="square" aria-label={t('close')} title={t('close')} onclick={close}><X size={18} /></button></header>
    <div class="body">
      {#if tab === 'general'}
        <Option title={t('theme')}><Segmented label={t('theme')} value={app.settings.theme} options={(['system', 'dark', 'light'] as const).map((value) => ({ value, label: t(`theme.${value}`) }))} onchange={(theme) => app.set({ theme })} /></Option>
        <Option title={t('language')}>
          <Segmented label={t('language')} value={app.settings.language} options={[{ value: 'en', label: 'English' }, { value: 'es', label: 'Español' }]} onchange={(language) => app.set({ language })}>
            {#snippet before(of)}<Flag {of} />{/snippet}
          </Segmented>
        </Option>
        <Option title={t('login')} text={login === 'approval' ? t('loginApproval') : ''}><Switch label={t('login')} on={login !== 'off'} onchange={setLogin} /></Option>
        {#if failed}<p class="wrong small" role="alert">{failed}</p>{/if}
      {:else if tab === 'security'}
        <Option title={t('lockAfter')} text={t('lockAfterText')} id="lock-after">
          <select id="lock-after" class="field" value={app.settings.lock_after} onchange={(event) => app.set({ lock_after: Number(event.currentTarget.value) })}>
            {#each [1, 5, 15, 30, 60, 0] as n (n)}<option value={n}>{n === 0 ? t('never') : n === 1 ? t('minute') : n === 60 ? t('hour') : t('minutes', { n })}</option>{/each}
          </select>
        </Option>
        <Option title={t('clearAfter')} text={t('clearAfterText')} id="clear-after">
          <select id="clear-after" class="field" value={app.settings.clear_after} onchange={(event) => app.set({ clear_after: Number(event.currentTarget.value) })}>
            {#each [10, 30, 60, 90, 0] as n (n)}<option value={n}>{n === 0 ? t('never') : t('seconds', { n })}</option>{/each}
          </select>
        </Option>
        <Option title={t('master')} text={t('masterText')}><button class="plain" onclick={() => app.leave(() => (app.dialog = { kind: 'password' }))}>{t('change')}</button></Option>
      {:else if tab === 'quick'}
        <Option title={t('shortcut')} text={t('shortcutText')}>
          {#if app.settings.shortcut}<ShortcutField label={t('shortcut')} value={app.settings.shortcut.label} onchange={(shortcut) => app.set({ shortcut })} />{/if}
          <Switch label={t('shortcut')} on={!!app.settings.shortcut} onchange={(on) => app.set({ shortcut: on ? usual : null })} />
        </Option>
        <Option title={t('menuBar')} text={t('menuBarText')}><Switch label={t('menuBar')} on={app.settings.menu_bar} onchange={(menu_bar) => app.set({ menu_bar })} /></Option>
        {#if isOpen}<Option title={t('paste')} text={t('pasteText')}><Switch label={t('paste')} on={app.settings.paste} onchange={setPaste} /></Option>{/if}
        {#if isOpen && app.settings.paste && !trusted}<div class="trust card"><p class="grow">{t('pasteTrust')}</p><button class="primary" onclick={() => api.askForTrust()}>{t('giveTrust')}</button></div>{/if}
      {:else if tab === 'files'}
        <Option title={t('backup')} text="{t('backupText')} {app.settings.backup ? t('backupLast', { date: day(app.settings.backup) }) : t('backupNever')}."><button class="primary" onclick={app.backup}>{t('backup')}</button></Option>
        <Option title={t('restoreBackup')} text={t('restoreText')}><button class="plain" onclick={() => app.leave(() => (app.dialog = { kind: 'restore' }))}>{t('restore')}</button></Option>
        <Option title={t('import')} text={t('importShort')}><button class="plain" onclick={() => app.leave(() => (app.dialog = { kind: 'import' }))}>{t('import')}</button></Option>
      {:else if tab === 'updates'}
        <Updates />
      {:else}
        <div class="about">
          <img src={icon} width="100" height="100" alt="" />
          <h2>Vault vlv</h2>
          <p class="muted">{t('version')} {version}</p>
          <p class="tagline">{t('tagline')}</p>
          <div class="pages">{#each pages as one (one.page)}<button onclick={() => app.run(() => api.openPage(one.page))}>{one.label}<ArrowUpRight size={15} /></button>{/each}</div>
          <p class="small muted">{t('by')}</p>
        </div>
      {/if}
      {#if app.error}<p class="wrong small" role="alert">{app.errorText()}</p>{/if}
      {#if app.toast}<p class="small" role="status">{app.toast.text}</p>{/if}
    </div>
  </div>
</dialog>

<style>
  dialog { width: 740px; height: 490px; padding: 0; overflow: hidden; }
  dialog[open] { display: grid; grid-template-columns: 208px 1fr; }
  nav { display: flex; flex-direction: column; gap: 2px; padding: 16px 10px; border-right: 1px solid var(--line); background: var(--bg); overflow-y: auto; }
  nav button { display: flex; align-items: center; gap: 10px; flex: none; height: 34px; padding: 0 10px; }
  nav button:hover { background: var(--raised); }
  nav button[aria-current] { background: var(--accent); color: var(--on-accent); font-weight: 600; }
  .side { display: flex; flex-direction: column; overflow: hidden; }
  header { display: flex; justify-content: space-between; align-items: center; padding: 14px 14px 4px 24px; }
  .body { flex: 1; overflow-y: auto; padding: 0 24px 16px; }
  .trust { display: flex; align-items: center; gap: 14px; padding: 12px 14px; }
  .about { display: flex; flex-direction: column; align-items: center; text-align: center; }
  .tagline { margin: 6px 0 12px; color: var(--strong); }
  .pages { width: 100%; margin-bottom: 10px; border: 1px solid var(--line); border-radius: 12px; overflow: hidden; flex: none; }
  .pages button { display: flex; align-items: center; justify-content: space-between; width: 100%; height: 36px; padding: 0 14px; border-radius: 0; }
  .pages button + button { border-top: 1px solid var(--line); }
  .pages button:hover { background: var(--raised); }
  .pages button:focus-visible { outline-offset: -2px; }
</style>
