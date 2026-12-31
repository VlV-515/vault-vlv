<script lang="ts">
  import { ArrowUpRight, Copy, LockKeyhole, Search, UserRound } from '@lucide/svelte';
  import { api, asError } from '../lib/api';
  import { themeOf } from '../lib/app.svelte';
  import { errorText, language, t } from '../lib/i18n.svelte';
  import type { Row, Settings, VaultState } from '../lib/types';
  import Badge from './Badge.svelte';
  import Password from './Password.svelte';

  let vault = $state<VaultState | null>(null);
  let settings = $state.raw<Settings | null>(null);
  let search = $state('');
  let rows = $state.raw<Row[]>([]);
  let at = $state(0);
  let secret = $state('');
  let error = $state('');
  let said = $state('');
  let busy = $state(false);
  /** A guarded item that waits for the password. */
  let waiting = $state.raw<{ row: Row; which: 'main' | 'name' } | null>(null);
  let timer = 0;

  const failed = (failure: unknown) => {
    const { code } = asError(failure);
    if (code === 'locked') look(); else error = errorText(code);
  };
  async function look() {
    try {
      settings = await api.settings();
      language.current = settings.language;
      document.documentElement.lang = settings.language;
      document.documentElement.dataset.theme = themeOf(settings);
      vault = await api.state();
      if (vault === 'open') await find(); else [rows, waiting, search] = [[], null, ''];
    } catch (failure) {
      error = errorText(asError(failure).code);
    }
  }
  async function shown() {
    [search, at, secret, error, said, waiting] = ['', 0, '', '', '', null];
    await look();
    setTimeout(() => document.querySelector<HTMLInputElement>('main input')?.focus());
  }
  let turn = 0;
  async function find() {
    const now = ++turn;
    const found = await api.view(search.trim() ? { kind: 'all' } : { kind: 'favorites' }, search);
    // Without favorites, everything is better than nothing.
    const all = !found.rows.length && !search.trim() ? await api.view({ kind: 'all' }, '') : found;
    if (now === turn) [rows, at] = [all.rows.slice(0, 50), 0];
  }
  async function use(row: Row, which: 'main' | 'name') {
    error = '';
    try {
      const pasted = await api.quickUse(row.id, which);
      if (pasted) return;
      const seconds = settings?.clear_after;
      said = seconds ? t('copiedFor', { n: seconds }) : t('copied');
      clearTimeout(timer);
      timer = window.setTimeout(() => { said = ''; api.hideQuick(); }, 700);
    } catch (failure) {
      if (asError(failure).code === 'confirm') [waiting, secret] = [{ row, which }, ''];
      else failed(failure);
    }
  }
  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (busy || !secret) return;
    busy = true;
    try {
      if (waiting) {
        const { row, which } = waiting;
        await api.confirm(row.id, secret);
        waiting = null;
        await use(row, which);
      } else {
        await api.unlock(secret);
        await shown();
      }
      secret = '';
    } catch (failure) {
      failed(failure);
    } finally {
      busy = false;
    }
  }
  function onkeydown(event: KeyboardEvent) {
    api.touch().catch(() => {});
    const row = rows[at];
    if (event.key === 'Escape') { if (waiting) waiting = null; else if (search) { search = ''; find(); } else api.hideQuick(); }
    else if (event.metaKey && event.key === 'w') api.hideQuick();
    else if (waiting || vault !== 'open') return;
    else if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      at = Math.max(0, Math.min(rows.length - 1, at + (event.key === 'ArrowDown' ? 1 : -1)));
      setTimeout(() => document.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: 'nearest' }));
    } else if (event.key === 'Enter' && row && (event.target as HTMLElement).id === 'quick-search') { if (event.metaKey) api.openInMain(row.id); else use(row, event.altKey ? 'name' : 'main'); }
    else return;
    event.preventDefault();
  }

  // A click anywhere else puts it away.
  const away = () => { if (!busy) api.hideQuick(); };

  Promise.all([look(), api.on('quick-shown', shown)]).then(() => api.quickReady());
  api.on('vault-state', look);
  api.on('settings-changed', look);
</script>

<svelte:window {onkeydown} onblur={away} oncontextmenu={(event) => !(event.target as HTMLElement).closest('input') && event.preventDefault()} />

