<script lang="ts">
  import { DatabaseBackup, Dices, Ellipsis, FolderClosed, FolderPlus, Layers, Lock, Settings, ShieldCheck, Star, Trash } from '@lucide/svelte';
  import type { Component } from 'svelte';
  import { app } from '../lib/app.svelte';
  import { kindText, t } from '../lib/i18n.svelte';
  import { kinds, order } from '../lib/kinds';
  import { folderMenu } from '../lib/menus';
  import type { Place } from '../lib/types';

  const counts = $derived(app.view?.counts ?? {});
  /** The first ones always, the rest when there is something in them. */
  const shown = $derived(order.filter((kind, i) => i < 3 || counts[kind] || (app.place.kind === 'kind' && app.place.id === kind)));
  const same = (place: Place) => app.screen === 'items' && JSON.stringify(place) === JSON.stringify(app.place);
</script>

{#snippet place(to: Place, label: string, Icon: Component<{ size?: number }>, count?: number)}
  <button class="nav" aria-current={same(to) ? 'page' : undefined} title={label} onclick={() => app.go(to)}><Icon size={18} /><span class="label grow cut">{label}</span>{#if count}<small>{count}</small>{/if}</button>
{/snippet}
{#snippet tool(label: string, Icon: Component<{ size?: number }>, run: () => unknown, current = false)}
  <button class="nav" aria-current={current ? 'page' : undefined} title={label} onclick={run}><Icon size={18} /><span class="label grow cut">{label}</span></button>
{/snippet}

<nav aria-label={t('categories')} data-tauri-drag-region>
  <div class="scroll">
    {@render place({ kind: 'all' }, t('all'), Layers, counts.all)}
    {@render place({ kind: 'favorites' }, t('favorites'), Star, counts.favorites)}
    {#each shown as kind (kind)}{@render place({ kind: 'kind', id: kind }, kindText(kind), kinds[kind].icon, counts[kind])}{/each}
    <div class="caption"><span class="label grow">{t('folders')}</span><button class="square" aria-label={t('newFolder')} title={t('newFolder')} onclick={() => (app.dialog = { kind: 'folder', id: null, name: '' })}><FolderPlus size={16} /></button></div>
    {#each app.view?.folders ?? [] as folder (folder.id)}
      <div class="folder" role="presentation" oncontextmenu={(event) => folderMenu(event.currentTarget, folder, { x: event.clientX, y: event.clientY })}>
        {@render place({ kind: 'folder', id: folder.id }, folder.name, FolderClosed, counts[folder.id])}
        <button class="square options" aria-label={t('folderOptions', { name: folder.name })} title={t('folderOptions', { name: folder.name })} onclick={(event) => folderMenu(event.currentTarget, folder)}><Ellipsis size={16} /></button>
      </div>
    {/each}
    {@render place({ kind: 'deleted' }, t('deleted'), Trash, counts.deleted)}
  </div>
  <div class="tools">
    {#if app.backupDue}<button class="nav due" title={t('backupDueText')} onclick={app.backup}><DatabaseBackup size={18} /><span class="label grow cut">{t('backupDue')}</span></button>{/if}
    {@render tool(t('generator'), Dices, () => app.open('generator'), app.screen === 'generator')}
    {@render tool(t('report'), ShieldCheck, () => app.open('report'), app.screen === 'report')}
    {@render tool(t('settings'), Settings, () => (app.dialog = { kind: 'settings', tab: 'general' }))}
    {@render tool(t('lock'), Lock, app.lock)}
  </div>
</nav>

<style>
  nav { display: flex; flex-direction: column; height: 100%; padding-top: 50px; border-right: 1px solid var(--line); background: var(--panel); overflow: hidden; }
  .scroll { flex: 1; padding: 0 10px 10px; overflow-y: auto; }
  .tools { padding: 8px 10px; border-top: 1px solid var(--line); }
  .nav { display: flex; align-items: center; gap: 11px; width: 100%; height: 34px; padding: 0 10px; }
  .nav > :global(svg) { color: var(--muted); }
  .nav:hover { background: var(--raised); }
  .nav[aria-current] { background: var(--raised); color: var(--strong); font-weight: 600; }
  .nav[aria-current] > :global(svg), .due > :global(svg) { color: var(--accent-ink); }
  .due { color: var(--accent-ink); font-weight: 600; }
  .nav:focus-visible { outline-offset: -2px; }
  small { color: var(--muted); font-size: 12px; font-weight: 400; font-variant-numeric: tabular-nums; }
  .caption { display: flex; align-items: center; height: 34px; margin-top: 8px; padding-left: 10px; font-size: 12px; font-weight: 600; color: var(--muted); }
  .folder { position: relative; }
  .options { position: absolute; right: 1px; top: 1px; background: var(--raised); opacity: 0; }
  .folder:hover .options, .options:focus-visible { opacity: 1; }
  @media (max-width: 960px) {
    .label, small, .options { display: none; }
    .nav { justify-content: center; padding: 0; }
    .caption { justify-content: center; padding: 0; }
  }
</style>
