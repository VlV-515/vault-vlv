<script lang="ts">
  import { ArrowDownUp, ListChecks, LockKeyhole, Plus, Search, Star, X } from '@lucide/svelte';
  import { app } from '../lib/app.svelte';
  import { kindText, many, t } from '../lib/i18n.svelte';
  import { itemMenu, newItem, sortMenu } from '../lib/menus';
  import type { Row } from '../lib/types';
  import Badge from './Badge.svelte';

  const rows = $derived(app.view?.rows ?? []);
  const { place } = $derived(app);
  const title = $derived(place.kind === 'kind' ? kindText(place.id) : place.kind === 'folder' ? (app.view?.folders.find((folder) => folder.id === place.id)?.name ?? '') : t(place.kind));
  const everything = $derived(rows.length > 0 && app.chosen.length === rows.length);

  const toggle = (id: string) => (app.chosen = app.chosen.includes(id) ? app.chosen.filter((one) => one !== id) : [...app.chosen, id]);
  const press = (row: Row) => (app.choosing ? toggle(row.id) : app.select(row.id));
  const choose = () => app.leave(() => { [app.choosing, app.chosen] = [!app.choosing, []]; });
  function onkeydown(event: KeyboardEvent) {
    const step = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (!step || !rows.length || app.choosing) return;
    event.preventDefault();
    const at = rows.findIndex((row) => row.id === app.item?.row.id);
    const next = rows[Math.max(0, Math.min(rows.length - 1, at + step))]!;
    app.select(next.id);
    document.getElementById(`row-${next.id}`)?.scrollIntoView({ block: 'nearest' });
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section aria-label={title} {onkeydown}>
  <header data-tauri-drag-region>
    <div class="search">
      <Search size={16} />
      <input id="search" type="text" aria-label={t('search')} placeholder={t('search')} autocomplete="off" spellcheck="false" value={app.search} oninput={(event) => app.find(event.currentTarget.value)} onkeydown={(event) => event.key === 'Escape' && app.find('')} />
      {#if app.search}<button class="square" aria-label={t('clear')} title={t('clear')} onclick={() => app.find('')}><X size={15} /></button>{/if}
    </div>
    <button id="new-item" class="square gold" aria-label={t('add')} title="{t('add')} (⌘N)" onclick={(event) => newItem(event.currentTarget)}><Plus size={19} /></button>
  </header>
  <div class="bar">
    {#if app.choosing}
      <label class="all grow"><input type="checkbox" checked={everything} indeterminate={!everything && app.chosen.length > 0} disabled={!rows.length} onchange={() => (app.chosen = everything ? [] : rows.map((row) => row.id))} />{t(everything ? 'chooseNone' : 'chooseAll')}</label>
      <button class="link small" onclick={choose}>{t('done')}</button>
    {:else}
      <h2 class="cut">{title}</h2><span class="small muted grow cut">{many(rows.length, 'itemOne', 'itemMany')}</span>
      <button class="square" aria-label={t('sort')} title={t('sort')} onclick={(event) => sortMenu(event.currentTarget)}><ArrowDownUp size={16} /></button>
      <button class="square" aria-label={t('choose')} title={t('choose')} disabled={!rows.length} onclick={choose}><ListChecks size={17} /></button>
    {/if}
  </div>
  <div class="rows">
    {#each rows as row (row.id)}
      <button id="row-{row.id}" class="row" aria-current={!app.choosing && !app.draft && app.item?.row.id === row.id ? 'true' : undefined} aria-pressed={app.choosing ? app.chosen.includes(row.id) : undefined} onclick={() => press(row)} oncontextmenu={(event) => !app.choosing && itemMenu(event.currentTarget, row, { x: event.clientX, y: event.clientY })}>
        {#if app.choosing}<input type="checkbox" tabindex="-1" aria-hidden="true" checked={app.chosen.includes(row.id)} />{/if}
        <Badge kind={row.kind} />
        <span class="grow"><b class="title cut">{row.title}</b><small class="cut">{row.subtitle || t(`one.${row.kind}`)}</small></span>
        {#if row.guarded}<span class="mark" title={t('isGuarded')}><LockKeyhole size={14} /></span>{/if}
        {#if row.favorite}<span class="mark gold"><Star size={14} fill="currentColor" /></span>{/if}
      </button>
    {:else}
      <div class="empty">
        {#if app.search}<p>{t('emptySearch', { text: app.search })}</p><button class="plain" onclick={() => app.find('')}>{t('clear')}</button>
        {:else if place.kind === 'deleted'}<p>{t('emptyDeleted')}</p>
        {:else if !app.view?.counts.all}
          <p class="strong">{t('emptyAll')}</p><p>{t('emptyAllText')}</p>
          <button class="primary" onclick={(event) => newItem(event.currentTarget)}>{t('add')}</button>
          <button class="link" onclick={() => (app.dialog = { kind: 'import' })}>{t('importOther')}</button>
        {:else}<p>{t('emptyHere')}</p>{#if place.kind === 'kind'}<button class="primary" onclick={() => app.create(place.id)}>{t('add')}</button>{/if}{/if}
      </div>
    {/each}
  </div>
  {#if place.kind === 'deleted' && rows.length && !app.choosing}<footer><button class="plain" onclick={() => app.erase(rows)}>{t('emptyTrash')}</button></footer>{/if}
</section>

<style>
  section { display: flex; flex-direction: column; height: 100%; border-right: 1px solid var(--line); overflow: hidden; }
  header { display: flex; align-items: center; gap: 8px; padding: 14px 10px 8px; }
  .search { position: relative; display: flex; align-items: center; flex: 1; }
  .search > :global(svg) { position: absolute; left: 11px; color: var(--muted); }
  .search input { width: 100%; height: 34px; padding: 0 34px; border: 1px solid transparent; border-radius: 9px; background: var(--raised); color: var(--strong); outline: none; -webkit-user-select: text; user-select: text; }
  .search input:focus { border-color: var(--accent); }
  .search input::placeholder { color: var(--muted); opacity: 1; }
  .search .square { position: absolute; right: 1px; }
  .gold.square { width: 34px; height: 34px; }
  .bar { display: flex; align-items: center; gap: 6px; height: 36px; padding: 0 10px 0 21px; }
  h2 { flex: none; max-width: 60%; font-size: 14px; color: var(--strong); }
  .all { display: flex; align-items: center; gap: 12px; cursor: pointer; }
  .rows { flex: 1; padding: 4px 10px 12px; overflow-y: auto; }
  .row { display: flex; align-items: center; gap: 11px; width: 100%; height: 54px; padding: 0 11px; border-radius: 10px; content-visibility: auto; contain-intrinsic-size: auto 54px; }
  .row:hover { background: var(--raised); }
  .row[aria-current], .row[aria-pressed='true'] { background: var(--raised); box-shadow: inset 0 0 0 1.5px var(--accent); }
  .row:focus-visible { outline-offset: -2px; }
  .row input { pointer-events: none; }
  b, small { display: block; }
  b { color: var(--strong); font-weight: 600; }
  small { color: var(--muted); font-size: 13px; }
  .mark { flex: none; color: var(--muted); }
  .mark.gold { color: var(--accent-ink); }
  .empty { display: flex; flex-direction: column; align-items: center; gap: 10px; padding: 44px 14px; color: var(--muted); text-align: center; overflow-wrap: anywhere; }
  .strong { color: var(--strong); font-weight: 600; }
  footer { padding: 10px; border-top: 1px solid var(--line); }
  footer .plain { width: 100%; }
</style>
