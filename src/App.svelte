<script lang="ts">
  import { TriangleExclamationPoint, Vault, X } from '@lucide/svelte';
  import Ask from './components/Ask.svelte';
  import Chosen from './components/Chosen.svelte';
  import Confirm from './components/Confirm.svelte';
  import Detail from './components/Detail.svelte';
  import Door from './components/Door.svelte';
  import Editor from './components/Editor.svelte';
  import FolderDialog from './components/FolderDialog.svelte';
  import Generator from './components/Generator.svelte';
  import ImportDialog from './components/ImportDialog.svelte';
  import List from './components/List.svelte';
  import MasterDialog from './components/MasterDialog.svelte';
  import Menu from './components/Menu.svelte';
  import Report from './components/Report.svelte';
  import RestoreDialog from './components/RestoreDialog.svelte';
  import Settings from './components/Settings.svelte';
  import Sidebar from './components/Sidebar.svelte';
  import { api } from './lib/api';
  import { app } from './lib/app.svelte';
  import { errorText, t } from './lib/i18n.svelte';
  import { newItem } from './lib/menus';
  import type { MenuEvent } from './lib/types';

  // Not in an animation frame: a hidden window has none.
  app.start().finally(() => setTimeout(() => api.ready()));
  api.on('menu', onMenu);
  api.on('vault-state', app.look);
  api.on('open-item', app.reveal);
  api.on('update-changed', app.loadUpdate);

  function onMenu(event: MenuEvent) {
    if (event === 'quit') return void app.quit();
    // A dialog waits for an answer first.
    if (app.dialog || app.menu || app.broken || app.recovery) return;
    if (event === 'about' || event === 'settings' || event === 'updates') return void (app.dialog = { kind: 'settings', tab: event === 'settings' ? 'general' : event });
    if (app.state !== 'open') return;
    ({
      'new-item': () => newItem(document.getElementById('new-item')),
      'new-folder': () => (app.dialog = { kind: 'folder', id: null, name: '' }),
      import: () => app.leave(() => (app.dialog = { kind: 'import' })),
      backup: app.backup,
      generator: () => app.open('generator'),
      report: () => app.open('report'),
      search: () => { const field = document.getElementById('search') as HTMLInputElement | null; field?.focus(); field?.select(); },
    })[event]();
  }
  const startOver = () => app.ask({ title: t('startOverTitle'), text: t('brokenAsk'), action: t('startOverAction'), run: async () => { if (await app.run(async () => (await api.startOver(), true))) await app.start(); } });
  function undo() {
    const work = app.toast?.undo;
    app.toast = null;
    work?.();
  }

  $effect(() => {
    const light = matchMedia('(prefers-color-scheme: light)');
    light.addEventListener('change', app.systemThemeChanged);
    return () => light.removeEventListener('change', app.systemThemeChanged);
  });
</script>

<svelte:window onpointerdown={app.here} onkeydown={app.here} onblur={app.keep} oncontextmenu={(event) => !(event.target as HTMLElement).closest('input, textarea, .can-select') && event.preventDefault()} />

{#if app.broken}
  <main class="message" data-tauri-drag-region>
    <TriangleExclamationPoint size={34} />
    <h1>{t('brokenTitle')}</h1>
    <p>{errorText(app.broken.code)}</p>
    {#if app.broken.code === 'damaged'}<p class="muted">{t('brokenText')}</p>{/if}
    <button class="primary" onclick={app.start}>{t('retry')}</button>
    {#if app.broken.code === 'damaged'}<button class="link" onclick={startOver}>{t('brokenStart')}</button>{/if}
  </main>
{:else if app.recovery || (app.state && app.state !== 'open')}
  <Door />
{:else if app.view}
  <div class="window">
    <Sidebar />
    {#if app.screen === 'items'}
      <List />
      <main>
        {#if app.draft}<Editor draft={app.draft} />
        {:else if app.choosing}<Chosen />
        {:else if app.item}{#key app.item.row.id}<Detail item={app.item} />{/key}
        {:else}<div class="message" data-tauri-drag-region><Vault size={34} /><p>{t(app.view.counts.all ? 'nothingOpen' : 'emptyAll')}</p></div>{/if}
      </main>
    {:else}
      <main class="tool">
        {#if app.screen === 'generator'}<Generator />{:else}<Report />{/if}
      </main>
    {/if}
  </div>
{/if}

<div class="notices">
  {#if app.error}
    <div class="notice bad" role="alert">
      <TriangleExclamationPoint size={17} /><span class="grow">{app.errorText()}</span>
      <button class="square" aria-label={t('close')} title={t('close')} onclick={() => (app.error = null)}><X size={16} /></button>
    </div>
  {/if}
  {#if app.toast}
    <div class="notice" role="status">
      <span class="grow">{app.toast.text}</span>
      {#if app.toast.undo}<button class="link" onclick={undo}>{t('undo')}</button>{/if}
    </div>
  {/if}
</div>

{#if app.dialog?.kind === 'ask'}<Ask question={app.dialog.question} />
{:else if app.dialog?.kind === 'folder'}<FolderDialog {...app.dialog} />
{:else if app.dialog?.kind === 'settings'}<Settings tab={app.dialog.tab} />
{:else if app.dialog?.kind === 'confirm'}<Confirm {...app.dialog} />
{:else if app.dialog?.kind === 'password'}<MasterDialog />
{:else if app.dialog?.kind === 'import'}<ImportDialog />
{:else if app.dialog?.kind === 'restore'}<RestoreDialog />{/if}
{#key app.menu}{#if app.menu}<Menu menu={app.menu} onclose={() => (app.menu = null)} />{/if}{/key}

<style>
  .window { display: grid; grid-template-columns: 212px 304px 1fr; height: 100%; }
  main { position: relative; height: 100%; overflow: hidden; }
  .tool { grid-column: 2 / -1; }
  .message { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 12px; height: 100%; padding: 32px; text-align: center; }
  .message > :global(svg) { color: var(--accent-ink); }
  .message h1 { font-size: 21px; color: var(--strong); }
  .message .primary { margin-top: 8px; }
  .notices { position: fixed; right: 20px; bottom: 20px; z-index: 5; display: grid; gap: 8px; width: min(380px, calc(100vw - 40px)); pointer-events: none; }
  .notice { display: flex; align-items: center; gap: 10px; min-height: 46px; padding: 6px 10px 6px 16px; border: 1px solid var(--line); border-radius: 12px; background: var(--raised); color: var(--strong); box-shadow: 0 10px 30px #00000045; pointer-events: auto; }
  .bad { border-color: var(--danger); }
  .bad > :global(svg) { color: var(--danger); }
  @media (max-width: 960px) { .window { grid-template-columns: 78px 256px 1fr; } }
</style>