<main>
  {#if vault === 'open' && !waiting}
    <header>
      <Search size={18} />
      <!-- svelte-ignore a11y_autofocus -->
      <input id="quick-search" type="text" autofocus autocomplete="off" spellcheck="false" aria-label={t('quickSearch')} placeholder={t('quickSearch')} bind:value={search} oninput={() => find().catch(failed)} />
      <button class="square" aria-label={t('openApp')} title={t('openApp')} onclick={() => api.openInMain(null)}><ArrowUpRight size={17} /></button>
      <button class="square" aria-label={t('lock')} title={t('lock')} onclick={() => api.lock()}><LockKeyhole size={16} /></button>
    </header>
    <div class="rows" role="listbox" aria-label={t('all')}>
      {#each rows as row, i (row.id)}
        <div class="row" role="option" tabindex="-1" aria-selected={i === at} onpointermove={() => (at = i)}>
          <button class="main grow" title={t('copyMain')} onclick={() => use(row, 'main')}><Badge kind={row.kind} /><span class="grow"><b class="cut">{row.title}</b><small class="cut muted">{row.subtitle || t(`one.${row.kind}`)}</small></span>{#if row.guarded}<LockKeyhole size={14} />{/if}</button>
          {#if row.kind === 'login' || row.kind === 'server'}<button class="square" aria-label="{t('copyUser')}: {row.title}" title="{t('copyUser')} (⌥⏎)" onclick={() => use(row, 'name')}><UserRound size={16} /></button>{/if}
          <button class="square" aria-label="{t('openHere')}: {row.title}" title="{t('openHere')} (⌘⏎)" onclick={() => api.openInMain(row.id)}><ArrowUpRight size={16} /></button>
        </div>
      {:else}<p class="none muted">{search ? t('emptySearch', { text: search }) : t('emptyAll')}</p>{/each}
    </div>
    <footer class="small muted" role="status">{#if said}<span class="said"><Copy size={14} />{said}</span>{:else}<span><kbd>⏎</kbd> {t(settings?.paste ? 'paste' : 'quickCopy')}</span><span><kbd>⌥⏎</kbd> {t('quickUser')}</span><span><kbd>⌘⏎</kbd> {t('open')}</span>{/if}</footer>
  {:else if vault === 'locked' || waiting}
    <form onsubmit={submit}>
      <LockKeyhole size={30} />
      <h1 class="cut">{waiting ? waiting.row.title : t('lockedTitle')}</h1>
      <p class="muted">{t(waiting ? 'confirmText' : 'lockedText')}</p>
      {#key waiting}<Password id="quick-secret" label={t('master')} bind:value={secret} autofocus {error} oninput={() => (error = '')} />{/key}
      <button class="primary" disabled={busy || !secret}>{t(busy ? 'opening' : waiting ? 'continue' : 'unlock')}</button>
    </form>
  {:else if vault}
    <form><LockKeyhole size={30} /><h1>{t(vault === 'new' ? 'quickNew' : 'resetTitle')}</h1><button type="button" class="primary" onclick={() => api.openInMain(null)}>{t('openApp')}</button></form>
  {/if}
  {#if error && vault === 'open' && !waiting}<p class="wrong small error" role="alert">{error}</p>{/if}
</main>

<style>
  :global(html.quick), :global(html.quick body) { background: transparent; }
  main { display: flex; flex-direction: column; height: 100%; border: 1px solid var(--line); border-radius: 14px; background: var(--bg); overflow: hidden; }
  header { display: flex; align-items: center; gap: 4px; padding: 8px 8px 8px 16px; border-bottom: 1px solid var(--line); background: var(--panel); }
  header > :global(svg) { color: var(--muted); }
  header input { flex: 1; height: 34px; padding: 0 8px; border: 0; background: none; color: var(--strong); font-size: 16px; outline: none; -webkit-user-select: text; user-select: text; }
  header input::placeholder { color: var(--muted); opacity: 1; }
  .rows { flex: 1; padding: 6px; overflow-y: auto; }
  .row { display: flex; align-items: center; padding-right: 6px; border-radius: 10px; }
  .row[aria-selected='true'] { background: var(--raised); box-shadow: inset 0 0 0 1.5px var(--accent); }
  .row .square:hover { background: var(--panel); }
  .main { display: flex; align-items: center; gap: 11px; height: 50px; padding: 0 10px; }
  b, small { display: block; }
  b { color: var(--strong); font-weight: 600; }
  small { font-size: 13px; }
  .none { padding: 40px 16px; text-align: center; overflow-wrap: anywhere; }
  footer { display: flex; gap: 16px; height: 34px; align-items: center; padding: 0 16px; border-top: 1px solid var(--line); background: var(--panel); white-space: nowrap; }
  .said { display: flex; align-items: center; gap: 8px; color: var(--strong); }
  kbd { padding: 1px 5px; border-radius: 5px; background: var(--raised); color: var(--ink); font: 12px ui-monospace, Menlo, monospace; }
  form { display: flex; flex-direction: column; align-items: center; justify-content: center; flex: 1; padding: 24px 34px; text-align: center; }
  form > :global(svg) { color: var(--accent-ink); }
  form > :global(div), form > :global(label) { width: 100%; }
  h1 { max-width: 100%; margin: 10px 0 2px; font-size: 18px; color: var(--strong); }
  form .primary { width: 100%; margin-top: 16px; }
  .error { padding: 8px 16px; border-top: 1px solid var(--line); }
</style>
